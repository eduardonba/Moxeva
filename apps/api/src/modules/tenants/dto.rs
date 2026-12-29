use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use validator::Validate;

use super::{
    context::Membership,
    role::{Permission, Role},
};
use crate::shared::validation;

/// Empresa e a função da pessoa nela.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantSummary {
    pub slug: String,
    pub name: String,
    pub role: Role,
}

/// Empresa aberta, com o que a pessoa pode fazer nela.
#[derive(Debug, Serialize, ToSchema)]
pub struct TenantDetails {
    /// Endereço da empresa. Não muda depois de criado.
    pub slug: String,
    pub name: String,
    pub role: Role,
    pub permissions: Vec<Permission>,
    /// Quando a logo foi trocada. `null` se a empresa não tem uma.
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub logo_updated_at: Option<OffsetDateTime>,
}

impl TenantDetails {
    pub fn new(membership: Membership, logo_updated_at: Option<OffsetDateTime>) -> Self {
        Self {
            slug: membership.slug,
            name: membership.name,
            role: membership.role,
            permissions: membership.permissions,
            logo_updated_at,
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
