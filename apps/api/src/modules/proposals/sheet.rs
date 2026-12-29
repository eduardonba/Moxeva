//! O que vai escrito no PDF, já em português. Parte do mesmo documento que a página mostra, e os
//! dois dizem a mesma coisa.

use documents::{Sheet, SheetItem};
use time::Date;

use super::{
    document::{DocumentItem, ProposalDocument, StoredDocument},
    state::ProposalState,
};
use crate::shared::date;

/// Quem deu a resposta.
#[derive(Clone, Copy, Debug)]
pub enum Signer<'a> {
    /// O nome que o cliente digitou.
    Client(&'a str),
    /// A empresa registrou o que ouviu dele.
    Company(&'a str),
}

pub fn proposal(doc: &ProposalDocument, notice: Option<String>, logo: Option<Vec<u8>>) -> Sheet {
    let version = (doc.version > 1).then(|| format!("Versão {}", doc.version));
    let on = |label, day: Option<Date>| day.map(|day| format!("{label} {}", date::written(day)));
    let facts = [
        version,
        on("Enviada em", doc.sent_on),
        on("Válida até", doc.valid_until),
    ];
    Sheet {
        heading: format!("Proposta {}", doc.number),
        facts: facts.into_iter().flatten().collect(),
        notice,
        title: doc.title.clone(),
        intro: doc.intro.clone(),
        closing: labeled("Condições", doc.terms.as_ref()),
        ..common(doc, logo)
    }
}

/// O orçamento tem título, validade e observações próprios.
pub fn budget(doc: &StoredDocument, logo: Option<Vec<u8>>) -> Sheet {
    let (shown, source) = (&doc.shown, &doc.source);
    let valid = source.valid_until.map(date::written);
    Sheet {
        heading: format!("Orçamento {}", shown.number),
        facts: valid
            .map(|day| format!("Válido até {day}"))
            .into_iter()
            .collect(),
        title: source.title.clone(),
        closing: labeled("Observações", source.notes.as_ref()),
        ..common(shown, logo)
    }
}

/// O que é igual nas duas folhas.
fn common(doc: &ProposalDocument, logo: Option<Vec<u8>>) -> Sheet {
    let (company, customer) = (&doc.company, &doc.customer);
    let company = std::iter::once(&company.name)
        .chain(
            [&company.legal_name, &company.document]
                .into_iter()
                .flatten(),
        )
        .chain(&company.address)
        .chain([&company.email, &company.phone].into_iter().flatten());
    let row = |label: &str, value: String| (label.to_owned(), value);
    let mut totals = Vec::new();
    if doc.discount.is_some() {
        totals.push(row("Subtotal", doc.subtotal.written()));
        totals.push(row("Desconto", doc.discount_total.written()));
    }
    totals.push(row("Total", doc.total.written()));
    Sheet {
        company: company.cloned().collect(),
        customer: std::iter::once(&customer.name)
            .chain(&customer.document)
            .cloned()
            .collect(),
        items: doc.items.iter().map(item).collect(),
        totals,
        logo,
        ..Sheet::default()
    }
}

fn item(item: &DocumentItem) -> SheetItem {
    SheetItem {
        name: item.name.clone(),
        description: item.description.clone(),
        quantity: format!("{} {}", item.quantity.written(), item.unit),
        unit_price: item.unit_price.written(),
        discount: item.discount.map(|discount| discount.written()),
        total: item.total.written(),
    }
}

fn labeled(label: &str, text: Option<&String>) -> Option<(String, String)> {
    text.map(|text| (label.to_owned(), text.clone()))
}

/// O aviso no alto da folha. `closed_on` é o dia em que a proposta foi respondida, venceu ou foi
/// cancelada. Em aberto não há o que avisar.
pub fn notice(
    state: ProposalState,
    closed_on: Option<Date>,
    by: Option<Signer<'_>>,
) -> Option<String> {
    let day = date::written(closed_on?);
    let answered = |answer: &str| {
        Some(match by? {
            Signer::Client(name) => format!("{answer} por {name} em {day}."),
            Signer::Company(name) => {
                let answer = answer.to_lowercase();
                format!("Registrada como {answer} por {name} em {day}.")
            }
        })
    };
    match state {
        ProposalState::Draft | ProposalState::Sent | ProposalState::Viewed => None,
        ProposalState::Approved => answered("Aprovada"),
        ProposalState::Rejected => answered("Recusada"),
        ProposalState::Expired => Some(format!("Esta proposta venceu em {day}.")),
        ProposalState::Canceled => Some(format!(
            "Esta proposta foi cancelada em {day} e não vale mais."
        )),
    }
}

pub fn proposal_file(doc: &ProposalDocument) -> String {
    match doc.version {
        1 => format!("proposta-{}.pdf", doc.number),
        version => format!("proposta-{}-v{version}.pdf", doc.number),
    }
}

pub fn budget_file(doc: &StoredDocument) -> String {
    format!("orcamento-{}.pdf", doc.shown.number)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::macros::date;
    use uuid::Uuid;

    use super::*;
    use crate::{
        modules::{
            budgets::calc::{Discount, DiscountKind},
            proposals::document::{DocumentCompany, DocumentCustomer, Source},
        },
        shared::{
            money::{Money, Quantity},
            tax_id,
        },
    };

    fn money(text: &str) -> Money {
        Money::parse(text).unwrap()
    }

    fn stored() -> StoredDocument {
        let text = |value: &str| Some(value.to_owned());
        let percent = Discount {
            kind: DiscountKind::Percent,
            value: money("7.50"),
        };
        let fixed = Discount {
            kind: DiscountKind::Amount,
            value: money("1000.00"),
        };
        StoredDocument {
            shown: ProposalDocument {
                format: 1,
                number: 12,
                version: 2,
                title: "Título da proposta".to_owned(),
                intro: text("Olá!"),
                terms: text("Em 2 vezes."),
                sent_on: Some(date!(2026 - 12 - 26)),
                valid_until: Some(date!(2027 - 01 - 10)),
                company: DocumentCompany {
                    name: "Ateliê Lume".to_owned(),
                    legal_name: text("Lume Ltda"),
                    document: text("CNPJ 12.345.678/0001-95"),
                    email: text("contato@lume.example"),
                    phone: text("(11) 98765-4321"),
                    address: vec!["Rua das Flores, 10".to_owned(), "Santos - SP".to_owned()],
                },
                customer: DocumentCustomer {
                    name: "Ana Lima".to_owned(),
                    document: tax_id::discreet("52998224725"),
                },
                items: vec![DocumentItem {
                    name: "Instalação".to_owned(),
                    description: text("Com material"),
                    unit: "hora".to_owned(),
                    quantity: Quantity::parse("1500.5").unwrap(),
                    unit_price: money("33.33"),
                    discount: Some(percent),
                    total: money("46260.79"),
                }],
                subtotal: money("46260.79"),
                discount: Some(fixed),
                discount_total: money("1000.00"),
                total: money("45260.79"),
            },
            source: Source {
                title: "Título do orçamento".to_owned(),
                notes: text("Falar com a portaria"),
                valid_until: Some(date!(2027 - 02 - 01)),
                catalog_item_ids: vec![Some(Uuid::nil())],
            },
        }
    }

    fn closing(label: &str, text: &str) -> Option<(String, String)> {
        Some((label.to_owned(), text.to_owned()))
    }

    #[test]
    fn folha_da_proposta() {
        let mut doc = stored().shown;
        let sheet = proposal(&doc, Some("Aviso".to_owned()), Some(vec![1]));
        assert_eq!(sheet.heading, "Proposta 12");
        assert_eq!(
            sheet.facts,
            ["Versão 2", "Enviada em 26/12/2026", "Válida até 10/01/2027"]
        );
        assert_eq!(sheet.notice.as_deref(), Some("Aviso"));
        assert_eq!(sheet.title, "Título da proposta");
        assert_eq!(sheet.intro.as_deref(), Some("Olá!"));
        assert_eq!(sheet.closing, closing("Condições", "Em 2 vezes."));
        assert_eq!(sheet.logo, Some(vec![1]));
        assert_eq!(
            sheet.company,
            [
                "Ateliê Lume",
                "Lume Ltda",
                "CNPJ 12.345.678/0001-95",
                "Rua das Flores, 10",
                "Santos - SP",
                "contato@lume.example",
                "(11) 98765-4321"
            ]
        );
        let item = &sheet.items[0];
        let numbers = [&item.quantity, &item.unit_price, &item.total];
        assert_eq!(
            numbers,
            ["1.500,5 hora", "R$\u{a0}33,33", "R$\u{a0}46.260,79"]
        );
        assert_eq!(item.discount.as_deref(), Some("7,5%"));
        let totals: Vec<_> = sheet
            .totals
            .iter()
            .map(|(label, value)| (label.as_str(), value.as_str()))
            .collect();
        assert_eq!(
            totals,
            [
                ("Subtotal", "R$\u{a0}46.260,79"),
                ("Desconto", "R$\u{a0}1.000,00"),
                ("Total", "R$\u{a0}45.260,79")
            ]
        );

        // Sem o que é opcional, nenhuma linha vazia no lugar.
        (doc.version, doc.discount) = (1, None);
        (doc.sent_on, doc.valid_until, doc.terms) = (None, None, None);
        let sheet = proposal(&doc, None, None);
        assert!(sheet.facts.is_empty(), "{:?}", sheet.facts);
        assert_eq!(sheet.closing, None);
        assert_eq!(sheet.totals.len(), 1);
    }

    /// Nada da proposta aparece no PDF do orçamento.
    #[test]
    fn folha_do_orcamento() {
        let sheet = budget(&stored(), None);
        assert_eq!(sheet.heading, "Orçamento 12");
        assert_eq!(sheet.facts, ["Válido até 01/02/2027"]);
        assert_eq!(sheet.title, "Título do orçamento");
        assert_eq!((sheet.notice, sheet.intro), (None, None));
        assert_eq!(
            sheet.closing,
            closing("Observações", "Falar com a portaria")
        );
        assert_eq!((sheet.items.len(), sheet.totals.len()), (1, 3));
    }

    #[test]
    fn folha_mascara_o_cpf() {
        let doc = stored();
        for sheet in [proposal(&doc.shown, None, None), budget(&doc, None)] {
            assert_eq!(sheet.customer, ["Ana Lima", "CPF ***.982.247-**"]);
            let all = format!("{sheet:?}");
            assert!(!all.contains("529") && !all.contains("4725"), "{all}");
        }
    }

    #[test]
    fn folha_diz_que_nao_vale_mais() {
        let maria = Some(Signer::Client("Maria Souza"));
        let company = Some(Signer::Company("Ateliê Lume"));
        for (state, by, expected) in [
            (ProposalState::Sent, None, None),
            (ProposalState::Viewed, None, None),
            (
                ProposalState::Approved,
                maria,
                Some("Aprovada por Maria Souza em 26/12/2026."),
            ),
            (
                ProposalState::Approved,
                company,
                Some("Registrada como aprovada por Ateliê Lume em 26/12/2026."),
            ),
            (
                ProposalState::Rejected,
                maria,
                Some("Recusada por Maria Souza em 26/12/2026."),
            ),
            (
                ProposalState::Rejected,
                company,
                Some("Registrada como recusada por Ateliê Lume em 26/12/2026."),
            ),
            (
                ProposalState::Expired,
                None,
                Some("Esta proposta venceu em 26/12/2026."),
            ),
            (
                ProposalState::Canceled,
                None,
                Some("Esta proposta foi cancelada em 26/12/2026 e não vale mais."),
            ),
        ] {
            let found = notice(state, Some(date!(2026 - 12 - 26)), by);
            assert_eq!(found.as_deref(), expected, "{state:?}");
        }
    }

    #[test]
    fn nome_do_arquivo_e_fixo() {
        let mut doc = stored();
        assert_eq!(budget_file(&doc), "orcamento-12.pdf");
        assert_eq!(proposal_file(&doc.shown), "proposta-12-v2.pdf");
        doc.shown.version = 1;
        assert_eq!(proposal_file(&doc.shown), "proposta-12.pdf");
    }
}
