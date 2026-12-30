use std::cell::Cell;

use typst::layout::{Frame, FrameItem};
use typst_pdf::{PdfStandard, PdfStandards};

use super::*;

thread_local! {
    /// Quantas vezes a memória do Typst foi esvaziada neste teste.
    pub(super) static FORGOTTEN: Cell<usize> = const { Cell::new(0) };
}

/// PNG de 1 × 1.
const LOGO: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

type Outcome = Result<(), RenderError>;

/// Um pedaço de texto e onde ele ficou, em pontos.
#[derive(Debug)]
struct Run {
    page: usize,
    left: f64,
    right: f64,
    y: f64,
    text: String,
}

fn runs(document: &PagedDocument) -> Vec<Run> {
    fn walk(frame: &Frame, page: usize, x: f64, y: f64, found: &mut Vec<Run>) {
        for (point, item) in frame.items() {
            let (x, y) = (x + point.x.to_pt(), y + point.y.to_pt());
            match item {
                FrameItem::Group(group) => {
                    let (dx, dy) = (group.transform.tx.to_pt(), group.transform.ty.to_pt());
                    walk(&group.frame, page, x + dx, y + dy, found);
                }
                FrameItem::Text(text) => found.push(Run {
                    page,
                    left: x,
                    right: x + text.width().to_pt(),
                    y,
                    text: text.text.to_string(),
                }),
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    for (page, content) in document.pages().iter().enumerate() {
        walk(&content.frame, page, 0.0, 0.0, &mut found);
    }
    found
}

/// O texto todo, sem espaços nem quebras: a linha em que cada palavra caiu não importa.
fn squeezed(runs: &[Run]) -> String {
    squeeze(&runs.iter().map(|run| run.text.as_str()).collect::<String>())
}

fn squeeze(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{200b}')
        .collect()
}

fn position<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    runs.iter()
        .find(|run| run.text.trim() == text)
        .unwrap_or_else(|| panic!("falta {text}"))
}

fn item(number: usize) -> SheetItem {
    SheetItem {
        name: format!("Serviço {number}"),
        description: Some("Com acabamento".to_owned()),
        quantity: "1,5 hora".to_owned(),
        unit_price: "R$ 100,00".to_owned(),
        discount: None,
        total: "R$ 150,00".to_owned(),
    }
}

fn sheet(items: usize) -> Sheet {
    Sheet {
        heading: "Proposta 12".to_owned(),
        facts: vec!["Versão 2".to_owned(), "Válida até 10/01/2027".to_owned()],
        notice: None,
        title: "Reforma da vitrine".to_owned(),
        company: vec!["Ateliê Lume".to_owned(), "contato@lume.test".to_owned()],
        customer: vec!["Maria Souza".to_owned()],
        intro: Some("Como combinamos.".to_owned()),
        items: (1..=items).map(item).collect(),
        totals: vec![
            ("Subtotal".to_owned(), "R$ 20,00".to_owned()),
            ("Desconto".to_owned(), "R$ 1,00".to_owned()),
            ("Total geral".to_owned(), "R$ 19,00".to_owned()),
        ],
        closing: Some(("Condições".to_owned(), "Metade na entrada.".to_owned())),
        logo: None,
    }
}

#[test]
fn cabecalho_repete_em_cada_pagina() -> Outcome {
    let document = layout(&sheet(200))?;
    let runs = runs(&document);
    let pages = document.pages().len();
    assert!(pages > 1);
    for page in 0..pages {
        let on_page = |text: &str| {
            runs.iter()
                .filter(|run| run.page == page && run.text.starts_with(text))
                .count()
        };
        let expected = usize::from(on_page("Serviço") > 0);
        assert_eq!(on_page("Quantidade"), expected, "página {page}");
        let footer = squeeze(&format!("Proposta 12 · Página {} de {pages}", page + 1));
        let text: Vec<Run> = self::runs(&document)
            .into_iter()
            .filter(|r| r.page == page)
            .collect();
        assert!(squeezed(&text).contains(&footer), "página {page}");
    }
    Ok(())
}

#[test]
fn item_nao_se_parte_entre_paginas() -> Outcome {
    let mut sheet = sheet(60);
    for (index, item) in sheet.items.iter_mut().enumerate() {
        item.name = format!("Começo{index}.");
        item.description = Some(format!("a\nb\nc\nd\nFim{index}."));
    }
    let runs = runs(&layout(&sheet)?);
    for index in 0..60 {
        let start = position(&runs, &format!("Começo{index}."));
        assert_eq!(
            start.page,
            position(&runs, &format!("Fim{index}.")).page,
            "item {index}"
        );
    }
    Ok(())
}

#[test]
fn item_maior_que_a_pagina_aparece_inteiro() -> Outcome {
    for position_in_table in [0, 1] {
        let mut sheet = sheet(2);
        let lines: Vec<String> = (0..120).map(|line| format!("l{line}.")).collect();
        sheet.items[position_in_table].description = Some(lines.join("\n"));
        let document = layout(&sheet)?;
        let bottom = document.pages()[0].frame.height().to_pt();
        let runs = runs(&document);
        for line in lines {
            assert!(
                position(&runs, &line).y < bottom - 50.0,
                "{line} saiu da página"
            );
        }
    }
    Ok(())
}

#[test]
fn codigo_do_typst_sai_como_foi_digitado() -> Outcome {
    for code in [
        "#eval(\"1+1\")",
        "$x$",
        "*a*",
        "@b",
        "= T",
        "#image(\"/etc/p\")",
        "// c",
        "\\ -- ~",
    ] {
        let text = || code.to_owned();
        let sheet = Sheet {
            heading: text(),
            facts: vec![text()],
            notice: Some(text()),
            title: text(),
            company: vec![text(), text()],
            customer: vec![text(), text()],
            intro: Some(text()),
            items: vec![SheetItem {
                name: text(),
                description: Some(text()),
                quantity: text(),
                unit_price: text(),
                discount: Some(text()),
                total: text(),
            }],
            totals: vec![(text(), text())],
            closing: Some((text(), text())),
            logo: None,
        };
        let found = squeezed(&runs(&layout(&sheet)?))
            .matches(&squeeze(code))
            .count();
        // Os 19 campos, e o título do arquivo outra vez no rodapé.
        assert_eq!(found, 20, "{code}");
    }
    Ok(())
}

#[test]
fn gerador_nao_alcanca_arquivos() -> Outcome {
    let world = SheetWorld::new(&Sheet::default())?;
    let path = || VirtualPath::new("etc/passwd").map_err(|error| RenderError(format!("{error:?}")));
    let package = "@preview/tablex:0.0.9"
        .parse()
        .map_err(|error| RenderError(format!("{error}")))?;
    for root in [VirtualRoot::Project, VirtualRoot::Package(package)] {
        let other = FileId::new(RootedPath::new(root, path()?));
        assert_eq!(world.file(other), Err(FileError::AccessDenied));
        assert!(matches!(world.source(other), Err(FileError::AccessDenied)));
    }
    assert_eq!(world.file(world.main()), Err(FileError::AccessDenied));
    Ok(())
}

#[test]
fn emoji_some_e_letra_sem_desenho_vira_interrogacao() -> Outcome {
    let mut sheet = sheet(1);
    sheet.title = "Festa 🎉 da Ana".to_owned();
    sheet.customer = vec!["山田".to_owned()];
    sheet.items[0].name = "Feito ✓".to_owned();
    assert!(render(&sheet)?.starts_with(b"%PDF"));
    let runs = runs(&layout(&sheet)?);
    position(&runs, "Festa da Ana");
    position(&runs, "??");
    position(&runs, "Feito ✓");
    Ok(())
}

/// Os maiores valores que cabem no banco: a coluna do item fica no mínimo.
fn largest(sheet: &mut Sheet) {
    let money = "R$\u{a0}999.999.999.999,99".to_owned();
    for item in &mut sheet.items {
        item.unit_price = money.clone();
        item.discount = Some(money.clone());
        item.total = money.clone();
    }
    for (_, value) in &mut sheet.totals {
        *value = money.clone();
    }
}

#[test]
fn texto_nao_invade_a_coluna_do_lado() -> Outcome {
    let words = ["Impermeabilização", &"W".repeat(24), &"W".repeat(120)];
    for (word, large) in words.iter().flat_map(|word| [(word, false), (word, true)]) {
        let mut sheet = sheet(1);
        sheet.items[0].name = (*word).to_owned();
        sheet.items[0].description = Some((*word).to_owned());
        sheet.items[0].quantity = "999.999.999,999 MMMMMMMMMMMM".to_owned();
        if large {
            largest(&mut sheet);
        }
        let runs = runs(&layout(&sheet)?);
        let row = position(&runs, "Quantidade");
        let price = position(&runs, &sheet.items[0].unit_price).left;
        let (mut name, mut quantity) = (String::new(), String::new());
        let below = |run: &&Run| run.page > row.page || run.y > row.y;
        for run in runs.iter().filter(below) {
            if run.left < row.left - 1.0 && word.contains(&squeeze(&run.text)) {
                assert!(run.right <= row.left, "{word} {large}: {run:?}");
                name.push_str(&run.text);
            } else if run.left > row.left - 1.0
                && squeeze(&sheet.items[0].quantity).contains(&squeeze(&run.text))
            {
                assert!(
                    run.right <= price,
                    "{word} {large}: {run:?} passa de {price}"
                );
                quantity.push_str(&run.text);
            }
        }
        // Quebrar não pode sumir com nada.
        assert_eq!(squeeze(&name), word.repeat(2));
        assert_eq!(squeeze(&quantity), squeeze(&sheet.items[0].quantity));
        let page = 595.3 - 56.0;
        assert!(
            runs.iter().all(|run| run.right <= page),
            "algo saiu da margem"
        );
    }
    Ok(())
}

#[test]
fn palavra_que_cabe_nao_quebra() -> Outcome {
    let mut sheet = sheet(1);
    sheet.items[0].name = "Impermeabilização".to_owned();
    sheet.items[0].quantity = "1,5 quilogramas".to_owned();
    let runs = runs(&layout(&sheet)?);
    position(&runs, "Impermeabilização");
    assert!(runs.iter().any(|run| run.text.contains("quilogramas")));
    Ok(())
}

/// Poucas quebras, mas uma linha que ocupa várias.
#[test]
fn item_alto_sem_muitas_quebras_aparece_inteiro() -> Outcome {
    for large in [false, true] {
        let mut sheet = sheet(2);
        let lines: Vec<String> = (0..39).map(|line| format!("l{line}.")).collect();
        let words: Vec<String> = (0..60).map(|word| format!("p{word}.")).collect();
        for item in &mut sheet.items {
            item.description = Some(format!("{}\n{}", lines.join("\n"), words.join(" ")));
        }
        if large {
            largest(&mut sheet);
        }
        let document = layout(&sheet)?;
        let bottom = document.pages()[0].frame.height().to_pt() - 50.0;
        let runs = runs(&document);
        let body = runs.iter().filter(|run| !run.text.contains("Página"));
        let text: String = body.clone().map(|run| run.text.as_str()).collect();
        assert_eq!(text.matches("p59.").count(), 2);
        let footer = |run: &&Run| run.y > bottom + 10.0 && run.y < bottom + 40.0;
        let lost: Vec<&Run> = body.filter(|run| run.y > bottom && !footer(run)).collect();
        assert!(lost.is_empty(), "{large}: {lost:?}");
    }
    Ok(())
}

#[test]
fn quebras_de_linha_sao_mantidas() -> Outcome {
    let mut sheet = sheet(1);
    sheet.intro = Some("Um.\nDois.\n\nQuatro.".to_owned());
    let runs = runs(&layout(&sheet)?);
    let y = |text| position(&runs, text).y;
    let line = y("Dois.") - y("Um.");
    assert!(line > 0.0);
    assert!((y("Quatro.") - y("Dois.") - 2.0 * line).abs() < 0.1);
    Ok(())
}

#[test]
fn total_nao_fica_sozinho() -> Outcome {
    for count in 1..=60 {
        let runs = runs(&layout(&sheet(count))?);
        let last = position(&runs, &format!("Serviço {count}")).page;
        for label in ["Subtotal", "Desconto", "Total geral"] {
            assert_eq!(
                position(&runs, label).page,
                last,
                "{label} com {count} itens"
            );
        }
    }
    Ok(())
}

#[test]
fn coluna_de_desconto_so_se_houver() -> Outcome {
    let mut sheet = sheet(2);
    sheet.totals = vec![("Total geral".to_owned(), "R$ 19,00".to_owned())];
    assert!(!squeezed(&runs(&layout(&sheet)?)).contains("Desconto"));
    sheet.items[1].discount = Some("10%".to_owned());
    let runs = runs(&layout(&sheet)?);
    position(&runs, "Desconto");
    position(&runs, "10%");
    Ok(())
}

#[test]
fn sem_itens_mostra_so_o_total() -> Outcome {
    let runs = runs(&layout(&sheet(0))?);
    position(&runs, "Total geral");
    assert!(!squeezed(&runs).contains("Quantidade"));
    Ok(())
}

#[test]
fn modelo_passa_na_norma_de_acessibilidade() -> Outcome {
    let mut sheet = sheet(200);
    sheet.logo = Some(LOGO.to_vec());
    sheet.items[3].discount = Some("10%".to_owned());
    sheet.notice = Some("Esta proposta foi cancelada.".to_owned());
    let standards = PdfStandards::new(&[PdfStandard::Ua_1])
        .map_err(|error| RenderError(error.message().to_string()))?;
    let options = PdfOptions {
        standards,
        ..PdfOptions::default()
    };
    typst_pdf::pdf(&layout(&sheet)?, &options)
        .map_err(|errors| RenderError::from_diagnostics(&errors))?;
    Ok(())
}

/// O maior documento que a API aceita, com palavras e só com quebras de linha.
#[test]
fn textos_no_limite() -> Outcome {
    for piece in ["palavra ", "a\n"] {
        let filled = |size: usize| piece.repeat(size / piece.len());
        let mut sheet = sheet(200);
        for item in &mut sheet.items {
            item.description = Some(filled(500));
        }
        sheet.intro = Some(filled(5_000));
        sheet.closing = Some(("Condições".to_owned(), filled(10_000)));
        assert!(render(&sheet)?.starts_with(b"%PDF"));
    }
    Ok(())
}

#[test]
fn memoria_e_esvaziada() -> Outcome {
    let before = FORGOTTEN.get();
    render(&sheet(1))?;
    assert_eq!(FORGOTTEN.get(), before + 1);
    let mut broken = sheet(1);
    broken.logo = Some(b"isto nao e uma imagem".to_vec());
    assert!(render(&broken).is_err());
    assert_eq!(FORGOTTEN.get(), before + 2);
    Ok(())
}
