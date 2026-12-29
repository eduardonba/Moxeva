//! A logo da empresa: quem troca, o que é aceito e o que fica registrado.
use std::io::Cursor;

use axum::http::{Method, StatusCode, header};
use image::{ImageFormat, Rgba, RgbaImage};

use crate::{
    budgets::Desk,
    common::{
        TestTenant,
        app::{Call, Reply, TestApp},
        unaudited_pool,
    },
};

const MAX_BODY: usize = 1_048_576;

/// PNG de uma cor só.
pub fn png(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbaImage::from_pixel(width, height, Rgba(color))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

pub const BLUE: [u8; 4] = [0, 0, 255, 255];
pub const RED: [u8; 4] = [255, 0, 0, 255];

fn logo(app: &TestApp, tenant: &TestTenant, method: Method) -> Call {
    app.call(method, &format!("/v1/t/{}/logo", tenant.slug), None)
}

pub fn put_logo(app: &TestApp, tenant: &TestTenant, bytes: Vec<u8>) -> Call {
    logo(app, tenant, Method::PUT).file("image/png", bytes)
}

/// A cor da logo que veio na resposta.
pub fn color_of(reply: &Reply) -> [u8; 4] {
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(reply.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    let image = image::load_from_memory_with_format(&reply.bytes, ImageFormat::Png).unwrap();
    image.to_rgba8().get_pixel(0, 0).0
}

impl Desk {
    async fn logo_color(&self) -> Option<[u8; 4]> {
        let reply = logo(&self.app, &self.tenant, Method::GET)
            .session(&self.ana.session)
            .await;
        if reply.status == StatusCode::NOT_FOUND {
            assert_eq!(reply.problem(), (404, "not-found"));
            return None;
        }
        Some(color_of(&reply))
    }

    /// Troca a logo por uma de uma cor só.
    pub async fn paint_logo(&self, color: [u8; 4]) {
        let call = put_logo(&self.app, &self.tenant, png(60, 30, color));
        let reply = call.session(&self.ana.session).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    }

    pub async fn drop_logo(&self) {
        let call = logo(&self.app, &self.tenant, Method::DELETE);
        let reply = call.session(&self.ana.session).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
    }

    async fn logo_events(&self) -> Vec<String> {
        let events = self.app.db.events(self.tenant.id).await;
        events
            .into_iter()
            .map(|(action, ..)| action)
            .filter(|action| action.starts_with("tenant.logo"))
            .collect()
    }
}

#[tokio::test]
async fn troca_e_remove() {
    let desk = Desk::new().await;
    let session = &desk.ana.session;
    assert_eq!(desk.logo_color().await, None);
    assert!(desk.get("").await.body["logo_updated_at"].is_null());
    for color in [BLUE, RED] {
        let reply = put_logo(&desk.app, &desk.tenant, png(40, 20, color))
            .session(session)
            .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
        assert_eq!(desk.logo_color().await, Some(color));
    }
    let opened = desk.get("").await.body["logo_updated_at"].clone();
    assert!(opened.is_string(), "{opened}");
    // Renomear devolve a empresa inteira.
    let renamed = desk
        .call(
            Method::PATCH,
            "",
            Some(serde_json::json!({ "name": "Lume" })),
        )
        .await;
    assert_eq!(renamed.body["logo_updated_at"], opened);

    // Remover de novo responde igual e não registra nada.
    for _ in 0..2 {
        let reply = logo(&desk.app, &desk.tenant, Method::DELETE)
            .session(session)
            .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
    }
    assert_eq!(desk.logo_color().await, None);
    assert_eq!(
        desk.logo_events().await,
        [
            "tenant.logo_updated",
            "tenant.logo_updated",
            "tenant.logo_removed"
        ]
    );
}

#[tokio::test]
async fn formato_recusado_diz_o_motivo() {
    let desk = Desk::new().await;
    let cut = png(40, 20, BLUE)[..60].to_vec();
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg'><script/></svg>".to_vec();
    for (bytes, code) in [
        (Vec::new(), "required"),
        (svg, "unsupported"),
        (cut, "unreadable"),
    ] {
        let reply = put_logo(&desk.app, &desk.tenant, bytes)
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (422, "validation"), "{code}");
        assert_eq!(reply.field_errors()["logo"], code);
    }
    assert_eq!(desk.logo_color().await, None);
}

#[tokio::test]
async fn mais_de_1_mb() {
    let desk = Desk::new().await;
    let mut bytes = png(40, 20, BLUE);
    bytes.resize(MAX_BODY, 0);
    for (extra, status) in [(0, 204), (1, 413)] {
        let mut bytes = bytes.clone();
        bytes.extend(vec![0; extra]);
        let reply = put_logo(&desk.app, &desk.tenant, bytes)
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.status, status, "{:?}", reply.text);
    }
}

#[tokio::test]
async fn quem_pode_trocar() {
    let desk = Desk::new().await;
    for (role, status) in [("admin", 204), ("sales", 403), ("viewer", 403)] {
        let person = desk.app.joins(&desk.tenant, role).await;
        for method in [Method::PUT, Method::DELETE, Method::PUT] {
            let call = logo(&desk.app, &desk.tenant, method.clone());
            let call = if method == Method::PUT {
                call.file("image/png", png(4, 4, BLUE))
            } else {
                call
            };
            let reply = call.session(&person.session).await;
            assert_eq!(reply.status, status, "{role} {method}");
        }
        let read = logo(&desk.app, &desk.tenant, Method::GET).session(&person.session);
        assert_eq!(read.await.status, StatusCode::OK, "{role}");
    }
}

#[tokio::test]
async fn logo_de_outra_empresa() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let sent = put_logo(&other.app, &other.tenant, png(4, 4, RED)).session(&other.ana.session);
    assert_eq!(sent.await.status, StatusCode::NO_CONTENT);
    for method in [Method::GET, Method::PUT, Method::DELETE] {
        let reply = logo(&desk.app, &other.tenant, method.clone())
            .file("image/png", png(4, 4, BLUE))
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (404, "not-found"), "{method}");
    }
    assert_eq!(other.logo_color().await, Some(RED));
    assert_eq!(desk.logo_color().await, None);
}

#[tokio::test]
async fn limite_de_trocas() {
    let desk = Desk::new().await;
    let send = |bytes| put_logo(&desk.app, &desk.tenant, bytes).session(&desk.ana.session);
    for round in 0..10 {
        // As recusadas também gastam: conferir uma imagem custa o mesmo.
        let (bytes, status) = if round % 2 == 0 {
            (png(4, 4, BLUE), 204)
        } else {
            (b"nada".to_vec(), 422)
        };
        assert_eq!(send(bytes).await.status, status, "{round}");
    }
    let reply = send(png(4, 4, RED)).await;
    assert_eq!(reply.problem(), (429, "rate-limited"));
    assert!(reply.headers.contains_key(header::RETRY_AFTER));
    assert_eq!(desk.logo_color().await, Some(BLUE));
}

#[tokio::test]
async fn troca_e_auditoria_andam_juntas() {
    let desk = Desk::new().await;
    let sent = put_logo(&desk.app, &desk.tenant, png(4, 4, BLUE)).session(&desk.ana.session);
    assert_eq!(sent.await.status, StatusCode::NO_CONTENT);
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = unaudited_pool()).await;
    for method in [Method::PUT, Method::DELETE] {
        let reply = logo(&broken, &desk.tenant, method.clone())
            .file("image/png", png(4, 4, RED))
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{method}");
    }
    assert_eq!(desk.logo_color().await, Some(BLUE));
}
