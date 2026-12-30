//! Mudanças de membros. Todas seguem a mesma ordem: prender a empresa, reler o que quem pede pode
//! fazer, conferir, mudar e auditar. Ou tudo acontece, ou nada.

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    authority::{self, Authority},
    dto::Member,
    repo::{self, MemberRow},
};
use crate::{
    app::AppState,
    modules::tenants::{
        Permission, Role, TenantTx,
        access::{self, Authorized, MembersManage},
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::AppError,
        request::RequestContext,
    },
};

/// Muda a função. Pedir a que a pessoa já tem não muda nem registra nada.
pub async fn change_role(
    state: &AppState,
    access: &Authorized<MembersManage>,
    id: Uuid,
    role: Role,
) -> Result<Member, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::lock(&mut tx).await?;
    let mut target = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    let viewer = tx.user_id();
    if let Some(missing) = missing(&authority, viewer, &target, Some(role)) {
        drop(tx);
        return Err(access.refuse(state, missing).await);
    }
    let previous = target.role;
    if previous != role {
        if repo::is_last_owner(&mut tx, &target).await? {
            return Err(AppError::LastOwner);
        }
        repo::set_role(&mut tx, id, role).await?;
        let revoked = if repo::narrows(&mut tx, previous, role).await? {
            repo::revoke_invitations_of(&mut tx, target.user_id).await?
        } else {
            0
        };
        let changes = json!({
            "role": { "from": previous, "to": role },
            "invitations_revoked": revoked,
        });
        let action = TenantAction::MemberRoleChanged;
        record(
            &mut tx,
            state,
            &access.session.context,
            action,
            &target,
            changes,
        )
        .await?;
        tx.commit().await?;
        target.role = role;
    }
    Ok(Member::seen_by(target, viewer, &authority))
}

/// Remove a pessoa da empresa.
pub async fn remove(
    state: &AppState,
    access: &Authorized<MembersManage>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::lock(&mut tx).await?;
    let target = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if let Some(missing) = missing(&authority, tx.user_id(), &target, None) {
        drop(tx);
        return Err(access.refuse(state, missing).await);
    }
    take_out(
        tx,
        state,
        &access.session.context,
        TenantAction::MemberRemoved,
        &target,
    )
    .await
}

/// A própria pessoa sai da empresa.
pub async fn leave(state: &AppState, access: &Authorized<access::Member>) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    authority::lock_tenant(&mut tx).await?;
    let own = repo::find_own(&mut tx).await?.ok_or(AppError::NotFound)?;
    take_out(
        tx,
        state,
        &access.session.context,
        TenantAction::MemberLeft,
        &own,
    )
    .await
}

/// A permissão que falta para mexer nesta pessoa e, se for o caso, dar a ela a função nova.
fn missing(
    authority: &Authority,
    viewer: Uuid,
    target: &MemberRow,
    role: Option<Role>,
) -> Option<Permission> {
    if target.user_id == viewer {
        // Ninguém muda a própria função, nem a pessoa que pode tudo.
        return Some(Permission::MembersManage);
    }
    let allowed = authority.covers(target.role) && role.is_none_or(|role| authority.covers(role));
    (!allowed).then_some(Permission::OwnersManage)
}

async fn take_out(
    mut tx: TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    member: &MemberRow,
) -> Result<(), AppError> {
    if repo::is_last_owner(&mut tx, member).await? {
        return Err(AppError::LastOwner);
    }
    repo::delete(&mut tx, member.id).await?;
    let revoked = repo::revoke_invitations_of(&mut tx, member.user_id).await?;
    let changes = json!({ "role": member.role, "invitations_revoked": revoked });
    record(&mut tx, state, context, action, member, changes).await?;
    tx.commit().await
}

async fn record(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    member: &MemberRow,
    changes: Value,
) -> Result<(), AppError> {
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some(("user", member.user_id)),
        changes: Some(changes),
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
