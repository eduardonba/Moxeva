//! Logo da empresa. O que se guarda é sempre um PNG feito aqui, nunca o arquivo recebido: assim
//! somem os metadados e o que alguém tenha escondido nele.

use std::{io::Cursor, time::Duration};

use axum::body::Bytes;
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, Rgba, RgbaImage,
    imageops::FilterType, metadata::Orientation,
};
use time::OffsetDateTime;
use tokio::sync::Semaphore;
use utoipa::ToSchema;

use super::{
    access::{Authorized, TenantUpdate},
    context::TenantTx,
};
use crate::{
    app::AppState,
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::{AppError, FieldError},
        rate_limit::TENANT_LOGO,
    },
};

pub const CONTENT_TYPE: &str = "image/png";

/// O arquivo de uma imagem, só para o contrato: sem isto ele viraria uma lista de números.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct ImageFile(pub Vec<u8>);

/// Lado da imagem recebida.
const MAX_SIDE: u32 = 4_000;
/// Memória para abrir a imagem: 4.000 × 4.000 em cores com transparência, e uma folga.
const MAX_MEMORY: u64 = 64 * 1024 * 1024;
/// Lado da imagem guardada.
const KEPT_SIDE: u32 = 512;

/// Uma imagem de cada vez: abrir a maior delas ocupa mais de 100 MB.
static SLOT: Semaphore = Semaphore::const_new(1);
const WAIT: Duration = Duration::from_secs(5);

pub async fn read(tx: &mut TenantTx) -> Result<Option<Vec<u8>>, AppError> {
    let tenant_id = tx.tenant_id();
    let image = sqlx::query_scalar!(
        "SELECT image FROM tenant_logos WHERE tenant_id = $1",
        tenant_id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(image)
}

pub(super) async fn updated_at(tx: &mut TenantTx) -> Result<Option<OffsetDateTime>, AppError> {
    let tenant_id = tx.tenant_id();
    let at = sqlx::query_scalar!(
        "SELECT updated_at FROM tenant_logos WHERE tenant_id = $1",
        tenant_id,
    )
    .fetch_optional(tx.conn())
    .await?;
    Ok(at)
}

pub(super) async fn save(
    state: &AppState,
    access: &Authorized<TenantUpdate>,
    bytes: Bytes,
) -> Result<(), AppError> {
    let slug = &access.membership.slug;
    state.limiter.hit(&TENANT_LOGO, slug, "")?;
    let permit = tokio::time::timeout(WAIT, SLOT.acquire())
        .await
        .map_err(|_| AppError::Busy)?
        .map_err(|_| AppError::Internal("vaga das imagens fechada"))?;
    let image = tokio::task::spawn_blocking(move || {
        // Com a tarefa, e não com o pedido: quem desiste não devolve a vaga antes da hora.
        let _permit = permit;
        clean(&bytes)
    })
    .await
    .map_err(|_| AppError::Internal("a conferência da imagem parou no meio"))?
    .map_err(|error| AppError::Validation(vec![error]))?;

    let mut tx = access.begin(&state.db).await?;
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "INSERT INTO tenant_logos (tenant_id, image) VALUES ($1, $2)
         ON CONFLICT (tenant_id) DO UPDATE SET image = EXCLUDED.image",
        tenant_id,
        image,
    )
    .execute(tx.conn())
    .await?;
    record(state, access, &mut tx, TenantAction::LogoUpdated).await?;
    tx.commit().await
}

/// Sem logo, não há o que remover nem o que registrar.
pub(super) async fn remove(
    state: &AppState,
    access: &Authorized<TenantUpdate>,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let tenant_id = tx.tenant_id();
    let removed = sqlx::query!("DELETE FROM tenant_logos WHERE tenant_id = $1", tenant_id)
        .execute(tx.conn())
        .await?;
    if removed.rows_affected() == 1 {
        record(state, access, &mut tx, TenantAction::LogoRemoved).await?;
    }
    tx.commit().await
}

async fn record(
    state: &AppState,
    access: &Authorized<TenantUpdate>,
    tx: &mut TenantTx,
    action: TenantAction,
) -> Result<(), AppError> {
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some(("tenant", tx.tenant_id())),
        changes: None,
    };
    audit::record(tx.conn(), &state.settings, &access.session.context, event).await
}

/// Confere a imagem recebida e devolve o PNG que será guardado.
fn clean(bytes: &[u8]) -> Result<Vec<u8>, FieldError> {
    if bytes.is_empty() {
        return Err(refused("required", "Escolha uma imagem."));
    }
    // Pelo conteúdo: o nome e o tipo que vêm com o arquivo podem mentir.
    let format = image::guess_format(bytes)
        .ok()
        .filter(|format| matches!(format, ImageFormat::Png | ImageFormat::Jpeg))
        .ok_or_else(|| refused("unsupported", "Use uma imagem PNG ou JPEG."))?;

    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(MAX_MEMORY);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    // Até aqui só o cabeçalho foi lido.
    let mut decoder = reader.into_decoder().map_err(unreadable)?;
    let (width, height) = decoder.dimensions();
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(refused(
            "too_large",
            "A imagem passa de 4.000 × 4.000 pixels.",
        ));
    }
    if decoder.total_bytes() > MAX_MEMORY {
        return Err(unreadable(()));
    }
    // Uma rotação ilegível não impede de ver a imagem.
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut image = DynamicImage::from_decoder(decoder).map_err(unreadable)?;
    image.apply_orientation(orientation);

    let mut kept = Cursor::new(Vec::new());
    shrink(image.into_rgba8())
        .write_to(&mut kept, ImageFormat::Png)
        .map_err(unreadable)?;
    Ok(kept.into_inner())
}

/// Cabe no tamanho guardado. Nunca aumenta.
fn shrink(mut image: RgbaImage) -> DynamicImage {
    if image.width() <= KEPT_SIDE && image.height() <= KEPT_SIDE {
        return image.into();
    }
    // A cor pesa pela opacidade: senão o preto que fica por baixo do transparente suja a borda.
    for Rgba([red, green, blue, alpha]) in image.pixels_mut() {
        for color in [red, green, blue] {
            *color = scaled(*color, *alpha, u8::MAX);
        }
    }
    let mut small = DynamicImage::from(image)
        .resize(KEPT_SIDE, KEPT_SIDE, FilterType::CatmullRom)
        .into_rgba8();
    for Rgba([red, green, blue, alpha]) in small.pixels_mut() {
        for color in [red, green, blue] {
            *color = scaled(*color, u8::MAX, *alpha);
        }
    }
    small.into()
}

/// `value × times ÷ by`, arredondado e sem passar de 255.
fn scaled(value: u8, times: u8, by: u8) -> u8 {
    let (value, times, by) = (u32::from(value), u32::from(times), u32::from(by));
    let result = (value * times + by / 2).checked_div(by).unwrap_or(0);
    u8::try_from(result).unwrap_or(u8::MAX)
}

fn refused(code: &'static str, message: &'static str) -> FieldError {
    FieldError::new("logo", code, message)
}

fn unreadable<E>(_: E) -> FieldError {
    refused(
        "unreadable",
        "Não foi possível ler esta imagem. Tente salvá-la de novo.",
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use image::{Rgb, RgbImage};

    use super::*;

    const SECRET: &str = "texto escondido";

    fn encoded(image: impl Into<DynamicImage>, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image.into().write_to(&mut bytes, format).unwrap();
        bytes.into_inner()
    }

    fn opened(bytes: &[u8]) -> RgbaImage {
        assert_eq!(image::guess_format(bytes).unwrap(), ImageFormat::Png);
        image::load_from_memory(bytes).unwrap().into_rgba8()
    }

    fn code(bytes: &[u8]) -> String {
        clean(bytes).unwrap_err().code.into_owned()
    }

    /// Bloco de um PNG.
    fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let body = [kind.as_slice(), data].concat();
        let mut crc = u32::MAX;
        for byte in &body {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        let size = u32::try_from(data.len()).unwrap().to_be_bytes();
        [&size, body.as_slice(), &(!crc).to_be_bytes()].concat()
    }

    /// JPEG com metadados de câmera: a rotação e um texto.
    fn photo(image: RgbImage, orientation: u8) -> Vec<u8> {
        let jpeg = encoded(image, ImageFormat::Jpeg);
        let mut exif = b"Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
        exif.extend([orientation, 0, 0, 0, 0, 0, 0, 0]);
        exif.extend(SECRET.as_bytes());
        let size = u16::try_from(exif.len() + 2).unwrap().to_be_bytes();
        [&jpeg[..2], &[0xff, 0xe1], &size, &exif, &jpeg[2..]].concat()
    }

    #[test]
    fn logo_vira_png_pequeno() {
        let clear = Rgba([10, 20, 30, 0]);
        for ((width, height), expected) in [
            ((2_000, 1_000), (512, 256)),
            ((100, 50), (100, 50)),
            ((4_000, 1), (512, 1)),
        ] {
            let image = RgbaImage::from_pixel(width, height, clear);
            let kept = opened(&clean(&encoded(image, ImageFormat::Png)).unwrap());
            assert_eq!(kept.dimensions(), expected);
            assert_eq!(kept.get_pixel(0, 0)[3], 0, "a transparência fica");
        }
        let jpeg = encoded(RgbImage::new(20, 10), ImageFormat::Jpeg);
        assert_eq!(opened(&clean(&jpeg).unwrap()).dimensions(), (20, 10));
    }

    /// O transparente costuma ser gravado como preto, que não pode sujar a borda do desenho.
    #[test]
    fn reduzir_nao_escurece_a_borda() {
        let image = RgbaImage::from_fn(1_500, 1_500, |x, _| {
            if x < 751 {
                Rgba([0; 4])
            } else {
                Rgba([255; 4])
            }
        });
        let kept = opened(&clean(&encoded(image, ImageFormat::Png)).unwrap());
        let edge: Vec<_> = kept.pixels().filter(|pixel| pixel[3] > 8).collect();
        assert!(edge.iter().any(|pixel| pixel[3] < 250), "há uma borda");
        for pixel in edge {
            assert!(pixel[0] > 240, "{pixel:?}");
        }
    }

    #[test]
    fn foto_do_celular_fica_em_pe() {
        // Vermelha no canto de cima, à esquerda. Girada para a direita, ele passa para a direita.
        let image = RgbImage::from_fn(300, 200, |x, y| {
            if x < 100 && y < 100 {
                Rgb([255, 0, 0])
            } else {
                Rgb([0, 0, 255])
            }
        });
        let kept = opened(&clean(&photo(image, 6)).unwrap());
        assert_eq!(kept.dimensions(), (200, 300));
        assert!(kept.get_pixel(180, 20)[0] > 200);
        assert!(kept.get_pixel(20, 20)[2] > 200);
    }

    #[test]
    fn nada_escondido_sobrevive() {
        let png = encoded(RgbaImage::new(4, 4), ImageFormat::Png);
        // Depois da assinatura e do cabeçalho, de 8 e 25 bytes.
        let text = chunk(b"tEXt", format!("Comment\0{SECRET}").as_bytes());
        for hidden in [
            [&png[..33], &text, &png[33..]].concat(),
            [&png, SECRET.as_bytes()].concat(),
            photo(RgbImage::new(4, 4), 1),
        ] {
            let found = |bytes: &[u8]| {
                bytes
                    .windows(SECRET.len())
                    .any(|part| part == SECRET.as_bytes())
            };
            assert!(found(&hidden));
            assert!(!found(&clean(&hidden).unwrap()));
        }
    }

    #[test]
    fn o_que_nao_e_imagem_e_recusado() {
        assert_eq!(code(b""), "required");
        for other in [
            b"<svg xmlns='http://www.w3.org/2000/svg'/>".as_slice(),
            b"GIF89a\x01\0\x01\0\0\0\0;",
            b"RIFF\x1a\0\0\0WEBPVP8L\x0d\0\0\0\x2f\0\0\0\x10\x07\x10\x11\x11\x88\x88\xfe\x07\0",
            b"<!doctype html><script>alert(1)</script>",
            b"%PDF-1.7",
        ] {
            assert_eq!(code(other), "unsupported");
        }
        let png = encoded(RgbaImage::new(40, 40), ImageFormat::Png);
        assert_eq!(code(&png[..png.len() - 30]), "unreadable");
        assert_eq!(code(&png[..12]), "unreadable");
    }

    #[test]
    fn imagem_gigante_e_recusada_sem_abrir() {
        for (width, height) in [(50_000_u32, 50_000_u32), (4_001, 1), (1, 4_001)] {
            let header = [
                width.to_be_bytes().as_slice(),
                &height.to_be_bytes(),
                &[8, 6, 0, 0, 0],
            ]
            .concat();
            // Sem os pixels: se a API tentasse abrir, o erro seria outro.
            let png = [
                b"\x89PNG\r\n\x1a\n".as_slice(),
                &chunk(b"IHDR", &header),
                &chunk(b"IDAT", &[]),
            ]
            .concat();
            assert_eq!(code(&png), "too_large", "{width} × {height}");
        }
    }
}
