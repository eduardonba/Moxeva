//! Folha de orçamentos e propostas em PDF.
//!
//! Recebe dados prontos e devolve bytes. Não conhece banco nem HTTP, e o modelo não alcança
//! disco, rede nem pacotes (ADR-0007).

mod text;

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
    /// "Proposta 12" ou "Orçamento 12". É também o título do arquivo.
    pub heading: String,
    /// "Versão 2", "Enviada em 26/12/2026", "Válida até 10/01/2027".
    pub facts: Vec<String>,
    /// "Esta proposta foi cancelada."
    pub notice: Option<String>,
    pub title: String,
    /// O nome primeiro.
    pub company: Vec<String>,
    /// O nome primeiro.
    pub customer: Vec<String>,
    pub intro: Option<String>,
    pub items: Vec<SheetItem>,
    /// O último é o total, em destaque.
    pub totals: Vec<(String, String)>,
    /// ("Condições", texto) ou ("Observações", texto).
    pub closing: Option<(String, String)>,
    /// PNG.
    #[serde(skip)]
    pub logo: Option<Vec<u8>>,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct SheetItem {
    pub name: String,
    pub description: Option<String>,
    pub quantity: String,
    pub unit_price: String,
    pub discount: Option<String>,
    pub total: String,
}

impl Sheet {
    /// A mesma folha, com todos os textos prontos para a fonte.
    fn printable(&self, covers: impl Fn(char) -> bool) -> Self {
        let text = |text: &String| text::printable(text, &covers);
        let maybe = |value: &Option<String>| value.as_ref().map(text);
        let pair = |(label, value): &(String, String)| (text(label), text(value));
        Self {
            heading: text(&self.heading),
            facts: self.facts.iter().map(text).collect(),
            notice: maybe(&self.notice),
            title: text(&self.title),
            company: self.company.iter().map(text).collect(),
            customer: self.customer.iter().map(text).collect(),
            intro: maybe(&self.intro),
            items: self
                .items
                .iter()
                .map(|item| SheetItem {
                    name: text(&item.name),
                    description: maybe(&item.description),
                    quantity: text(&item.quantity),
                    unit_price: text(&item.unit_price),
                    discount: maybe(&item.discount),
                    total: text(&item.total),
                })
                .collect(),
            totals: self.totals.iter().map(pair).collect(),
            closing: self.closing.as_ref().map(pair),
            logo: self.logo.clone(),
        }
    }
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
    typst_pdf::pdf(&layout(sheet)?, &PdfOptions::default())
        .map_err(|errors| RenderError::from_diagnostics(&errors))
}

/// As páginas prontas, antes de virarem PDF. É daqui que os testes leem o texto.
fn layout(sheet: &Sheet) -> Result<PagedDocument, RenderError> {
    typst::compile(&SheetWorld::new(sheet)?)
        .output
        .map_err(|errors| RenderError::from_diagnostics(&errors))
}

/// O Typst guarda o que já gerou, com dados de clientes, até alguém mandar esvaziar.
struct ForgetOnDrop;

impl Drop for ForgetOnDrop {
    fn drop(&mut self) {
        comemo::evict(0);
        #[cfg(test)]
        tests::FORGOTTEN.set(tests::FORGOTTEN.get() + 1);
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
        // As quatro têm as mesmas letras.
        let covers = |c| {
            fixed
                .fonts
                .iter()
                .all(|font| font.info().coverage.contains(u32::from(c)))
        };
        let data = serde_json::to_vec(&sheet.printable(covers))
            .map_err(|error| RenderError(error.to_string()))?;
        // O texto digitado entra só como dado, nunca como código do modelo.
        let mut inputs = Dict::new();
        inputs.insert("data".into(), Bytes::new(data).into_value());
        if let Some(logo) = &sheet.logo {
            inputs.insert("logo".into(), Bytes::new(logo.clone()).into_value());
        }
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
mod tests;
