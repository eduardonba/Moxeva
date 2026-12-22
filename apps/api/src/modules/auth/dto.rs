use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::shared::{secret::Secret, validation};

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EmailRequest {
    #[serde(deserialize_with = "validation::normalized_email")]
    #[validate(custom(function = "validation::email"))]
    pub email: String,
}

/// Link recebido por e-mail. Vai no corpo para não aparecer em logs de endereço.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenRequest {
    pub token: Secret,
}

#[derive(Serialize, ToSchema)]
pub struct SignupLink {
    /// E-mail confirmado pelo link.
    pub email: String,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CompleteSignupRequest {
    pub token: Secret,
    #[serde(deserialize_with = "validation::trimmed")]
    #[validate(custom(function = "validation::person_name"))]
    pub name: String,
    #[validate(custom(function = "validation::required_password"))]
    pub password: Secret,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    #[serde(deserialize_with = "validation::normalized_email")]
    #[validate(custom(function = "validation::email"))]
    pub email: String,
    #[validate(custom(function = "validation::required_password"))]
    pub password: Secret,
}

#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CompletePasswordResetRequest {
    pub token: Secret,
    #[validate(custom(function = "validation::required_password"))]
    pub password: Secret,
}
