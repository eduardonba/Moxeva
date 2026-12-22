//! Valor sensível que nunca aparece em logs.

use std::fmt;

use serde::{Deserialize, Serialize, Serializer};
use utoipa::ToSchema;

/// Senha, chave ou URL com credenciais. O conteúdo só sai por [`Secret::expose`].
#[derive(Clone, Deserialize, ToSchema)]
#[serde(transparent)]
#[schema(value_type = String, format = Password)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([REDACTED])")
    }
}

/// O `validator` serializa cada valor recusado para dentro do erro: a senha não pode ir junto.
impl Serialize for Secret {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str("[REDACTED]")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::Secret;

    #[test]
    fn segredo_nao_aparece_no_debug() {
        let printed = format!(
            "{:?}",
            Secret::new("postgres://app_user:senha@localhost/app")
        );
        assert_eq!(printed, "Secret([REDACTED])");
    }

    #[test]
    fn segredo_nao_aparece_serializado() {
        let json = serde_json::to_string(&Secret::new("uma frase secreta")).unwrap();
        assert_eq!(json, r#""[REDACTED]""#);
    }
}
