use serde::{Deserialize, Deserializer, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::shared::{
    address::{self, Address},
    audit::changed_fields,
    error::AppError,
    tax_id,
    validation::{
        self, label, long_text, multiline, on_field, optional, optional_email, short_text,
        single_line,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum CustomerKind {
    /// Pessoa física, com CPF.
    Person,
    /// Empresa, com CNPJ.
    Company,
}

impl CustomerKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Company => "company",
        }
    }

    /// Para o que veio do banco, onde só cabem estes dois.
    pub(super) fn from_stored(key: &str) -> Result<Self, AppError> {
        [Self::Person, Self::Company]
            .into_iter()
            .find(|kind| kind.key() == key)
            .ok_or(AppError::Internal("tipo de cliente desconhecido no banco"))
    }
}

/// Dados de um cliente. Só o nome é obrigatório, mas todo campo precisa ser enviado: `null` ou
/// vazio diz que ele não tem valor.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "document_fits_kind", skip_on_field_errors = false))]
pub struct CustomerInput {
    pub kind: CustomerKind,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub name: String,
    /// CPF de uma pessoa ou CNPJ de uma empresa, com ou sem pontuação. Volta só com letras e
    /// números.
    #[serde(deserialize_with = "document")]
    #[schema(required, nullable)]
    pub document: Option<String>,
    #[serde(deserialize_with = "optional_email")]
    #[validate(custom(function = "validation::email"))]
    #[schema(required, nullable, max_length = 254)]
    pub email: Option<String>,
    /// Como a pessoa escreve, até com ramal. Pelo menos 8 números.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "validation::phone"))]
    #[schema(required, nullable, max_length = 30)]
    pub phone: Option<String>,
    #[serde(deserialize_with = "address::optional")]
    #[validate(nested)]
    #[schema(required, nullable)]
    pub address: Option<Address>,
    /// Anotações internas, que o cliente nunca vê.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<2000>"))]
    #[schema(required, nullable, max_length = 2000)]
    pub notes: Option<String>,
}

impl CustomerInput {
    /// Campos em que os dois diferem.
    pub(super) fn changed_from(&self, before: &Self) -> Vec<&'static str> {
        changed_fields([
            ("kind", self.kind != before.kind),
            ("name", self.name != before.name),
            ("document", self.document != before.document),
            ("email", self.email != before.email),
            ("phone", self.phone != before.phone),
            ("address", self.address != before.address),
            ("notes", self.notes != before.notes),
        ])
    }

    /// Campos com valor num cadastro novo.
    pub(super) fn filled(&self) -> Vec<&'static str> {
        self.changed_from(&Self {
            kind: self.kind,
            name: String::new(),
            document: None,
            email: None,
            phone: None,
            address: None,
            notes: None,
        })
    }
}

/// Só espaços é o mesmo que nada. Já `---` é um número errado, e não um campo vazio.
fn document<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let typed = Option::<String>::deserialize(deserializer)?;
    Ok(typed
        .filter(|typed| !typed.trim().is_empty())
        .map(|typed| tax_id::normalize(&typed)))
}

fn document_fits_kind(input: &CustomerInput) -> Result<(), ValidationError> {
    let Some(document) = &input.document else {
        return Ok(());
    };
    let (code, message) = match (tax_id::Kind::of(document), input.kind) {
        (Some(tax_id::Kind::Cpf), CustomerKind::Person)
        | (Some(tax_id::Kind::Cnpj), CustomerKind::Company) => return Ok(()),
        (Some(tax_id::Kind::Cpf), CustomerKind::Company) => {
            ("wrong_kind", "Este é um CPF. Para usá-lo, escolha Pessoa.")
        }
        (Some(tax_id::Kind::Cnpj), CustomerKind::Person) => (
            "wrong_kind",
            "Este é um CNPJ. Para usá-lo, escolha Empresa.",
        ),
        (None, _) => (
            "invalid_document",
            "Confira o número. Ele não é um CPF nem um CNPJ.",
        ),
    };
    Err(on_field("document", code, message))
}

/// Edição: os dados inteiros e a revisão em que se baseiam.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CustomerUpdate {
    /// A `revision` que veio com o cliente. Se ele já mudou, a edição é recusada.
    pub revision: i32,
    #[validate(nested)]
    pub customer: CustomerInput,
}

/// Cliente numa lista.
#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerSummary {
    pub id: Uuid,
    pub kind: CustomerKind,
    pub name: String,
    #[schema(required, nullable)]
    pub document: Option<String>,
    #[schema(required, nullable)]
    pub email: Option<String>,
    #[schema(required, nullable)]
    pub phone: Option<String>,
    pub archived: bool,
}

/// Cliente citado em outro lugar, como num orçamento.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct CustomerRef {
    pub id: Uuid,
    pub name: String,
    pub archived: bool,
}

/// Cliente completo.
#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerDetails {
    pub id: Uuid,
    #[serde(flatten)]
    pub data: CustomerInput,
    /// Sobe a cada edição.
    pub revision: i32,
    pub archived: bool,
    /// Está em algum orçamento, arquivado ou não. Só pode ser arquivado, e não excluído.
    pub in_use: bool,
    /// Na ordem em que foram cadastrados.
    pub contacts: Vec<Contact>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// Pessoa com quem se fala num cliente. Só o nome é obrigatório.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ContactInput {
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub name: String,
    /// Cargo ou papel, como `Compras`.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "short_text::<80>"))]
    #[schema(required, nullable, max_length = 80)]
    pub role: Option<String>,
    #[serde(deserialize_with = "optional_email")]
    #[validate(custom(function = "validation::email"))]
    #[schema(required, nullable, max_length = 254)]
    pub email: Option<String>,
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "validation::phone"))]
    #[schema(required, nullable, max_length = 30)]
    pub phone: Option<String>,
}

impl ContactInput {
    pub(super) fn changed_from(&self, before: &Self) -> Vec<&'static str> {
        changed_fields([
            ("name", self.name != before.name),
            ("role", self.role != before.role),
            ("email", self.email != before.email),
            ("phone", self.phone != before.phone),
        ])
    }

    pub(super) fn filled(&self) -> Vec<&'static str> {
        self.changed_from(&Self {
            name: String::new(),
            role: None,
            email: None,
            phone: None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Contact {
    pub id: Uuid,
    #[serde(flatten)]
    pub data: ContactInput,
}
