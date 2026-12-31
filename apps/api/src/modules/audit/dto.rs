use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IntoDeserializer, value},
};
use serde_json::Value;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    modules::{
        proposals::Decision,
        tenants::{Permission, Role, SuspensionReason},
    },
    shared::{
        audit::{Subject, TenantAction},
        date,
        error::{AppError, FieldError},
        money::Money,
    },
};

/// O que mostrar. Os dias são os de São Paulo, os dois incluídos.
#[derive(Clone, Copy, Debug)]
pub struct AuditQuery {
    /// Um registro feito pela pessoa. O identificador dela não aparece em nenhuma resposta, e por
    /// isso também não serve de filtro.
    pub actor: Option<Uuid>,
    pub subject: Option<Subject>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    /// O último registro que já foi visto.
    pub before: Option<Uuid>,
}

#[derive(Deserialize)]
struct Filters {
    actor: Option<String>,
    subject: Option<String>,
    from: Option<String>,
    to: Option<String>,
    before: Option<String>,
}

/// Registro que não existe nesta empresa, seja de outra ou inventado.
pub(super) fn unknown(field: &'static str) -> AppError {
    AppError::Validation(vec![FieldError::new(
        field,
        "unknown",
        "Este registro não existe.",
    )])
}

fn record(field: &'static str, typed: Option<String>) -> Result<Option<Uuid>, AppError> {
    typed
        .map(|typed| typed.parse().map_err(|_| unknown(field)))
        .transpose()
}

fn day(field: &'static str, typed: Option<String>) -> Result<Option<Date>, AppError> {
    let invalid = || {
        AppError::Validation(vec![FieldError::new(
            field,
            "invalid_date",
            "Informe uma data que exista.",
        )])
    };
    typed
        .map(|typed| date::parse(&typed).ok_or_else(invalid))
        .transpose()
}

fn subject(typed: Option<String>) -> Result<Option<Subject>, AppError> {
    let parse = |typed: String| {
        Subject::deserialize(IntoDeserializer::<value::Error>::into_deserializer(typed)).map_err(
            |_| {
                AppError::Validation(vec![FieldError::new(
                    "subject",
                    "invalid",
                    "Escolha um assunto da lista.",
                )])
            },
        )
    };
    typed.map(parse).transpose()
}

impl<S: Send + Sync> FromRequestParts<S> for AuditQuery {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(filters) = Query::<Filters>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Validation(Vec::new()))?;
        let query = Self {
            actor: record("actor", filters.actor)?,
            subject: subject(filters.subject)?,
            from: day("from", filters.from)?,
            to: day("to", filters.to)?,
            before: record("before", filters.before)?,
        };
        if let (Some(from), Some(to)) = (query.from, query.to)
            && to < from
        {
            return Err(AppError::Validation(vec![FieldError::new(
                "to",
                "before_start",
                "O fim precisa ser depois do começo, ou no mesmo dia.",
            )]));
        }
        Ok(query)
    }
}

/// Do mais novo para o mais antigo.
#[derive(Debug, Serialize, ToSchema)]
pub struct AuditPage {
    pub items: Vec<AuditEntry>,
    /// O `before` da página seguinte. Vazio na última.
    #[schema(required, nullable)]
    pub next: Option<Uuid>,
    /// Quem já fez algo na empresa e ainda tem conta.
    pub people: Vec<AuditPerson>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuditPerson {
    /// Um registro feito por ela, para usar em `actor`.
    pub id: Uuid,
    pub name: String,
    /// Não participa mais da empresa.
    pub former: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuditEntry {
    pub id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// Quem fez. Vazio se a conta não existe mais.
    #[schema(required, nullable)]
    pub by: Option<String>,
    /// Vazio se foi gravada por uma versão mais nova da API.
    #[schema(required, nullable)]
    pub action: Option<TenantAction>,
    /// Vazio quando foi com a própria empresa ou com um convite.
    #[schema(required, nullable)]
    pub target: Option<AuditTarget>,
    pub details: AuditDetails,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    Customer,
    CatalogItem,
    Budget,
    Proposal,
    Person,
}

impl TargetKind {
    /// Pelo `entity_type` gravado.
    pub(super) fn from_stored(key: &str) -> Option<Self> {
        Some(match key {
            "customer" => Self::Customer,
            "catalog_item" => Self::CatalogItem,
            "budget" => Self::Budget,
            "proposal" => Self::Proposal,
            "user" => Self::Person,
            _ => return None,
        })
    }
}

/// Com o que foi, como está hoje.
#[derive(Debug, Serialize, ToSchema)]
pub struct AuditTarget {
    pub kind: TargetKind,
    /// Vazio se foi excluído, e sempre vazio numa pessoa.
    #[schema(required, nullable)]
    pub id: Option<Uuid>,
    /// Nome do cliente, do item ou da pessoa.
    #[schema(required, nullable)]
    pub name: Option<String>,
    /// Número do orçamento, também numa proposta. Excluído, é o que a auditoria guardou.
    #[schema(required, nullable)]
    pub number: Option<i32>,
    /// Versão da proposta.
    #[schema(required, nullable)]
    pub version: Option<i16>,
}

/// O que se sabe da mudança. O que foi gravado nunca é repassado inteiro: uma chave que não está
/// aqui fica de fora, e uma com formato estranho vem vazia.
#[derive(Debug, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct AuditDetails {
    pub fields: Vec<AuditField>,
    #[schema(required, nullable)]
    pub number: Option<i32>,
    #[schema(required, nullable)]
    pub version: Option<i16>,
    /// Número do orçamento de que este foi duplicado.
    #[schema(required, nullable)]
    pub copied_from: Option<i32>,
    /// Versão da proposta que esta substituiu.
    #[schema(required, nullable)]
    pub replaced: Option<i16>,
    #[schema(required, nullable)]
    pub role: Option<Role>,
    /// A que faltou, numa recusa.
    #[schema(required, nullable)]
    pub permission: Option<Permission>,
    #[schema(required, nullable)]
    pub decision: Option<Decision>,
    #[schema(value_type = Option<String>, example = "74.03", required, nullable)]
    pub amount: Option<Money>,
    #[schema(required, nullable)]
    pub invitations_revoked: Option<u32>,
    #[schema(required, nullable)]
    pub role_change: Option<RoleChange>,
    #[schema(required, nullable)]
    pub name_change: Option<NameChange>,
    #[schema(required, nullable)]
    pub total_change: Option<AmountChange>,
    #[schema(required, nullable)]
    pub price_change: Option<AmountChange>,
    /// Os nomes dos planos, como são hoje.
    #[schema(required, nullable)]
    pub plan_change: Option<NameChange>,
    /// O dia em que a troca marcada vale.
    #[serde(serialize_with = "date::iso::serialize")]
    #[schema(value_type = Option<String>, format = Date, example = "2027-02-01", required, nullable)]
    pub starts_on: Option<Date>,
    /// Por que a empresa foi suspensa. Vazio também quando a administração não o mostra.
    #[schema(required, nullable)]
    pub suspension_reason: Option<SuspensionReason>,
    /// Já estava suspensa: só o motivo mudou.
    pub reason_changed: bool,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct RoleChange {
    pub from: Role,
    pub to: Role,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct NameChange {
    pub from: String,
    pub to: String,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct AmountChange {
    #[schema(value_type = String, example = "45.00")]
    pub from: Money,
    #[schema(value_type = String, example = "74.03")]
    pub to: Money,
}

fn parsed<T: DeserializeOwned>(value: &Value) -> Option<T> {
    T::deserialize(value).ok()
}

impl AuditDetails {
    /// `total` e `role` são um valor só, ou o de antes e o de depois. Os planos são gravados pela
    /// chave: quem sabe os nomes é o banco.
    pub(super) fn from_stored(changes: &Value) -> Self {
        let fields = changes["fields"].as_array().into_iter().flatten();
        Self {
            fields: fields.filter_map(parsed).collect(),
            number: parsed(&changes["number"]),
            version: parsed(&changes["version"]),
            copied_from: parsed(&changes["copied_from"]),
            replaced: parsed(&changes["replaced"]),
            role: parsed(&changes["role"]),
            permission: changes["permission"].as_str().and_then(Permission::parse),
            decision: parsed(&changes["decision"]),
            amount: parsed(&changes["total"]),
            invitations_revoked: parsed(&changes["invitations_revoked"]),
            role_change: parsed(&changes["role"]),
            name_change: parsed(&changes["name"]),
            total_change: parsed(&changes["total"]),
            price_change: parsed(&changes["unit_price"]),
            plan_change: None,
            starts_on: changes["on"].as_str().and_then(date::parse),
            suspension_reason: parsed(&changes["reason"]),
            reason_changed: changes["changed"] == true,
        }
    }
}

/// Os campos que a auditoria cita.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AuditField {
    Name,
    LegalName,
    Kind,
    Document,
    Email,
    Phone,
    Address,
    Notes,
    /// Cargo de um contato.
    Role,
    Code,
    Description,
    Unit,
    UnitPrice,
    Customer,
    Title,
    ValidUntil,
    Items,
    Discount,
    Intro,
    Terms,
    ProposalTerms,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn formato_estranho_vem_vazio() {
        for changes in [
            json!(null),
            json!([1, "a"]),
            json!("texto"),
            json!({ "senha": "x", "ip_hash": "y", "contact": "z" }),
            json!({
                "fields": "title", "number": "12", "version": 99_999, "copied_from": 1.5,
                "replaced": [], "role": "rei", "permission": "tudo", "decision": "talvez",
                "total": "-1", "invitations_revoked": -1, "name": { "from": "a" },
                "unit_price": { "from": 1, "to": "2.00" }, "on": "amanhã",
            }),
            json!({ "fields": [1, null, "segredo"], "role": { "from": "owner", "to": "rei" } }),
            json!({ "total": { "from": "NaN", "to": "1.00" } }),
        ] {
            assert_eq!(
                AuditDetails::from_stored(&changes),
                AuditDetails::default(),
                "{changes}"
            );
        }
    }
}
