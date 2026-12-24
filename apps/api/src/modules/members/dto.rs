use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::{authority::Authority, repo::MemberRow};
use crate::{modules::tenants::Role, shared::pagination::Page};

/// Pessoa da empresa.
#[derive(Debug, Serialize, ToSchema)]
pub struct Member {
    /// Identificador do vínculo com a empresa, e não da pessoa.
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: Role,
    /// É quem fez esta requisição.
    pub is_self: bool,
    /// Quem fez esta requisição pode mudar a função desta pessoa ou removê-la.
    pub manageable: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
}

impl Member {
    /// A pessoa como `viewer`, que tem esta autoridade, a vê.
    pub fn seen_by(row: MemberRow, viewer: Uuid, authority: &Authority) -> Self {
        let is_self = row.user_id == viewer;
        Self {
            id: row.id,
            name: row.name,
            email: row.email,
            role: row.role,
            is_self,
            manageable: !is_self && authority.covers(row.role),
            joined_at: row.joined_at,
        }
    }
}

/// Página de membros e o que quem pediu pode fazer com eles.
#[derive(Debug, Serialize, ToSchema)]
pub struct MembersPage {
    #[serde(flatten)]
    pub page: Page<Member>,
    /// Funções que quem fez esta requisição pode dar a alguém.
    pub assignable_roles: Vec<Role>,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RoleRequest {
    pub role: Role,
}
