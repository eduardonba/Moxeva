//! A folha da proposta. Num rascunho ela é montada na hora; no envio, a mesma função monta o que
//! fica gravado para sempre (ADR-0019).

use serde::{Deserialize, Serialize};
use time::Date;
use utoipa::ToSchema;
use uuid::Uuid;

use super::dto::ProposalData;
use crate::{
    modules::{
        budgets::{
            calc::{Discount, Totals},
            dto::{BudgetData, BudgetItemData, BudgetRow},
        },
        tenants::profile::Company,
    },
    shared::{
        address::Address,
        date,
        error::AppError,
        money::{Money, Quantity},
        tax_id,
    },
};

/// Formato do que está gravado. Um novo ganha outro número, e o código continua lendo os antigos.
const FORMAT: u8 = 1;

/// Dados da empresa na folha.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct DocumentCompany {
    pub name: String,
    #[schema(required, nullable)]
    pub legal_name: Option<String>,
    /// Com o tipo na frente.
    #[schema(required, nullable, example = "CNPJ 12.345.678/0001-95")]
    pub document: Option<String>,
    #[schema(required, nullable)]
    pub email: Option<String>,
    #[schema(required, nullable)]
    pub phone: Option<String>,
    /// Até duas linhas.
    pub address: Vec<String>,
}

/// Do cliente, só o que identifica a proposta. O link pode ser repassado.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct DocumentCustomer {
    pub name: String,
    /// CNPJ inteiro ou CPF pela metade.
    #[schema(required, nullable, example = "CPF ***.982.247-**")]
    pub document: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct DocumentItem {
    pub name: String,
    #[schema(required, nullable)]
    pub description: Option<String>,
    pub unit: String,
    #[schema(value_type = String, example = "1.5")]
    pub quantity: Quantity,
    #[schema(value_type = String, example = "33.33")]
    pub unit_price: Money,
    #[schema(required, nullable)]
    pub discount: Option<Discount>,
    /// Com o desconto do item.
    #[schema(value_type = String, example = "45.00")]
    pub total: Money,
}

/// O que aparece na folha. É também o que o cliente recebe.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct ProposalDocument {
    pub format: u8,
    /// Número do orçamento.
    pub number: i32,
    pub version: i16,
    pub title: String,
    /// Apresentação, em várias linhas.
    #[schema(required, nullable)]
    pub intro: Option<String>,
    /// Condições, em várias linhas.
    #[schema(required, nullable)]
    pub terms: Option<String>,
    /// Dia do envio. `null` num rascunho.
    #[serde(with = "date::iso")]
    #[schema(required, nullable)]
    pub sent_on: Option<Date>,
    /// Último dia em que a proposta vale.
    #[serde(with = "date::iso")]
    #[schema(required, nullable)]
    pub valid_until: Option<Date>,
    pub company: DocumentCompany,
    pub customer: DocumentCustomer,
    pub items: Vec<DocumentItem>,
    #[schema(value_type = String, example = "45.00")]
    pub subtotal: Money,
    /// Desconto geral.
    #[schema(required, nullable)]
    pub discount: Option<Discount>,
    #[schema(value_type = String, example = "0.00")]
    pub discount_total: Money,
    #[schema(value_type = String, example = "45.00")]
    pub total: Money,
}

/// O que fica gravado: a folha e o que só a empresa vê.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct StoredDocument {
    #[serde(flatten)]
    pub shown: ProposalDocument,
    pub source: Source,
}

/// O que o orçamento tinha no envio e não vai para o cliente. Depois de aprovada, a página do
/// orçamento e a duplicação partem daqui.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Source {
    pub title: String,
    pub notes: Option<String>,
    #[serde(with = "date::iso")]
    pub valid_until: Option<Date>,
    /// Na ordem dos itens.
    pub catalog_item_ids: Vec<Option<Uuid>>,
}

/// O que é da proposta, e não do orçamento.
#[derive(Debug)]
pub struct Texts<'a> {
    pub version: i16,
    pub title: &'a str,
    pub intro: Option<&'a str>,
    pub terms: Option<&'a str>,
    pub valid_until: Option<Date>,
    /// Vazio num rascunho.
    pub sent_on: Option<Date>,
}

impl<'a> Texts<'a> {
    pub fn of(version: i16, data: &'a ProposalData, sent_on: Option<Date>) -> Self {
        Self {
            version,
            title: &data.title,
            intro: data.intro.as_deref(),
            terms: data.terms.as_deref(),
            valid_until: data.valid_until,
            sent_on,
        }
    }
}

/// `customer_document` é o CPF ou CNPJ como está no cadastro. O CPF inteiro não sai daqui.
pub fn build(
    proposal: &Texts<'_>,
    budget: &BudgetRow,
    customer_document: Option<&str>,
    company: &Company,
) -> StoredDocument {
    let (data, totals, profile) = (&budget.data, &budget.totals, &company.profile);
    let items = data.items.iter().zip(&totals.lines);
    StoredDocument {
        shown: ProposalDocument {
            format: FORMAT,
            number: budget.number,
            version: proposal.version,
            title: proposal.title.to_owned(),
            intro: proposal.intro.map(ToOwned::to_owned),
            terms: proposal.terms.map(ToOwned::to_owned),
            sent_on: proposal.sent_on,
            valid_until: proposal.valid_until,
            company: DocumentCompany {
                name: company.name.clone(),
                legal_name: profile.legal_name.clone(),
                document: profile.document.as_deref().and_then(tax_id::written),
                email: profile.email.clone(),
                phone: profile.phone.clone(),
                address: profile.address.as_ref().map(lines).unwrap_or_default(),
            },
            customer: DocumentCustomer {
                name: budget.customer.name.clone(),
                document: customer_document.and_then(tax_id::discreet),
            },
            items: items
                .map(|(item, total)| DocumentItem {
                    name: item.name.clone(),
                    description: item.description.clone(),
                    unit: item.unit.clone(),
                    quantity: item.quantity,
                    unit_price: item.unit_price,
                    discount: item.discount,
                    total: *total,
                })
                .collect(),
            subtotal: totals.subtotal,
            discount: data.discount,
            discount_total: totals.discount_total,
            total: totals.total,
        },
        source: Source {
            title: data.title.clone(),
            notes: data.notes.clone(),
            valid_until: data.valid_until,
            catalog_item_ids: data.items.iter().map(|item| item.catalog_item_id).collect(),
        },
    }
}

/// `Rua das Flores, 10` e `Centro, São Paulo - SP, 01310-100`, sem as partes vazias.
fn lines(address: &Address) -> Vec<String> {
    let join = |parts: &[Option<&str>], separator: &str| {
        let parts: Vec<&str> = parts.iter().copied().flatten().collect();
        (!parts.is_empty()).then(|| parts.join(separator))
    };
    let street = join(
        &[
            address.street.as_deref(),
            address.number.as_deref(),
            address.complement.as_deref(),
        ],
        ", ",
    );
    let city = join(&[address.city.as_deref(), address.state.as_deref()], " - ");
    let postal_code = address
        .postal_code
        .as_deref()
        .and_then(|digits| digits.split_at_checked(5))
        .map(|(start, end)| format!("{start}-{end}"));
    let place = join(
        &[
            address.district.as_deref(),
            city.as_deref(),
            postal_code.as_deref(),
        ],
        ", ",
    );
    [street, place].into_iter().flatten().collect()
}

impl StoredDocument {
    /// O erro não diz o que havia no documento: ele iria para o log.
    pub fn parse(json: &str) -> Result<Self, AppError> {
        let stored: Self = serde_json::from_str(json)
            .map_err(|_| AppError::Internal("documento de proposta ilegível no banco"))?;
        if stored.shown.format != FORMAT {
            return Err(AppError::Internal(
                "documento de proposta de formato desconhecido",
            ));
        }
        Ok(stored)
    }

    pub fn to_json(&self) -> Result<String, AppError> {
        serde_json::to_string(self).map_err(|_| AppError::Internal("proposta que não vira JSON"))
    }

    /// O conteúdo do orçamento como foi enviado.
    pub fn into_content(self, customer_id: Uuid) -> (BudgetData, Totals) {
        let (shown, source) = (self.shown, self.source);
        let mut catalog = source.catalog_item_ids.into_iter();
        let (items, lines) = shown
            .items
            .into_iter()
            .map(|item| {
                let data = BudgetItemData {
                    catalog_item_id: catalog.next().flatten(),
                    name: item.name,
                    description: item.description,
                    unit: item.unit,
                    quantity: item.quantity,
                    unit_price: item.unit_price,
                    discount: item.discount,
                };
                (data, item.total)
            })
            .unzip();
        let data = BudgetData {
            customer_id,
            title: source.title,
            notes: source.notes,
            valid_until: source.valid_until,
            discount: shown.discount,
            items,
        };
        let totals = Totals {
            lines,
            subtotal: shown.subtotal,
            discount_total: shown.discount_total,
            total: shown.total,
        };
        (data, totals)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use time::{OffsetDateTime, macros::date};
    use uuid::Uuid;

    use super::{BudgetItemData, BudgetRow, Company, StoredDocument, Texts, build, lines};
    use crate::{
        modules::{
            budgets::{
                calc::{Discount, DiscountKind, totals},
                dto::BudgetData,
            },
            customers::CustomerRef,
            tenants::profile::TenantProfile,
        },
        shared::{
            address::Address,
            error::AppError,
            money::{Money, Quantity},
        },
    };

    fn texts() -> Texts<'static> {
        Texts {
            version: 2,
            title: "Reforma 🏠",
            intro: Some("Olá!\nSegue a proposta."),
            terms: None,
            valid_until: Some(date!(2027 - 01 - 31)),
            sent_on: Some(date!(2027 - 01 - 01)),
        }
    }

    fn company() -> Company {
        Company {
            name: "Ateliê Lume".into(),
            profile: TenantProfile {
                document: Some("12345678000195".into()),
                address: Some(Address {
                    street: Some("Rua das Flores".into()),
                    ..Address::default()
                }),
                ..TenantProfile::default()
            },
        }
    }

    /// Orçamento com tantos itens, um deles com o maior valor possível.
    fn budget(count: usize) -> BudgetRow {
        let customer = CustomerRef {
            id: Uuid::now_v7(),
            name: "Ana Lima".into(),
            archived: false,
        };
        let percent = Discount {
            kind: DiscountKind::Percent,
            value: Money::parse("7.5").unwrap(),
        };
        let items = (0..count).map(|n| BudgetItemData {
            // Fixo: um sorteado pode ter, por acaso, os números do CPF que um teste procura.
            catalog_item_id: (n % 2 == 0).then(|| Uuid::from_u128(1)),
            name: format!("Item {n} 👩‍🔧"),
            description: (n % 3 == 0).then(|| "Primeira linha\n\"aspas\" e \\".into()),
            unit: "un".into(),
            quantity: Quantity::parse(if n == 0 { "1" } else { "0.125" }).unwrap(),
            unit_price: Money::parse(if n == 0 { "999999990000.00" } else { "33.33" }).unwrap(),
            discount: (n % 5 == 1).then_some(percent),
        });
        let data = BudgetData {
            customer_id: customer.id,
            title: "Reforma".into(),
            notes: Some("Só para a equipe".into()),
            valid_until: None,
            discount: Some(percent),
            items: items.collect(),
        };
        BudgetRow {
            id: Uuid::now_v7(),
            number: 12,
            customer,
            totals: totals(&data.lines(), data.discount.as_ref()).unwrap(),
            data,
            revision: 7,
            archived: false,
            created_at: OffsetDateTime::UNIX_EPOCH,
            updated_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn documento_congelado_volta_igual() {
        for count in [0, 1, 200] {
            let budget = budget(count);
            let built = || build(&texts(), &budget, None, &company());
            let json = built().to_json().unwrap();
            let read = StoredDocument::parse(&json).unwrap();
            assert_eq!(read, built(), "{count} itens");
            assert_eq!(read.to_json().unwrap(), json);
            let (data, totals) = read.into_content(budget.customer.id);
            assert_eq!(data, budget.data);
            assert_eq!(totals, budget.totals);
        }
    }

    #[test]
    fn cpf_inteiro_nao_entra_no_documento() {
        for (typed, shown) in [
            ("52998224725", "CPF ***.982.247-**"),
            ("12345678000195", "CNPJ 12.345.678/0001-95"),
        ] {
            let built = build(&texts(), &budget(1), Some(typed), &company());
            assert_eq!(built.shown.customer.document.as_deref(), Some(shown));
            let json = built.to_json().unwrap();
            assert!(!json.contains(typed) && !json.contains("529"), "{json}");
        }
    }

    #[test]
    fn formato_desconhecido_e_recusado() {
        let json = build(&texts(), &budget(2), None, &company())
            .to_json()
            .unwrap();
        let newer = json.replacen("\"format\":1", "\"format\":2", 1);
        assert_ne!(newer, json);
        for broken in [&newer, "{}", "", &json.replace("33.33", "abc")] {
            let error = StoredDocument::parse(broken).unwrap_err();
            assert!(matches!(error, AppError::Internal(_)), "{error:?}");
            assert!(!error.to_string().contains("Reforma"), "{error}");
        }
    }

    #[test]
    fn endereco_em_duas_linhas() {
        let text = |value: &str| Some(value.to_owned());
        let full = Address {
            postal_code: text("01310100"),
            street: text("Rua das Flores"),
            number: text("10"),
            complement: text("Sala 2"),
            district: text("Centro"),
            city: text("São Paulo"),
            state: text("SP"),
        };
        assert_eq!(
            lines(&full),
            [
                "Rua das Flores, 10, Sala 2",
                "Centro, São Paulo - SP, 01310-100"
            ]
        );
        let city = Address {
            city: text("Santos"),
            ..Address::default()
        };
        assert_eq!(lines(&city), ["Santos"]);
        assert!(lines(&Address::default()).is_empty());
    }
}
