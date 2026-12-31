use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::shared::{secret::Secret, validation};

/// Quem administra e se a senha já foi conferida.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminSession {
    pub name: String,
    pub email: String,
    /// Falso: falta digitar a senha.
    pub open: bool,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminPasswordRequest {
    #[validate(custom(function = "validation::required_password"))]
    pub password: Secret,
}
