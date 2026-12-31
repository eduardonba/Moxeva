//! Convidar, reenviar e cancelar. Como nas mudanças de membros, tudo acontece com a empresa presa e
//! a autoridade de quem pede relida depois da trava.

use serde_json::json;
use uuid::Uuid;

use super::{
    dto::{Invitation, InviteRequest},
    repo::{self, ListedInvitation, MAX_OPEN},
};
use crate::{
    app::AppState,
    modules::{
        billing,
        members::authority::{self, Authority},
        tenants::{
            OpenInvitation, Permission, Role, TenantTx,
            access::{Authorized, MembersManage, MembersRead},
        },
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        background::deliver,
        error::{AppError, FieldError, Resource},
        mail::templates,
        rate_limit::{
            INVITATION_EMAIL, INVITATION_RECIPIENT, INVITATION_SENDER, INVITATION_TENANT,
        },
        request::RequestContext,
        token::Token,
    },
};

pub async fn list(
    state: &AppState,
    access: &Authorized<MembersRead>,
) -> Result<Vec<Invitation>, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::of(&mut tx).await?;
    let open = repo::list_open(&mut tx).await?;
    tx.commit().await?;
    Ok(open
        .into_iter()
        .map(|invitation| Invitation::seen_with(&authority, invitation))
        .collect())
}

/// Convida. Se o e-mail já tem um convite em aberto, este o substitui.
pub async fn invite(
    state: &AppState,
    access: &Authorized<MembersManage>,
    input: InviteRequest,
) -> Result<Invitation, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::lock(&mut tx).await?;
    let current = repo::find_open_for(&mut tx, &input.email).await?;
    send(
        state,
        access,
        tx,
        &authority,
        current,
        input.email,
        input.role,
    )
    .await
}

/// Manda um link novo, e o anterior para de funcionar: o banco só guarda o hash dele, então não há
/// como mandar o mesmo de novo.
pub async fn resend(
    state: &AppState,
    access: &Authorized<MembersManage>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::lock(&mut tx).await?;
    let current = repo::find_open(&mut tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let (email, role) = (current.email.clone(), current.role);
    send(state, access, tx, &authority, Some(current), email, role)
        .await
        .map(drop)
}

/// Grava o convite no lugar do atual, se houver um, e só depois manda o e-mail.
async fn send(
    state: &AppState,
    access: &Authorized<MembersManage>,
    mut tx: TenantTx,
    authority: &Authority,
    current: Option<OpenInvitation>,
    email: String,
    role: Role,
) -> Result<Invitation, AppError> {
    // Substituir o convite de um Dono é o mesmo que cancelá-lo.
    let allowed = authority.covers(role)
        && current
            .as_ref()
            .is_none_or(|current| authority.covers(current.role));
    if !allowed {
        drop(tx);
        return Err(access.refuse(state, Permission::OwnersManage).await);
    }
    if repo::is_member(&mut tx, &email).await? {
        return Err(AppError::Validation(vec![FieldError::new(
            "email",
            "already_member",
            "Esta pessoa já participa da empresa.",
        )]));
    }
    let action = match current {
        Some(current) => {
            repo::revoke(&mut tx, current.id).await?;
            TenantAction::InvitationResent
        }
        None if repo::count_open(&mut tx).await? >= MAX_OPEN => {
            return Err(AppError::InvitationLimit);
        }
        None => TenantAction::InvitationCreated,
    };
    // O convite substituído já não conta. Se não couber, ele volta a valer.
    billing::require_room(&mut tx, Resource::Members).await?;
    let tenant = tx.tenant_id().to_string();
    let sender = access.session.user.id.to_string();
    state.limiter.hit_all(&[
        (&INVITATION_TENANT, &tenant, ""),
        (&INVITATION_EMAIL, &tenant, &email),
        (&INVITATION_SENDER, &sender, ""),
        (&INVITATION_RECIPIENT, &email, ""),
    ])?;

    let token = Token::generate()?;
    let (id, expires_at) = repo::insert(&mut tx, &email, role, &token.hash()).await?;
    record(&mut tx, state, &access.session.context, action, id, role).await?;
    tx.commit().await?;

    let inviter = &access.session.user.name;
    let mail = templates::invitation(
        &state.settings.app_origin,
        &token,
        &access.membership.name,
        inviter,
        role,
    )
    .to(email.clone());
    let mailer = state.mailer.clone();
    state
        .background
        .spawn(async move { deliver(&mailer, &mail).await });

    let sent = ListedInvitation {
        id,
        email,
        role,
        invited_by: inviter.clone(),
        expires_at,
        expired: false,
    };
    Ok(Invitation::seen_with(authority, sent))
}

pub async fn cancel(
    state: &AppState,
    access: &Authorized<MembersManage>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::lock(&mut tx).await?;
    let current = repo::find_open(&mut tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if !authority.covers(current.role) {
        drop(tx);
        return Err(access.refuse(state, Permission::OwnersManage).await);
    }
    repo::revoke(&mut tx, id).await?;
    let action = TenantAction::InvitationRevoked;
    record(
        &mut tx,
        state,
        &access.session.context,
        action,
        id,
        current.role,
    )
    .await?;
    tx.commit().await
}

/// Sem o e-mail convidado: a auditoria não se apaga, e ele é de quem ainda nem aceitou.
async fn record(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    id: Uuid,
    role: Role,
) -> Result<(), AppError> {
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some(("invitation", id)),
        changes: Some(json!({ "role": role })),
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
