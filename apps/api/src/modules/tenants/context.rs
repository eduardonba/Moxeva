//! Contextos de RLS (ADR-0018): em nome de quem a transação lê e grava.
//!
//! Só os tipos daqui os abrem, e nunca dois ao mesmo tempo. As regras do banco se somariam, e a
//! lista de membros de uma empresa traria os vínculos da própria pessoa em outras.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    role::{Permission, Role},
    suspension::{Suspension, SuspensionReason},
};
use crate::shared::{error::AppError, token::Token};

/// Empresa e pessoa de um vínculo já conferido. É o que abre um [`TenantTx`].
///
/// Outro módulo não consegue montar um, então esquecer a conferência não compila:
///
/// ```compile_fail,E0451
/// use api::modules::tenants::TenantContext;
/// let forged = TenantContext {
///     tenant_id: uuid::Uuid::nil(),
///     user_id: uuid::Uuid::nil(),
/// };
/// ```
// O exemplo acima precisa listar exatamente estes campos. Se faltar um, ele deixa de compilar por
// outro motivo e não protege mais: o Rust estável não confere o código do erro.
#[derive(Clone, Copy, Debug)]
pub struct TenantContext {
    tenant_id: Uuid,
    user_id: Uuid,
}

impl TenantContext {
    /// Para uma empresa que ainda vai ser gravada. O identificador nasce aqui, então isto não
    /// serve para entrar numa que já existe.
    pub(super) fn for_new_tenant(user_id: Uuid) -> Self {
        Self {
            tenant_id: Uuid::now_v7(),
            user_id,
        }
    }
}

/// O que a pessoa é e pode fazer numa empresa.
#[derive(Clone, Debug)]
pub struct Membership {
    pub slug: String,
    pub name: String,
    pub role: Role,
    pub permissions: Vec<Permission>,
    pub suspension: Option<Suspension>,
    context: TenantContext,
}

impl Membership {
    pub fn context(&self) -> &TenantContext {
        &self.context
    }
}

/// Transação em nome de uma pessoa: só lê os próprios vínculos e as empresas deles.
pub struct UserTx {
    tx: Transaction<'static, Postgres>,
    user_id: Uuid,
}

impl UserTx {
    pub async fn begin(db: &PgPool, user_id: Uuid) -> Result<Self, AppError> {
        let mut tx = db.begin().await?;
        switch(&mut tx, Scope::Person(user_id)).await?;
        Ok(Self { tx, user_id })
    }

    /// Vínculo com a empresa deste endereço. Vazio se ela não existe ou a pessoa não participa.
    pub async fn membership(&mut self, slug: &str) -> Result<Option<Membership>, AppError> {
        let found = sqlx::query!(
            r#"SELECT t.id, t.slug, t.name, m.role_key,
                      ARRAY(SELECT permission_key FROM role_permissions
                            WHERE role_key = m.role_key) AS "granted!",
                      b.since AS "since?", b.reason AS "reason?"
               FROM tenants t JOIN tenant_memberships m ON m.tenant_id = t.id
               LEFT JOIN tenant_blocks b ON b.tenant_id = t.id AND b.kind = 'suspended'
               WHERE t.slug = $1 AND m.user_id = $2"#,
            slug,
            self.user_id,
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        let Some(row) = found else {
            return Ok(None);
        };
        // Percorrer as do código dá uma ordem fixa e ignora uma permissão que ele não conhece.
        let permissions = Permission::ALL
            .into_iter()
            .filter(|permission| row.granted.iter().any(|key| key == permission.key()))
            .collect();
        let suspension = match row.since.zip(row.reason) {
            Some((since, reason)) => Some(Suspension {
                since,
                reason: SuspensionReason::from_stored(&reason)?.shown(),
            }),
            None => None,
        };
        Ok(Some(Membership {
            role: Role::from_catalog(&row.role_key)?,
            slug: row.slug,
            name: row.name,
            permissions,
            suspension,
            context: TenantContext {
                tenant_id: row.id,
                user_id: self.user_id,
            },
        }))
    }

    /// O endereço da empresa, se a pessoa participa dela.
    pub async fn belongs_to(&mut self, tenant_id: Uuid) -> Result<Option<String>, AppError> {
        let slug = sqlx::query_scalar!(
            "SELECT t.slug FROM tenants t JOIN tenant_memberships m ON m.tenant_id = t.id
             WHERE t.id = $1 AND m.user_id = $2",
            tenant_id,
            self.user_id,
        )
        .fetch_optional(&mut *self.tx)
        .await?;
        Ok(slug)
    }

    pub fn user_id(&self) -> Uuid {
        self.user_id
    }

    /// Passa para dentro da empresa, na mesma transação.
    pub async fn enter(mut self, context: &TenantContext) -> Result<TenantTx, AppError> {
        switch(&mut self.tx, Scope::Tenant(context.tenant_id)).await?;
        Ok(TenantTx {
            tx: self.tx,
            context: *context,
        })
    }

    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), AppError> {
        Ok(self.tx.commit().await?)
    }
}

/// Transação dentro de uma empresa: só alcança as linhas dela.
pub struct TenantTx {
    tx: Transaction<'static, Postgres>,
    context: TenantContext,
}

impl TenantTx {
    pub async fn begin(db: &PgPool, context: &TenantContext) -> Result<Self, AppError> {
        Self::inside(db.begin().await?, context).await
    }

    /// Só para ler, e com uma foto única do banco: duas consultas nunca veem versões diferentes.
    pub async fn begin_snapshot(db: &PgPool, context: &TenantContext) -> Result<Self, AppError> {
        let tx = db
            .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
            .await?;
        Self::inside(tx, context).await
    }

    async fn inside(
        mut tx: Transaction<'static, Postgres>,
        context: &TenantContext,
    ) -> Result<Self, AppError> {
        switch(&mut tx, Scope::Tenant(context.tenant_id)).await?;
        Ok(Self {
            tx,
            context: *context,
        })
    }

    pub fn tenant_id(&self) -> Uuid {
        self.context.tenant_id
    }

    pub fn user_id(&self) -> Uuid {
        self.context.user_id
    }

    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), AppError> {
        Ok(self.tx.commit().await?)
    }
}

/// Convite que ninguém aceitou nem cancelou: o que basta para decidir o que fazer com ele.
#[derive(Clone, Debug)]
pub struct OpenInvitation {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
}

/// O que se conta do convite a quem abriu o link.
#[derive(Debug)]
pub struct InvitationDetails {
    pub tenant: String,
    pub invited_by: String,
    pub role: Role,
    pub email: String,
}

/// Transação de quem tem o link de um convite: só lê o próprio convite.
pub struct TokenTx {
    tx: Transaction<'static, Postgres>,
    invitation: OpenInvitation,
    tenant_id: Uuid,
    invited_by: Uuid,
}

impl TokenTx {
    /// Vazio se o convite não existe, foi usado, venceu ou foi cancelado.
    pub async fn begin(db: &PgPool, token: &Token) -> Result<Option<Self>, AppError> {
        let hash = token.hash();
        let mut tx = db.begin().await?;
        switch(&mut tx, Scope::Link(hash)).await?;
        let found = sqlx::query!(
            r#"SELECT id, tenant_id, email::text AS "email!", role_key, invited_by
               FROM tenant_invitations
               WHERE token_hash = $1
                 AND accepted_at IS NULL AND revoked_at IS NULL AND expires_at > now()"#,
            hash.as_slice(),
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = found else {
            return Ok(None);
        };
        Ok(Some(Self {
            tx,
            invitation: OpenInvitation {
                id: row.id,
                email: row.email,
                role: Role::from_catalog(&row.role_key)?,
            },
            tenant_id: row.tenant_id,
            invited_by: row.invited_by,
        }))
    }

    pub fn invitation(&self) -> &OpenInvitation {
        &self.invitation
    }

    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Os nomes ficam na empresa, então passa para dentro dela. Lê só os dois e termina.
    pub async fn describe(mut self) -> Result<InvitationDetails, AppError> {
        switch(&mut self.tx, Scope::Tenant(self.tenant_id)).await?;
        let names = sqlx::query!(
            "SELECT t.name AS tenant, u.name AS invited_by
             FROM tenants t CROSS JOIN users u
             WHERE t.id = $1 AND u.id = $2",
            self.tenant_id,
            self.invited_by,
        )
        .fetch_one(&mut *self.tx)
        .await?;
        self.tx.commit().await?;
        Ok(InvitationDetails {
            tenant: names.tenant,
            invited_by: names.invited_by,
            role: self.invitation.role,
            email: self.invitation.email,
        })
    }

    /// Passa para dentro da empresa do convite em nome de quem o aceita, na mesma transação.
    pub async fn enter(mut self, user_id: Uuid) -> Result<TenantTx, AppError> {
        switch(&mut self.tx, Scope::Tenant(self.tenant_id)).await?;
        Ok(TenantTx {
            tx: self.tx,
            context: TenantContext {
                tenant_id: self.tenant_id,
                user_id,
            },
        })
    }
}

pub(super) enum Scope {
    Person(Uuid),
    Tenant(Uuid),
    Link([u8; 32]),
}

/// As três variáveis mudam juntas: definir uma sempre apaga as outras. Valem só na transação.
pub(super) async fn switch(conn: &mut PgConnection, scope: Scope) -> Result<(), AppError> {
    let (mut tenant, mut person, mut link) = (String::new(), String::new(), Vec::new());
    match scope {
        Scope::Person(id) => person = id.to_string(),
        Scope::Tenant(id) => tenant = id.to_string(),
        Scope::Link(hash) => link = hash.to_vec(),
    }
    sqlx::query!(
        "SELECT set_config('app.tenant_id', $1, true) AS tenant,
                set_config('app.user_id', $2, true) AS person,
                set_config('app.token_hash', encode($3::bytea, 'hex'), true) AS link",
        tenant,
        person,
        link,
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}
