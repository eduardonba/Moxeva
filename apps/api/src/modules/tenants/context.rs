//! Contextos de RLS (ADR-0018): em nome de quem a transação lê e grava.
//!
//! Só os tipos daqui os abrem, e nunca dois ao mesmo tempo. As regras do banco se somariam, e a
//! lista de membros de uma empresa traria os vínculos da própria pessoa em outras.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::role::{Permission, Role};
use crate::shared::error::AppError;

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
                            WHERE role_key = m.role_key) AS "granted!"
               FROM tenants t JOIN tenant_memberships m ON m.tenant_id = t.id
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
        Ok(Some(Membership {
            role: Role::from_catalog(&row.role_key)?,
            slug: row.slug,
            name: row.name,
            permissions,
            context: TenantContext {
                tenant_id: row.id,
                user_id: self.user_id,
            },
        }))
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
        let mut tx = db.begin().await?;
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

enum Scope {
    Person(Uuid),
    Tenant(Uuid),
}

/// As duas variáveis mudam juntas: definir uma sempre apaga a outra. Valem só na transação.
async fn switch(conn: &mut PgConnection, scope: Scope) -> Result<(), AppError> {
    let (tenant, person) = match scope {
        Scope::Person(id) => (String::new(), id.to_string()),
        Scope::Tenant(id) => (id.to_string(), String::new()),
    };
    sqlx::query!(
        "SELECT set_config('app.tenant_id', $1, true) AS tenant,
                set_config('app.user_id', $2, true) AS person",
        tenant,
        person,
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}
