use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::error::AppError;

/// Situação mostrada. Quem a calcula é o banco (`proposal_state`), para lista, filtro e página
/// concordarem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProposalState {
    Draft,
    /// Enviada, e o cliente ainda não abriu.
    Sent,
    /// Enviada, e o cliente já abriu.
    Viewed,
    Approved,
    Rejected,
    /// A validade passou sem resposta.
    Expired,
    Canceled,
}

impl ProposalState {
    const ALL: [Self; 7] = [
        Self::Draft,
        Self::Sent,
        Self::Viewed,
        Self::Approved,
        Self::Rejected,
        Self::Expired,
        Self::Canceled,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Sent => "sent",
            Self::Viewed => "viewed",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
            Self::Canceled => "canceled",
        }
    }

    /// Para o que veio do banco, onde só cabem estas.
    pub(crate) fn from_stored(key: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|state| state.key() == key)
            .ok_or(AppError::Internal(
                "situação de proposta desconhecida no banco",
            ))
    }

    /// Esperando a resposta do cliente, no prazo.
    pub const fn is_open(self) -> bool {
        matches!(self, Self::Sent | Self::Viewed)
    }
}

impl From<Decision> for ProposalState {
    fn from(decision: Decision) -> Self {
        match decision {
            Decision::Approved => Self::Approved,
            Decision::Rejected => Self::Rejected,
        }
    }
}

/// Resposta a uma proposta.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Approved,
    Rejected,
}

impl Decision {
    /// Situação em que a proposta fica. É também o tipo do evento.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}
