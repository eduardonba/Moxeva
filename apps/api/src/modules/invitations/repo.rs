//! Consultas de convites. Filtram pela empresa além do RLS: são duas barreiras (ADR-0008).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    modules::tenants::{OpenInvitation, Role, TenantTx},
    shared::error::AppError,
};

/// Convites em aberto que uma empresa pode ter ao mesmo tempo.
pub const MAX_OPEN: i64 = 50;

/// Convite como aparece na lista.
pub struct ListedInvitation {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    /// Nome de quem convidou.
    pub invited_by: String,
    pub expires_at: OffsetDateTime,
    pub expired: bool,
}

/// Linha como vem do banco, com a função ainda em texto.
struct Row {
    id: Uuid,
    email: String,
    role_key: String,
    invited_by: String,
    expires_at: OffsetDateTime,
    expired: bool,
}

impl TryFrom<Row> for ListedInvitation {
    type Error = AppError;

    fn try_from(row: Row) -> Result<Self, Self::Error> {
        Ok(Self {
            role: Role::from_catalog(&row.role_key)?,
            id: row.id,
            email: row.email,
            invited_by: row.invited_by,
            expires_at: row.expires_at,
            expired: row.expired,
        })
    }
}

/// Do mais novo para o mais antigo, com os vencidos.
pub async fn list_open(tx: &mut TenantTx) -> Result<Vec<ListedInvitation>, AppError> {
    let tenant_id = tx.tenant_id();
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT i.id, i.email::text AS "email!", i.role_key, u.name AS invited_by,
                  i.expires_at, i.expires_at <= now() AS "expired!"
           FROM tenant_invitations i JOIN users u ON u.id = i.invited_by
           WHERE i.tenant_id = $1 AND i.accepted_at IS NULL AND i.revoked_at IS NULL
           ORDER BY i.created_at DESC, i.id DESC
           LIMIT $2"#,
        tenant_id,
        MAX_OPEN,
    )
    .fetch_all(tx.conn())
    .await?;
    rows.into_iter().map(ListedInvitation::try_from).collect()
}

pub async fn find_open(tx: &mut TenantTx, id: Uuid) -> Result<Option<OpenInvitation>, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query!(
        r#"SELECT id, email::text AS "email!", role_key FROM tenant_invitations
           WHERE tenant_id = $1 AND id = $2 AND accepted_at IS NULL AND revoked_at IS NULL"#,
        tenant_id,
        id,
    )
    .fetch_optional(tx.conn())
    .await?;
    let Some(row) = found else {
        return Ok(None);
    };
    Ok(Some(OpenInvitation {
        role: Role::from_catalog(&row.role_key)?,
        id: row.id,
        email: row.email,
    }))
}

/// Convite em aberto para este e-mail, sem diferenciar maiúsculas.
pub async fn find_open_for(
    tx: &mut TenantTx,
    email: &str,
) -> Result<Option<OpenInvitation>, AppError> {
    let tenant_id = tx.tenant_id();
    let id = sqlx::query_scalar!(
        "SELECT id FROM tenant_invitations
         WHERE tenant_id = $1 AND email = $2::text::citext
           AND accepted_at IS NULL AND revoked_at IS NULL",
        tenant_id,
        email,
    )
    .fetch_optional(tx.conn())
    .await?;
    match id {
        Some(id) => find_open(tx, id).await,
        None => Ok(None),
    }
}

pub async fn is_member(tx: &mut TenantTx, email: &str) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let found = sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT 1 FROM tenant_memberships m JOIN users u ON u.id = m.user_id
             WHERE m.tenant_id = $1 AND u.email = $2::text::citext) AS "found!""#,
        tenant_id,
        email,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(found)
}

pub async fn count_open(tx: &mut TenantTx) -> Result<i64, AppError> {
    let tenant_id = tx.tenant_id();
    let open = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM tenant_invitations
           WHERE tenant_id = $1 AND accepted_at IS NULL AND revoked_at IS NULL"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok(open)
}

/// Convite novo em nome de quem está na transação. Vale 7 dias.
pub async fn insert(
    tx: &mut TenantTx,
    email: &str,
    role: Role,
    token_hash: &[u8; 32],
) -> Result<(Uuid, OffsetDateTime), AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    let row = sqlx::query!(
        "INSERT INTO tenant_invitations
           (id, tenant_id, email, role_key, token_hash, invited_by, expires_at)
         VALUES ($1, $2, $3::text::citext, $4, $5, $6, now() + interval '7 days')
         RETURNING id, expires_at",
        Uuid::now_v7(),
        tenant_id,
        email,
        role.key(),
        token_hash.as_slice(),
        user_id,
    )
    .fetch_one(tx.conn())
    .await?;
    Ok((row.id, row.expires_at))
}

pub async fn revoke(tx: &mut TenantTx, id: Uuid) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "UPDATE tenant_invitations SET revoked_at = now()
         WHERE tenant_id = $1 AND id = $2 AND accepted_at IS NULL AND revoked_at IS NULL",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Gasta o convite. `false` se outro pedido chegou antes, ou se ele venceu ou foi cancelado
/// enquanto este esperava.
pub async fn accept(tx: &mut TenantTx, id: Uuid) -> Result<bool, AppError> {
    let tenant_id = tx.tenant_id();
    let accepted = sqlx::query!(
        "UPDATE tenant_invitations SET accepted_at = now()
         WHERE tenant_id = $1 AND id = $2
           AND accepted_at IS NULL AND revoked_at IS NULL AND expires_at > now()",
        tenant_id,
        id,
    )
    .execute(tx.conn())
    .await?;
    Ok(accepted.rows_affected() == 1)
}

/// Endereço da empresa da transação.
pub async fn slug(tx: &mut TenantTx) -> Result<String, AppError> {
    let tenant_id = tx.tenant_id();
    let slug = sqlx::query_scalar!("SELECT slug FROM tenants WHERE id = $1", tenant_id)
        .fetch_one(tx.conn())
        .await?;
    Ok(slug)
}

/// O e-mail é o da conta. Quem compara é o banco, com a mesma regra que impede duas contas iguais.
pub async fn is_email_of(
    conn: &mut PgConnection,
    email: &str,
    user_id: Uuid,
) -> Result<bool, AppError> {
    let same = sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT 1 FROM users WHERE id = $1 AND email = $2::text::citext) AS "same!""#,
        user_id,
        email,
    )
    .fetch_one(conn)
    .await?;
    Ok(same)
}
