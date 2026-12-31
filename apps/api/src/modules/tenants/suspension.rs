//! A suspensão de uma empresa pela administração do Moxeva (ADR-0020).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::error::AppError;

/// A lista é fechada: um texto livre acabaria guardando dados de alguém.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SuspensionReason {
    /// Uso indevido.
    Abuse,
    Security,
    /// Pedido judicial.
    CourtOrder,
    Other,
}

impl SuspensionReason {
    pub const ALL: [Self; 4] = [Self::Abuse, Self::Security, Self::CourtOrder, Self::Other];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Abuse => "abuse",
            Self::Security => "security",
            Self::CourtOrder => "court_order",
            Self::Other => "other",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.key() == key)
    }

    pub(crate) fn from_stored(key: &str) -> Result<Self, AppError> {
        Self::parse(key).ok_or(AppError::Internal("motivo de suspensão desconhecido"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::SuspensionReason;

    #[test]
    fn a_mesma_chave_no_banco_e_na_api() {
        for reason in SuspensionReason::ALL {
            assert_eq!(serde_json::to_value(reason).unwrap(), reason.key());
            assert_eq!(SuspensionReason::parse(reason.key()), Some(reason));
        }
        assert_eq!(SuspensionReason::parse("Abuse"), None);
    }
}
