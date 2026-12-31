//! Criação de empresa e lista das empresas de uma pessoa.

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    context::{TenantContext, TenantTx, UserTx},
    dto::TenantSummary,
    repo,
    role::Role,
    slug,
};
use crate::{
    app::{AppState, Settings},
    modules::auth::{access::CurrentSession, session},
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::AppError,
        request::RequestContext,
        token::Token,
    },
};

/// Empresas de que a mesma pessoa pode ser Dono, para conter abuso. Não depende do plano, que é de
/// cada empresa.
const MAX_OWNED: i64 = 5;

/// Empresas de que a pessoa participa e o endereço da última que ela abriu.
pub async fn of_person(
    db: &PgPool,
    user_id: Uuid,
) -> Result<(Vec<TenantSummary>, Option<String>), AppError> {
    let mut tx = UserTx::begin(db, user_id).await?;
    let tenants = repo::list(&mut tx).await?;
    let last = repo::last_opened(&mut tx).await?;
    tx.commit().await?;
    Ok((tenants, last))
}

/// Cria a empresa com a pessoa como Dono e troca o token da sessão, que ganhou poder. Ou tudo
/// acontece, ou nada.
pub async fn create(
    state: &AppState,
    session: &CurrentSession,
    name: String,
) -> Result<(TenantSummary, Token), AppError> {
    let mut tx = UserTx::begin(&state.db, session.user.id).await?;
    if repo::count_owned(&mut tx).await? >= MAX_OWNED {
        return Err(AppError::TenantLimit);
    }
    let (mut tx, slug) = found(tx, &state.settings, &session.context, &name).await?;
    let token = session::rotate(tx.conn(), session.session_id).await?;
    tx.commit().await?;
    let tenant = TenantSummary {
        slug,
        name,
        role: Role::Owner,
        suspended: false,
    };
    Ok((tenant, token))
}

/// Grava a empresa com a pessoa da transação como Dono. Devolve o endereço dela, e quem chama ainda
/// precisa confirmar a transação.
pub async fn found(
    tx: UserTx,
    settings: &Settings,
    request: &RequestContext,
    name: &str,
) -> Result<(TenantTx, String), AppError> {
    let context = TenantContext::for_new_tenant(tx.user_id());
    let mut tx = tx.enter(&context).await?;
    let slug = insert(&mut tx, name).await?;
    repo::insert_membership(&mut tx, Role::Owner).await?;
    let event = AuditEvent {
        action: TenantAction::TenantCreated.into(),
        actor: Some(tx.user_id()),
        entity: Some(("tenant", tx.tenant_id())),
        changes: None,
    };
    audit::record(tx.conn(), settings, request, event).await?;
    Ok((tx, slug))
}

/// Grava a empresa no primeiro endereço livre e o devolve.
async fn insert(tx: &mut TenantTx, name: &str) -> Result<String, AppError> {
    let base = slug::base(name);
    let mut slug = if slug::is_available(&base) {
        base.clone()
    } else {
        slug::with_suffix(&base)?
    };
    for _ in 0..5 {
        if repo::insert(tx, &slug, name).await? {
            return Ok(slug);
        }
        slug = slug::with_suffix(&base)?;
    }
    Err(AppError::Internal("nenhum endereço livre para a empresa"))
}
