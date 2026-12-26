use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::shared::{
    audit::changed_fields,
    error::AppError,
    money::Money,
    validation::{label, long_text, multiline, optional, short_text, single_line, trimmed},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum CatalogKind {
    Product,
    Service,
}

impl CatalogKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Service => "service",
        }
    }

    /// Para o que veio do banco, onde só cabem estes dois.
    pub(super) fn from_stored(key: &str) -> Result<Self, AppError> {
        [Self::Product, Self::Service]
            .into_iter()
            .find(|kind| kind.key() == key)
            .ok_or(AppError::Internal("tipo de item desconhecido no banco"))
    }
}

/// Dados de um produto ou serviço. Todo campo precisa ser enviado: `null` ou vazio diz que ele não
/// tem valor.
#[derive(Clone, Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogItemInput {
    pub kind: CatalogKind,
    /// Código interno, sem repetir na empresa. `AB-1` e `ab-1` são o mesmo.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "short_text::<40>"))]
    #[schema(required, nullable, max_length = 40)]
    pub code: Option<String>,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub name: String,
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<500>"))]
    #[schema(required, nullable, max_length = 500)]
    pub description: Option<String>,
    /// Como o item é contado, como `un` ou `hora`.
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<12>"))]
    #[schema(max_length = 12)]
    pub unit: String,
    /// Preço em reais, como texto e com até 2 casas depois do ponto.
    #[serde(deserialize_with = "trimmed")]
    #[validate(custom(function = "valid_price"))]
    #[schema(example = "1234.50")]
    pub unit_price: String,
}

fn valid_price(typed: &str) -> Result<(), ValidationError> {
    Money::parse(typed).map(drop)
}

/// Edição: os dados inteiros e a revisão em que se baseiam.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogItemUpdate {
    /// A `revision` que veio com o item. Se ele já mudou, a edição é recusada.
    pub revision: i32,
    #[validate(nested)]
    pub item: CatalogItemInput,
}

/// O que se edita num item, com o preço já como número exato.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct CatalogItemData {
    pub kind: CatalogKind,
    #[schema(required, nullable)]
    pub code: Option<String>,
    pub name: String,
    #[schema(required, nullable)]
    pub description: Option<String>,
    pub unit: String,
    /// Preço em reais, sempre com 2 casas depois do ponto.
    #[schema(value_type = String, example = "1234.50")]
    pub unit_price: Money,
}

impl TryFrom<CatalogItemInput> for CatalogItemData {
    type Error = AppError;

    fn try_from(input: CatalogItemInput) -> Result<Self, Self::Error> {
        Ok(Self {
            unit_price: Money::parse(&input.unit_price)
                .map_err(|_| AppError::Internal("preço que não foi validado"))?,
            kind: input.kind,
            code: input.code,
            name: input.name,
            description: input.description,
            unit: input.unit,
        })
    }
}

impl CatalogItemData {
    /// Campos em que os dois diferem.
    pub(super) fn changed_from(&self, before: &Self) -> Vec<&'static str> {
        changed_fields([
            ("kind", self.kind != before.kind),
            ("code", self.code != before.code),
            ("name", self.name != before.name),
            ("description", self.description != before.description),
            ("unit", self.unit != before.unit),
            ("unit_price", self.unit_price != before.unit_price),
        ])
    }

    /// Campos com valor num cadastro novo. O preço sempre tem.
    pub(super) fn filled(&self) -> Vec<&'static str> {
        changed_fields([
            ("code", self.code.is_some()),
            ("name", true),
            ("description", self.description.is_some()),
            ("unit", true),
            ("unit_price", true),
        ])
    }
}

/// Produto ou serviço.
#[derive(Debug, Serialize, ToSchema)]
pub struct CatalogItem {
    pub id: Uuid,
    #[serde(flatten)]
    pub data: CatalogItemData,
    /// Sobe a cada edição.
    pub revision: i32,
    pub archived: bool,
    /// Está em algum orçamento, arquivado ou não. Só pode ser arquivado, e não excluído.
    pub in_use: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}
