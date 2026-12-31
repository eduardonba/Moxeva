//! O lado de quem recebe o convite. O link prova que a pessoa lê aquele e-mail, então a empresa, a
//! função e o endereço vêm sempre dele, nunca do corpo do pedido.

use serde_json::json;

use super::{
    dto::{InvitationLink, SignupByInvitationRequest},
    repo,
};
use crate::{
    app::AppState,
    modules::{
        auth::{self, access::CurrentSession, session},
        billing,
        members::authority,
        tenants::{self, OpenInvitation, TenantTx, TokenTx},
    },
    shared::{
        audit::{self, AccountAction, AuditEvent, TenantAction},
        error::AppError,
        request::RequestContext,
        secret::Secret,
        token::Token,
    },
};

/// Mostra o convite, sem gastá-lo.
pub async fn inspect(
    state: &AppState,
    context: &RequestContext,
    token: &Secret,
) -> Result<InvitationLink, AppError> {
    let token = auth::service::link_token(state, context, token)?;
    let details = open(state, &token).await?.describe().await?;
    let account = auth::find_account(&state.db, &details.email).await?;
    Ok(InvitationLink {
        tenant: details.tenant,
        invited_by: details.invited_by,
        role: details.role,
        email: details.email,
        has_account: account.is_some(),
    })
}

/// Aceita com a conta que está aberta. Troca o token da sessão, que ganhou poder. Devolve o endereço
/// da empresa.
pub async fn accept(
    state: &AppState,
    session: &CurrentSession,
    token: &Secret,
) -> Result<(String, Token), AppError> {
    let token = auth::service::link_token(state, &session.context, token)?;
    let mut tx = open(state, &token).await?;
    let invitation = tx.invitation().clone();
    if !repo::is_email_of(tx.conn(), &invitation.email, session.user.id).await? {
        return Err(AppError::InvitationOtherEmail);
    }
    let mut tx = tx.enter(session.user.id).await?;
    let slug = join(&mut tx, state, &session.context, &invitation).await?;
    let token = session::rotate(tx.conn(), session.session_id).await?;
    tx.commit().await?;
    Ok((slug, token))
}

/// Cria a conta do e-mail convidado, já dentro da empresa e com uma sessão aberta. Ou tudo
/// acontece, ou nada.
pub async fn signup(
    state: &AppState,
    context: &RequestContext,
    input: SignupByInvitationRequest,
) -> Result<(String, Token), AppError> {
    let token = auth::service::link_token(state, context, &input.token)?;
    // Confere tudo o que a pessoa pode corrigir antes de calcular o hash, que é caro. A transação
    // termina aqui, para não segurar uma conexão enquanto isso.
    let email = open(state, &token).await?.invitation().email.clone();
    if auth::find_account(&state.db, &email).await?.is_some() {
        return Err(AppError::AccountExists);
    }
    auth::service::require_policy("password", &input.password, &email)?;
    let password_hash = state.passwords.hash(input.password).await?;

    let mut tx = open(state, &token).await?;
    let invitation = tx.invitation().clone();
    let user_id = auth::insert_account(tx.conn(), &input.name, &email, &password_hash)
        .await?
        .ok_or(AppError::AccountExists)?;
    let session = session::create(tx.conn(), user_id, context).await?;
    // O cadastro é da pessoa: fica fora da trilha da empresa.
    let event = AuditEvent {
        action: AccountAction::Signup.into(),
        actor: Some(user_id),
        entity: Some(("user", user_id)),
        changes: None,
    };
    audit::record(tx.conn(), &state.settings, context, event).await?;
    let mut tx = tx.enter(user_id).await?;
    let slug = join(&mut tx, state, context, &invitation).await?;
    tx.commit().await?;
    Ok((slug, session))
}

async fn open(state: &AppState, token: &Token) -> Result<TokenTx, AppError> {
    TokenTx::begin(&state.db, token)
        .await?
        .ok_or(AppError::InvalidLink)
}

/// Gasta o convite e cria o vínculo de quem está na transação. Tudo o que foi lido antes da trava
/// pode ter mudado durante a espera, então a validade é conferida de novo.
async fn join(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    invitation: &OpenInvitation,
) -> Result<String, AppError> {
    // O banco recusa se a empresa está suspensa. O convite continua valendo.
    match take_part(tx, state, context, invitation).await {
        Err(AppError::TenantSuspended) => Err(AppError::TenantUnavailable),
        joined => joined,
    }
}

async fn take_part(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    invitation: &OpenInvitation,
) -> Result<String, AppError> {
    authority::lock_tenant(tx).await?;
    if !repo::accept(tx, invitation.id).await? || repo::is_member(tx, &invitation.email).await? {
        return Err(AppError::InvalidLink);
    }
    billing::require_seat(tx).await?;
    tenants::insert_membership(tx, invitation.role).await?;
    let event = AuditEvent {
        action: TenantAction::InvitationAccepted.into(),
        actor: Some(tx.user_id()),
        entity: Some(("invitation", invitation.id)),
        changes: Some(json!({ "role": invitation.role })),
    };
    audit::record(tx.conn(), &state.settings, context, event).await?;
    repo::slug(tx).await
}
