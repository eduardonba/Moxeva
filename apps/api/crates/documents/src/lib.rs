//! Folha de orçamentos e propostas em PDF.
//!
//! Recebe dados prontos e devolve bytes. Não conhece banco nem HTTP, e o modelo não alcança
//! disco, rede nem pacotes (ADR-0007).

use std::sync::LazyLock;

use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Dict, Duration, IntoValue};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

/// Tudo já formatado em português: aqui não se fazem contas.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Sheet {
    /// "Proposta 12" ou "Orçamento 12".
    pub heading: String,
    pub title: String,
    pub items: Vec<SheetItem>,
    /// O último é o total, em destaque.
    pub totals: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct SheetItem {
    pub name: String,
    pub description: Option<String>,
    pub quantity: String,
    pub unit_price: String,
    pub total: String,
}

#[derive(Debug, thiserror::Error)]
#[error("falha ao gerar o PDF: {0}")]
pub struct RenderError(String);

impl RenderError {
    fn from_diagnostics(errors: &[SourceDiagnostic]) -> Self {
        let messages: Vec<&str> = errors.iter().map(|error| error.message.as_str()).collect();
        Self(messages.join("; "))
    }
}

/// Gera o PDF. Ocupa a CPU até terminar e não pode ser interrompido.
pub fn render(sheet: &Sheet) -> Result<Vec<u8>, RenderError> {
    // Antes de tudo, para valer também quando a geração falha.
    let _memory = ForgetOnDrop;
    let world = SheetWorld::new(sheet)?;
    let document: PagedDocument = typst::compile(&world)
        .output
        .map_err(|errors| RenderError::from_diagnostics(&errors))?;
    typst_pdf::pdf(&document, &PdfOptions::default())
        .map_err(|errors| RenderError::from_diagnostics(&errors))
}

/// O Typst guarda o que já gerou, com dados de clientes, até alguém mandar esvaziar.
struct ForgetOnDrop;

impl Drop for ForgetOnDrop {
    fn drop(&mut self) {
        comemo::evict(0);
    }
}

/// O que não muda de um PDF para outro.
struct Fixed {
    template: Source,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
}

static FIXED: LazyLock<Result<Fixed, RenderError>> = LazyLock::new(|| {
    let path = VirtualPath::new("sheet.typ").map_err(|error| RenderError(format!("{error:?}")))?;
    let id = FileId::new(RootedPath::new(VirtualRoot::Project, path));
    let files: [&'static [u8]; 4] = [
        include_bytes!("../fonts/Inter-Regular.ttf"),
        include_bytes!("../fonts/Inter-Medium.ttf"),
        include_bytes!("../fonts/Inter-SemiBold.ttf"),
        include_bytes!("../fonts/Inter-Bold.ttf"),
    ];
    let fonts: Vec<Font> = files
        .into_iter()
        .filter_map(|file| Font::new(Bytes::new(file), 0))
        .collect();
    if fonts.len() != files.len() {
        return Err(RenderError("fonte ilegível".to_owned()));
    }
    Ok(Fixed {
        template: Source::new(id, include_str!("sheet.typ").to_owned()),
        book: LazyHash::new(FontBook::from_fonts(&fonts)),
        fonts,
    })
});

/// Tudo o que o modelo enxerga: ele mesmo, a Inter e os dados desta folha.
struct SheetWorld {
    library: LazyHash<Library>,
    fixed: &'static Fixed,
}

impl SheetWorld {
    fn new(sheet: &Sheet) -> Result<Self, RenderError> {
        let fixed = FIXED
            .as_ref()
            .map_err(|error| RenderError(error.0.clone()))?;
        let data = serde_json::to_vec(sheet).map_err(|error| RenderError(error.to_string()))?;
        // O texto digitado entra só como dado, nunca como código do modelo.
        let mut inputs = Dict::new();
        inputs.insert("data".into(), Bytes::new(data).into_value());
        let library = Library::builder().with_inputs(inputs).build();
        Ok(Self {
            library: LazyHash::new(library),
            fixed,
        })
    }
}

impl World for SheetWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.fixed.book
    }

    fn main(&self) -> FileId {
        self.fixed.template.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main() {
            Ok(self.fixed.template.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }

    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fixed.fonts.get(index).cloned()
    }

    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gera_um_pdf() -> Result<(), RenderError> {
        let sheet = Sheet {
            heading: "Proposta 12".to_owned(),
            title: "Reforma".to_owned(),
            items: vec![SheetItem {
                name: "Serviço".to_owned(),
                ..SheetItem::default()
            }],
            totals: vec![("Total".to_owned(), "R$ 10,00".to_owned())],
        };
        assert!(render(&sheet)?.starts_with(b"%PDF"));
        Ok(())
    }

    #[test]
    fn gerador_nao_alcanca_arquivos() -> Result<(), RenderError> {
        let world = SheetWorld::new(&Sheet::default())?;
        let path =
            VirtualPath::new("etc/passwd").map_err(|error| RenderError(format!("{error:?}")))?;
        let other = FileId::new(RootedPath::new(VirtualRoot::Project, path));
        assert_eq!(world.file(other), Err(FileError::AccessDenied));
        assert_eq!(world.file(world.main()), Err(FileError::AccessDenied));
        assert!(matches!(world.source(other), Err(FileError::AccessDenied)));
        Ok(())
    }
}
