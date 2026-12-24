//! O que a pessoa da transação pode fazer com os membros e os convites da empresa.
//!
//! É relido do banco a cada mudança, já com a empresa presa: entre a conferência da rota e a trava,
//! essa pessoa pode ter sido rebaixada ou removida.

use crate::{
    modules::tenants::{Permission, Role, TenantTx},
    shared::error::AppError,
};

#[derive(Debug)]
pub struct Authority {
    pub permissions: Vec<Permission>,
    /// Funções que ela pode dar: aquelas cujas permissões ela tem por inteiro. Vazio para quem não
    /// administra membros.
    pub assignable: Vec<Role>,
}

impl Authority {
    /// Pode dar esta função e mexer em quem já a tem.
    pub fn covers(&self, role: Role) -> bool {
        self.assignable.contains(&role)
    }
}

/// `NotFound` se a pessoa não participa mais.
pub async fn of(tx: &mut TenantTx) -> Result<Authority, AppError> {
    let (tenant_id, user_id) = (tx.tenant_id(), tx.user_id());
    let row = sqlx::query!(
        r#"SELECT ARRAY(SELECT permission_key FROM role_permissions
                        WHERE role_key = m.role_key) AS "granted!",
                  ARRAY(SELECT r.key FROM roles r
                        WHERE NOT EXISTS (
                          SELECT permission_key FROM role_permissions WHERE role_key = r.key
                          EXCEPT
                          SELECT permission_key FROM role_permissions WHERE role_key = m.role_key
                        )) AS "within!"
           FROM tenant_memberships m
           WHERE m.tenant_id = $1 AND m.user_id = $2"#,
        tenant_id,
        user_id,
    )
    .fetch_optional(tx.conn())
    .await?
    .ok_or(AppError::NotFound)?;
    let permissions: Vec<Permission> = Permission::ALL
        .into_iter()
        .filter(|permission| row.granted.iter().any(|key| key == permission.key()))
        .collect();
    let assignable = if permissions.contains(&Permission::MembersManage) {
        Role::ALL
            .into_iter()
            .filter(|role| row.within.iter().any(|key| key == role.key()))
            .collect()
    } else {
        Vec::new()
    };
    Ok(Authority {
        permissions,
        assignable,
    })
}

/// Prende a empresa até o fim da transação, para que as mudanças de membros e convites aconteçam
/// uma de cada vez. Com `NO KEY`, quem só está abrindo a empresa não espera.
pub async fn lock_tenant(tx: &mut TenantTx) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "SELECT id FROM tenants WHERE id = $1 FOR NO KEY UPDATE",
        tenant_id,
    )
    .fetch_optional(tx.conn())
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(())
}

/// Prende a empresa e só então lê o que a pessoa pode fazer, em outra consulta: na mesma, o
/// PostgreSQL usaria os dados de antes da espera.
pub async fn lock(tx: &mut TenantTx) -> Result<Authority, AppError> {
    lock_tenant(tx).await?;
    let authority = of(tx).await?;
    if !authority.permissions.contains(&Permission::MembersManage) {
        return Err(AppError::Forbidden);
    }
    Ok(authority)
}
