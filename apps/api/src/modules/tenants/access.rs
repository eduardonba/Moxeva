//! Quem pode chamar cada rota de empresa. O handler que recebe um [`Authorized`] só roda depois
//! de conferidos o vínculo e a permissão.

use std::marker::PhantomData;

use axum::{
    extract::{FromRequestParts, RawPathParams},
    http::request::Parts,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    context::{Membership, TenantTx, UserTx},
    role::Permission,
    slug,
};
use crate::{
    app::AppState,
    modules::auth::access::CurrentSession,
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::AppError,
        rate_limit::ACCESS_DENIED,
    },
};

/// O que uma rota exige além de participar da empresa.
pub trait Access {
    const PERMISSION: Option<Permission>;
    /// Se vale mesmo com a empresa suspensa. Ler sempre vale; mudar, só se disser aqui.
    const WHEN_SUSPENDED: bool = false;
}

/// Só participar, com qualquer função.
pub struct Member;

impl Access for Member {
    const PERMISSION: Option<Permission> = None;
}

/// Sair da empresa. Ninguém fica preso a uma suspensa.
pub struct Leave;

impl Access for Leave {
    const PERMISSION: Option<Permission> = None;
    const WHEN_SUSPENDED: bool = true;
}

pub struct TenantUpdate;

impl Access for TenantUpdate {
    const PERMISSION: Option<Permission> = Some(Permission::TenantUpdate);
}

pub struct MembersRead;

impl Access for MembersRead {
    const PERMISSION: Option<Permission> = Some(Permission::MembersRead);
}

pub struct MembersManage;

impl Access for MembersManage {
    const PERMISSION: Option<Permission> = Some(Permission::MembersManage);
}

/// Cadastrar e mudar clientes. Ver, qualquer função pode.
pub struct CustomersWrite;

impl Access for CustomersWrite {
    const PERMISSION: Option<Permission> = Some(Permission::CustomersWrite);
}

/// Cadastrar e mudar produtos e serviços. Ver, qualquer função pode.
pub struct CatalogWrite;

impl Access for CatalogWrite {
    const PERMISSION: Option<Permission> = Some(Permission::CatalogWrite);
}

/// Criar e mudar orçamentos. Ver, qualquer função pode.
pub struct BudgetsWrite;

impl Access for BudgetsWrite {
    const PERMISSION: Option<Permission> = Some(Permission::BudgetsWrite);
}

/// Criar, enviar e encerrar propostas, e ver o link delas. Ver as propostas, qualquer função pode.
pub struct ProposalsWrite;

impl Access for ProposalsWrite {
    const PERMISSION: Option<Permission> = Some(Permission::ProposalsWrite);
}

/// Ver o que foi feito na empresa.
pub struct AuditRead;

impl Access for AuditRead {
    const PERMISSION: Option<Permission> = Some(Permission::AuditRead);
}

/// Trocar o plano da empresa. Ver o plano e o uso, qualquer função pode.
pub struct BillingManage;

impl Access for BillingManage {
    const PERMISSION: Option<Permission> = Some(Permission::BillingManage);
}

/// Pessoa que participa da empresa do endereço (`{slug}`) e tem o acesso `A`.
pub struct Authorized<A> {
    pub session: CurrentSession,
    pub membership: Membership,
    access: PhantomData<A>,
}

impl<A> Authorized<A> {
    pub async fn begin(&self, db: &PgPool) -> Result<TenantTx, AppError> {
        TenantTx::begin(db, self.membership.context()).await
    }

    /// Para ler em mais de uma consulta, sem misturar versões.
    pub async fn snapshot(&self, db: &PgPool) -> Result<TenantTx, AppError> {
        TenantTx::begin_snapshot(db, self.membership.context()).await
    }

    /// Recusa o que só dá para saber depois de ler os dados. Registra como as da rota.
    pub async fn refuse(&self, state: &AppState, permission: Permission) -> AppError {
        record_denial(state, &self.session, &self.membership, permission).await;
        AppError::Forbidden
    }
}

impl<A: Access> FromRequestParts<AppState> for Authorized<A> {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let session = CurrentSession::from_request_parts(parts, state).await?;
        let Some(membership) = membership(parts, state, session.user.id).await? else {
            // Sem o endereço, que pode ser o de uma empresa alheia. E fora da auditoria dela:
            // quem não participa não escreve no histórico da empresa.
            tracing::warn!(user_id = %session.user.id, "empresa inexistente ou sem vínculo");
            return Err(AppError::NotFound);
        };
        if let Some(permission) = A::PERMISSION
            && !membership.permissions.contains(&permission)
        {
            record_denial(state, &session, &membership, permission).await;
            return Err(AppError::Forbidden);
        }
        // Pelo método, para uma rota nova não depender de alguém lembrar.
        if membership.suspension.is_some() && !A::WHEN_SUSPENDED && !parts.method.is_safe() {
            return Err(AppError::TenantSuspended);
        }
        Ok(Self {
            session,
            membership,
            access: PhantomData,
        })
    }
}

/// Vazio também para um endereço malformado: para quem chama, é uma empresa que não existe.
async fn membership(
    parts: &mut Parts,
    state: &AppState,
    user_id: Uuid,
) -> Result<Option<Membership>, AppError> {
    let Ok(params) = RawPathParams::from_request_parts(parts, state).await else {
        return Ok(None);
    };
    let found = params.iter().find(|(name, _)| *name == "slug");
    let Some((_, slug)) = found.filter(|(_, slug)| slug::is_valid(slug)) else {
        return Ok(None);
    };
    let mut tx = UserTx::begin(&state.db, user_id).await?;
    let membership = tx.membership(slug).await?;
    tx.commit().await?;
    Ok(membership)
}

/// Registra a recusa na trilha da empresa. Insistir não a enche, e uma falha aqui não muda a
/// resposta.
async fn record_denial(
    state: &AppState,
    session: &CurrentSession,
    membership: &Membership,
    permission: Permission,
) {
    let subject = format!("{}:{}", session.user.id, membership.slug);
    if state
        .limiter
        .hit(&ACCESS_DENIED, &subject, permission.key())
        .is_err()
    {
        return;
    }
    let event = AuditEvent {
        action: TenantAction::AccessDenied.into(),
        actor: Some(session.user.id),
        entity: None,
        changes: Some(json!({ "permission": permission.key() })),
    };
    let recorded = async {
        let mut tx = TenantTx::begin(&state.db, membership.context()).await?;
        audit::record(tx.conn(), &state.settings, &session.context, event).await?;
        tx.commit().await
    };
    if let Err(error) = recorded.await {
        tracing::error!(%error, "a recusa de acesso não foi auditada");
    }
}
