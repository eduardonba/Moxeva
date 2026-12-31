use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use validator::Validate;

use super::{
    context::Membership,
    role::{Permission, Role},
    suspension::Suspension,
};
use crate::shared::validation;

/// Empresa e a função da pessoa nela.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantSummary {
    pub slug: String,
    pub name: String,
    pub role: Role,
    /// Suspensa pela administração do Moxeva.
    pub suspended: bool,
}

/// Empresa aberta, com o que a pessoa pode fazer nela.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantDetails {
    /// Endereço da empresa. Não muda depois de criado.
    pub slug: String,
    pub name: String,
    pub role: Role,
    /// Com a empresa suspensa, só as que servem para ler.
    pub permissions: Vec<Permission>,
    /// Quando a logo foi trocada. `null` se a empresa não tem uma.
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub logo_updated_at: Option<OffsetDateTime>,
    /// Vazio se a empresa não está suspensa. Suspensa, dá para ler e baixar, mas não para mudar.
    #[schema(required, nullable)]
    pub suspension: Option<Suspension>,
}

/// As que abrem páginas: membros, auditoria e configurações.
const READING: [Permission; 3] = [
    Permission::MembersRead,
    Permission::AuditRead,
    Permission::TenantUpdate,
];

impl TenantDetails {
    pub fn new(membership: Membership, logo_updated_at: Option<OffsetDateTime>) -> Self {
        let mut permissions = membership.permissions;
        if membership.suspension.is_some() {
            permissions.retain(|permission| READING.contains(permission));
        }
        Self {
            slug: membership.slug,
            name: membership.name,
            role: membership.role,
            permissions,
            logo_updated_at,
            suspension: membership.suspension,
        }
    }
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TenantNameRequest {
    #[serde(deserialize_with = "validation::trimmed")]
    #[validate(custom(function = "validation::tenant_name"))]
    pub name: String,
}
