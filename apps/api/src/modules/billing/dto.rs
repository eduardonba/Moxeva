use serde::{Deserialize, Serialize};
use time::Date;
use utoipa::ToSchema;
use validator::Validate;

use crate::shared::{date, money::Money};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Plan {
    /// Vai no pedido de troca.
    pub key: String,
    pub name: String,
    /// Em reais, por mês. Provisório: nada é cobrado.
    #[schema(value_type = String, example = "39.00")]
    pub price_monthly: Money,
    /// Quem participa e os convites em aberto.
    pub max_members: i32,
    /// Sem contar os arquivados.
    pub max_customers: i32,
    /// Vazio: sem limite.
    #[schema(required, nullable)]
    pub max_proposals_month: Option<i32>,
}

/// O plano que vale hoje. Pode já ter passado de um limite: nada é apagado nem bloqueado, só não dá
/// para acrescentar.
#[derive(Debug, Serialize, ToSchema)]
pub struct Subscription {
    pub plan: Plan,
    pub usage: Usage,
    /// Troca marcada. Vazio se não há.
    #[schema(required, nullable)]
    pub next: Option<NextPlan>,
    /// O próximo dia 1º em São Paulo: a contagem das propostas recomeça, e uma troca para um plano
    /// menor passaria a valer.
    #[serde(serialize_with = "date::serialize")]
    #[schema(value_type = String, format = Date, example = "2027-02-01")]
    pub next_month: Date,
}

/// Quanto do plano já foi usado, contado como os limites contam.
#[derive(Debug, Serialize, ToSchema)]
pub struct Usage {
    pub members: i64,
    pub customers: i64,
    /// Orçamentos enviados pela primeira vez neste mês, em São Paulo.
    pub proposals: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NextPlan {
    pub plan: String,
    pub name: String,
    #[serde(serialize_with = "date::serialize")]
    #[schema(value_type = String, format = Date, example = "2027-02-01")]
    pub on: Date,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanRequest {
    /// A `key` de um plano. A do atual desiste da troca marcada.
    #[schema(example = "professional")]
    pub plan: String,
}
