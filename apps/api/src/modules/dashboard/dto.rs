use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::{date, error::AppError, money::Money};

/// Até hoje: 30 dias, 90 dias, ou o mês atual e os 11 anteriores.
#[derive(Clone, Copy, Debug, Default, Deserialize, ToSchema)]
pub enum Period {
    #[default]
    #[serde(rename = "30d")]
    Days30,
    #[serde(rename = "90d")]
    Days90,
    #[serde(rename = "12m")]
    Months12,
}

impl Period {
    /// De quanto em quanto tempo o gráfico tem um ponto, como o banco escreve.
    pub(super) const fn step(self) -> &'static str {
        match self {
            Self::Days30 => "day",
            Self::Days90 => "week",
            Self::Months12 => "month",
        }
    }
}

#[derive(Deserialize)]
struct PeriodFilter {
    #[serde(default)]
    period: Period,
}

impl<S: Send + Sync> FromRequestParts<S> for Period {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        Query::<PeriodFilter>::from_request_parts(parts, state)
            .await
            .map(|Query(filter)| filter.period)
            .map_err(|_| AppError::Validation(Vec::new()))
    }
}

/// Os números do Início. Cada orçamento conta uma vez, pela última versão enviada.
#[derive(Debug, Serialize, ToSchema)]
pub struct Dashboard {
    /// A empresa já teve algum orçamento, mesmo que o tenha excluído.
    pub started: bool,
    /// Não arquivados, hoje.
    pub customers: i64,
    /// Criados no período. Um que foi aprovado vale o que foi aprovado.
    pub budgets: Amount,
    /// Propostas enviadas e no prazo, hoje.
    pub open: Amount,
    /// Propostas aprovadas no período: a soma dos pontos do gráfico.
    pub approved: Amount,
    /// Orçamentos aprovados, recusados ou vencidos no período.
    pub closed: i64,
    /// Aprovados ÷ encerrados, de 0 a 100. Vazio sem nenhum encerrado.
    #[schema(required, nullable, minimum = 0, maximum = 100)]
    pub conversion: Option<i16>,
    pub points: Vec<Point>,
    /// As 10 mais novas, da mais nova para a mais antiga.
    pub activities: Vec<Activity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Amount {
    pub count: i64,
    #[schema(value_type = String, example = "1234.50")]
    pub total: Money,
}

/// Um dia, uma semana ou um mês do gráfico.
#[derive(Debug, Serialize, ToSchema)]
pub struct Point {
    /// O primeiro dia dele que está no período.
    #[serde(serialize_with = "date::serialize")]
    pub day: Date,
    #[schema(value_type = String, example = "1234.50")]
    pub sent: Money,
    #[schema(value_type = String, example = "1234.50")]
    pub approved: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ActivityKind {
    /// Um orçamento foi criado.
    Created,
    Sent,
    /// O cliente abriu pela primeira vez.
    Viewed,
    Approved,
    Rejected,
}

impl ActivityKind {
    pub(super) fn from_stored(key: &str) -> Result<Self, AppError> {
        Ok(match key {
            "created" => Self::Created,
            "sent" => Self::Sent,
            "viewed" => Self::Viewed,
            "approved" => Self::Approved,
            "rejected" => Self::Rejected,
            _ => return Err(AppError::Internal("atividade desconhecida no banco")),
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Activity {
    pub kind: ActivityKind,
    pub budget_id: Uuid,
    /// Vazio quando o que aconteceu foi com o orçamento.
    #[schema(required, nullable)]
    pub proposal_id: Option<Uuid>,
    /// Número do orçamento.
    pub number: i32,
    pub customer: String,
    /// Numa resposta, quem a registrou foi a empresa, e não o cliente.
    pub by_company: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}
