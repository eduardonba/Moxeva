//! Leitura e validação do corpo das requisições.

use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
    http::StatusCode,
};
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use validator::{Validate, ValidationError, ValidationErrors};

use super::error::{AppError, FieldError};

/// Corpo JSON que já passou pelas regras de `T`.
#[derive(Debug)]
pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate,
{
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(request, state)
            .await
            .map_err(from_rejection)?;
        value
            .validate()
            .map_err(|errors| from_validation(&errors))?;
        Ok(Self(value))
    }
}

/// A mensagem do serde não vai para o cliente nem para o log: ela pode citar o valor recebido.
fn from_rejection(rejection: JsonRejection) -> AppError {
    match rejection {
        JsonRejection::JsonDataError(_) => AppError::Validation(Vec::new()),
        JsonRejection::MissingJsonContentType(_) => AppError::UnsupportedMediaType,
        other if other.status() == StatusCode::PAYLOAD_TOO_LARGE => AppError::PayloadTooLarge,
        _ => AppError::InvalidBody,
    }
}

fn from_validation(errors: &ValidationErrors) -> AppError {
    let mut fields: Vec<FieldError> = errors
        .field_errors()
        .into_iter()
        .filter_map(|(field, errors)| {
            let error = errors.first()?;
            Some(FieldError {
                field: field.to_string().into(),
                code: error.code.clone(),
                message: error
                    .message
                    .clone()
                    .unwrap_or_else(|| "Valor inválido.".into()),
            })
        })
        .collect();
    fields.sort_by(|a, b| a.field.cmp(&b.field));
    AppError::Validation(fields)
}

/// Para `#[serde(deserialize_with)]`: a mesma conta com ou sem espaços e maiúsculas.
pub fn normalized_email<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    String::deserialize(deserializer).map(|raw| raw.trim().to_lowercase())
}

/// Para `#[serde(deserialize_with)]`: remove espaços nas pontas.
pub fn trimmed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    String::deserialize(deserializer).map(|raw| raw.trim().to_owned())
}

const MAX_EMAIL_CHARS: usize = 254;
const MAX_NAME_CHARS: usize = 80;

pub fn email(value: &str) -> Result<(), ValidationError> {
    if value.is_empty() {
        return Err(issue("required", "Informe seu e-mail."));
    }
    if value.chars().count() > MAX_EMAIL_CHARS || !validator::ValidateEmail::validate_email(&value)
    {
        return Err(issue("invalid_email", "Informe um e-mail válido."));
    }
    Ok(())
}

pub fn person_name(value: &str) -> Result<(), ValidationError> {
    name(value, "Informe seu nome.")
}

pub fn tenant_name(value: &str) -> Result<(), ValidationError> {
    name(value, "Informe o nome da empresa.")
}

/// Nomes aparecem em e-mails, por isso não podem carregar um link.
fn name(value: &str, required: &'static str) -> Result<(), ValidationError> {
    if value.is_empty() {
        return Err(issue("required", required));
    }
    if value.chars().count() > MAX_NAME_CHARS {
        return Err(issue("too_long", "Use no máximo 80 caracteres."));
    }
    let lowered = value.to_lowercase();
    if lowered.contains("://") || lowered.contains("www.") || value.chars().any(char::is_control) {
        return Err(issue(
            "invalid_characters",
            "Use só o nome, sem endereços de site.",
        ));
    }
    // Emojis e algumas escritas precisam destes dois no meio do texto, mas sozinhos não são um nome.
    let is_joiner = |c| matches!(c, '\u{200C}' | '\u{200D}');
    if value.chars().any(is_invisible) || value.chars().all(|c| is_joiner(c) || c.is_whitespace()) {
        return Err(issue(
            "invisible_characters",
            "Tire os caracteres invisíveis do nome.",
        ));
    }
    Ok(())
}

/// Caracteres que não aparecem, ou que invertem a ordem da leitura. Num nome, só servem para
/// imitar outro ou esconder o que ele diz.
const fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{AD}'
            | '\u{115F}'..='\u{1160}'
            | '\u{200B}'
            | '\u{200E}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// Só exige que a senha tenha sido informada; a política fica em `modules::auth::password`.
pub fn required_password(value: &super::secret::Secret) -> Result<(), ValidationError> {
    if value.expose().is_empty() {
        return Err(issue("required", "Informe sua senha."));
    }
    Ok(())
}

fn issue(code: &'static str, message: &'static str) -> ValidationError {
    ValidationError::new(code).with_message(message.into())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use axum::{
        body::Body,
        extract::FromRequest,
        http::{Request, header},
    };
    use serde::Deserialize;
    use validator::Validate;

    use super::{ValidatedJson, email, normalized_email, person_name, trimmed};
    use crate::shared::error::AppError;

    #[derive(Debug, Deserialize, Validate)]
    #[serde(deny_unknown_fields)]
    struct Sample {
        #[serde(deserialize_with = "normalized_email")]
        #[validate(custom(function = "email"))]
        email: String,
        #[serde(deserialize_with = "trimmed")]
        #[validate(custom(function = "person_name"))]
        name: String,
    }

    async fn read(content_type: &str, body: &str) -> Result<Sample, AppError> {
        let request = Request::post("/")
            .header(header::CONTENT_TYPE, content_type)
            .body(Body::from(body.to_owned()))
            .unwrap();
        ValidatedJson::from_request(request, &())
            .await
            .map(|ValidatedJson(value)| value)
    }

    #[tokio::test]
    async fn normaliza_antes_de_validar() {
        let sample = read(
            "application/json",
            r#"{ "email": " ANA@X.com ", "name": "  Ana Lima " }"#,
        )
        .await
        .unwrap();
        assert_eq!(
            (sample.email.as_str(), sample.name.as_str()),
            ("ana@x.com", "Ana Lima")
        );
    }

    #[tokio::test]
    async fn json_malformado_da_400() {
        let error = read("application/json", "{").await.unwrap_err();
        assert!(matches!(error, AppError::InvalidBody), "{error:?}");
    }

    #[tokio::test]
    async fn tipo_errado_da_415() {
        let error = read("text/plain", "{}").await.unwrap_err();
        assert!(matches!(error, AppError::UnsupportedMediaType), "{error:?}");
    }

    #[tokio::test]
    async fn campo_desconhecido_da_422() {
        let body = r#"{ "email": "a@x.com", "name": "Ana", "role": "owner" }"#;
        let error = read("application/json", body).await.unwrap_err();
        assert!(matches!(error, AppError::Validation(_)), "{error:?}");
    }

    #[tokio::test]
    async fn validacao_lista_os_campos() {
        let error = read("application/json", r#"{ "email": "ana", "name": " " }"#)
            .await
            .unwrap_err();
        let AppError::Validation(fields) = error else {
            panic!("{error:?}");
        };
        let found: Vec<_> = fields
            .iter()
            .map(|field| (&*field.field, &*field.code, &*field.message))
            .collect();
        assert_eq!(
            found,
            [
                ("email", "invalid_email", "Informe um e-mail válido."),
                ("name", "required", "Informe seu nome."),
            ]
        );
    }

    #[test]
    fn nome_recusa_site_controle_e_tamanho() {
        let long = "a".repeat(81);
        for invalid in ["", "www.x.com", "a://b", "a\u{0}b", &long] {
            assert!(person_name(invalid).is_err(), "{invalid:?}");
        }
        for valid in ["Ana", "D'Ávila & Filhos", "李小龙", &"é".repeat(80)] {
            assert!(person_name(valid).is_ok(), "{valid:?}");
        }
    }

    #[test]
    fn nome_recusa_caracteres_invisiveis() {
        for invalid in [
            "Ana \u{202E}aminA",
            "A\u{200B}na",
            "Ana\u{2028}Lima",
            "\u{3164}",
            "\u{200D}",
            "\u{200D} \u{200C}",
            "\u{E0041}na",
        ] {
            let error = person_name(invalid).unwrap_err();
            assert_eq!(error.code, "invisible_characters", "{invalid:?}");
        }
        for valid in ["👩\u{200D}🚀 Ótica", "José", "می\u{200C}خواهم"] {
            assert!(person_name(valid).is_ok(), "{valid:?}");
        }
    }
}
