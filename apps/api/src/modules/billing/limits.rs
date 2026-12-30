//! A conferência dos limites do plano, num lugar só. Vale para o que acrescenta: ler, editar,
//! arquivar, excluir, cancelar e responder nunca passam por aqui.
//!
//! São três consultas, nunca juntas: prender a assinatura, ler o plano e contar. Numa só, o
//! PostgreSQL contaria com os dados de antes da espera, e uma troca de plano no meio faria a
//! consulta não achar nada.

use super::repo::{self, Limits};
use crate::{
    modules::tenants::TenantTx,
    shared::error::{AppError, PlanLimit, Resource},
};

/// Recusa se não cabe mais um. A assinatura fica presa até o fim da transação: a contagem e o que
/// vier depois dela acontecem um pedido por vez.
pub async fn require_room(tx: &mut TenantTx, resource: Resource) -> Result<(), AppError> {
    let limits = locked(tx).await?;
    let (max, used) = match resource {
        Resource::Members => {
            let people = repo::people(tx).await?;
            (limits.members, people.joined + people.invited)
        }
        Resource::Customers => (limits.customers, repo::customers(tx).await?),
        Resource::Proposals => {
            let Some(max) = limits.proposals else {
                return Ok(());
            };
            (max, repo::proposals(tx).await?)
        }
    };
    if used < i64::from(max) {
        return Ok(());
    }
    Err(AppError::PlanLimit(PlanLimit {
        resource,
        plan: limits.plan,
        max,
        used,
        largest: limits.largest,
    }))
}

/// O mesmo, para quem aceita um convite: conta só quem já entrou, e a recusa não mostra números de
/// uma empresa em que a pessoa ainda não está.
pub async fn require_seat(tx: &mut TenantTx) -> Result<(), AppError> {
    let limits = locked(tx).await?;
    if repo::people(tx).await?.joined < i64::from(limits.members) {
        return Ok(());
    }
    Err(AppError::NoSeat)
}

async fn locked(tx: &mut TenantTx) -> Result<Limits, AppError> {
    repo::lock(tx).await?;
    repo::limits(tx).await
}
