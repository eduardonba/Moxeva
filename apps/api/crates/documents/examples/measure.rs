//! Mede a geração de um PDF: `cargo run --release -p documents --example measure -- 200 20`.
//! Os números são os itens e as rodadas. Com um terceiro argumento, guarda o último PDF ali.

use std::time::Instant;

use documents::{Sheet, SheetItem, render};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Só dizem quantos itens medir e onde guardar: nenhuma decisão de segurança depende deles.
    // nosemgrep: rust.lang.security.args.args
    let mut args = std::env::args().skip(1);
    let count: usize = args.next().map_or(Ok(200), |count| count.parse())?;
    let rounds = args
        .next()
        .map_or(Ok(20), |rounds| rounds.parse::<usize>())?
        .max(1);
    let sheet = Sheet {
        heading: "Proposta 12".to_owned(),
        title: "Reforma da vitrine e identidade visual".to_owned(),
        items: (1..=count)
            .map(|number| SheetItem {
                name: format!("Serviço de número {number}"),
                description: Some("Descrição do serviço, com acentuação. ".repeat(13)),
                quantity: "1,5 hora".to_owned(),
                unit_price: "R$ 1.234,56".to_owned(),
                discount: None,
                total: "R$ 1.851,84".to_owned(),
            })
            .collect(),
        totals: vec![("Total".to_owned(), "R$ 370.368,00".to_owned())],
        ..Sheet::default()
    };

    let mut times = Vec::with_capacity(rounds);
    let mut pdf = Vec::new();
    for _ in 0..rounds {
        let start = Instant::now();
        pdf = render(&sheet)?;
        times.push(start.elapsed());
    }
    let first = times[0];
    times.sort();
    println!(
        "{count} itens, {rounds} rodadas: mediana {:?}, primeira {first:?}, pior {:?}, {} KB",
        times[rounds / 2],
        times[rounds - 1],
        pdf.len() / 1024
    );
    if let Some(path) = args.next() {
        std::fs::write(path, pdf)?;
    }
    Ok(())
}
