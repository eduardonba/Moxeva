use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::repo::ListedInvitation;
use crate::{
    modules::{members::authority::Authority, tenants::Role},
    shared::{secret::Secret, validation},
};

/// Convite que ninguém aceitou nem cancelou.
#[derive(Debug, Serialize, ToSchema)]
pub struct Invitation {
    pub id: Uuid,
    pub email: String,
    pub role: Role,
    /// Nome de quem enviou por último.
    pub invited_by: String,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    /// O link não funciona mais, mas o convite continua na lista até ser reenviado ou cancelado.
    pub expired: bool,
    /// Quem fez esta requisição pode reenviar e cancelar.
    pub manageable: bool,
}

impl Invitation {
    pub fn seen_with(authority: &Authority, invitation: ListedInvitation) -> Self {
        Self {
            manageable: authority.covers(invitation.role),
            id: invitation.id,
            email: invitation.email,
            role: invitation.role,
            invited_by: invitation.invited_by,
            expires_at: invitation.expires_at,
            expired: invitation.expired,
        }
    }
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct InviteRequest {
    #[serde(deserialize_with = "validation::normalized_email")]
    #[validate(custom(function = "validation::email"))]
    pub email: String,
    pub role: Role,
}

/// Convite visto por quem tem o link.
#[derive(Debug, Serialize, ToSchema)]
pub struct InvitationLink {
    /// Nome da empresa.
    pub tenant: String,
    /// Nome de quem convidou.
    pub invited_by: String,
    pub role: Role,
    /// Só a conta deste e-mail pode aceitar.
    pub email: String,
    /// O e-mail já tem conta: falta só entrar nela.
    pub has_account: bool,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SignupByInvitationRequest {
    pub token: Secret,
    #[serde(deserialize_with = "validation::trimmed")]
    #[validate(custom(function = "validation::person_name"))]
    pub name: String,
    #[validate(custom(function = "validation::required_password"))]
    pub password: Secret,
}

/// Empresa em que a pessoa acabou de entrar.
#[derive(Debug, Serialize, ToSchema)]
pub struct JoinedTenant {
    pub slug: String,
}
