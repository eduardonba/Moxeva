//! Leitura e validação do corpo das requisições.

use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
    http::StatusCode,
};
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use validator::{Validate, ValidationError, ValidationErrors, ValidationErrorsKind};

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
    let mut fields = Vec::new();
    collect(errors, "", &mut fields);
    fields.sort_by(|a, b| a.field.cmp(&b.field));
    AppError::Validation(fields)
}

/// Um campo de dentro de outro, como o CEP de um endereço, aparece só com o próprio nome. Dentro de
/// uma lista, com a posição, contando do zero: `items.36.unit_price`.
fn collect(errors: &ValidationErrors, prefix: &str, fields: &mut Vec<FieldError>) {
    for (name, kind) in errors.errors() {
        match kind {
            ValidationErrorsKind::Field(errors) => {
                let Some(error) = errors.first() else {
                    continue;
                };
                let of_struct = error.params.get(FIELD).and_then(|field| field.as_str());
                fields.push(FieldError {
                    field: format!("{prefix}{}", of_struct.unwrap_or(name)).into(),
                    code: error.code.clone(),
                    message: error
                        .message
                        .clone()
                        .unwrap_or_else(|| "Valor inválido.".into()),
                });
            }
            ValidationErrorsKind::Struct(inner) => collect(inner, prefix, fields),
            ValidationErrorsKind::List(items) => {
                for (position, inner) in items {
                    collect(inner, &format!("{prefix}{name}.{position}."), fields);
                }
            }
        }
    }
}

/// Parâmetro que diz de qual campo é o erro de uma regra que olha para vários.
const FIELD: &str = "field";

/// Erro de uma regra que olha para vários campos, para aparecer neste.
pub fn on_field(field: &'static str, code: &'static str, message: &'static str) -> ValidationError {
    let mut error = issue(code, message);
    error.add_param(FIELD.into(), &field);
    error
}

/// Para `#[serde(deserialize_with)]`: a mesma conta com ou sem espaços e maiúsculas.
pub fn normalized_email<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    String::deserialize(deserializer).map(|raw| raw.trim().to_lowercase())
}

/// Para `#[serde(deserialize_with)]`: remove espaços nas pontas.
pub fn trimmed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    String::deserialize(deserializer).map(|raw| raw.trim().to_owned())
}

/// Para `#[serde(deserialize_with)]`: uma linha de texto, com espaços simples.
pub fn single_line<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    String::deserialize(deserializer).map(|raw| simple_spaces(&raw))
}

fn simple_spaces(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// O que foi digitado depois de arrumado, ou nada, se não sobrou o que ler. O que não se vê sai
/// sem aviso: costuma vir de texto colado, e a pessoa não teria como achar.
fn optional_text<'de, D: Deserializer<'de>>(
    deserializer: D,
    tidy: impl Fn(&str) -> String,
) -> Result<Option<String>, D::Error> {
    let raw = Option::<String>::deserialize(deserializer)?;
    let text = raw.map(|raw| {
        let lines = raw.replace(['\u{2028}', '\u{2029}'], "\n");
        tidy(&lines.replace(is_invisible, ""))
    });
    Ok(text.filter(|text| text.chars().any(shows)))
}

/// Para `#[serde(deserialize_with)]`: como [`single_line`], e vazio é o mesmo que nada. O campo
/// continua obrigatório: num `PUT`, um esquecido apagaria o que estava gravado.
pub fn optional<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    optional_text(deserializer, simple_spaces)
}

/// Para `#[serde(deserialize_with)]`: e-mail que pode faltar.
pub fn optional_email<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    optional_text(deserializer, |raw| raw.trim().to_lowercase())
}

/// Para `#[serde(deserialize_with)]`: texto de várias linhas que pode faltar. O navegador manda
/// cada quebra com dois caracteres, e a pessoa só vê uma.
pub fn multiline<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    optional_text(deserializer, |raw| {
        raw.replace("\r\n", "\n")
            .replace('\r', "\n")
            .trim()
            .to_owned()
    })
}

/// Para `#[serde(deserialize_with)]`: campo que aceita `null` mas não pode faltar. `Option`
/// sozinho aceitaria um `PUT` incompleto, e o que faltou seria apagado.
pub fn nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

/// Nome de um cadastro: obrigatório, em uma linha.
pub fn label<const MAX: usize>(value: &str) -> Result<(), ValidationError> {
    if !value.chars().any(shows) {
        return Err(issue("required", "Preencha este campo."));
    }
    short_text::<MAX>(value)?;
    if value.chars().any(is_invisible) {
        return Err(issue(
            "invisible_characters",
            "Tire os caracteres invisíveis do texto.",
        ));
    }
    Ok(())
}

/// Texto de uma linha que pode faltar.
pub fn short_text<const MAX: usize>(value: &str) -> Result<(), ValidationError> {
    plain_text(value, MAX, char::is_control)
}

/// Texto de várias linhas.
pub fn long_text<const MAX: usize>(value: &str) -> Result<(), ValidationError> {
    plain_text(value, MAX, |c| c.is_control() && !matches!(c, '\n' | '\t'))
}

fn plain_text(
    value: &str,
    max: usize,
    refused: impl Fn(char) -> bool,
) -> Result<(), ValidationError> {
    if value.chars().count() > max {
        let message = format!("Use no máximo {} caracteres.", with_thousands(max));
        return Err(ValidationError::new("too_long").with_message(message.into()));
    }
    if value.chars().any(refused) {
        return Err(issue(
            "invalid_characters",
            "Tire os caracteres que não são texto.",
        ));
    }
    Ok(())
}

/// Como se escreve em português: 2.000.
fn with_thousands(number: usize) -> String {
    if number < 1000 {
        return number.to_string();
    }
    format!("{}.{:03}", number / 1000, number % 1000)
}

/// Telefone como a pessoa escreve, até com ramal.
pub fn phone(value: &str) -> Result<(), ValidationError> {
    let digits = value.chars().filter(char::is_ascii_digit).count();
    if digits < MIN_PHONE_DIGITS
        || value.chars().count() > MAX_PHONE_CHARS
        || value.chars().any(char::is_control)
    {
        return Err(issue(
            "invalid_phone",
            "Use pelo menos 8 números, e no máximo 30 caracteres.",
        ));
    }
    Ok(())
}

const MAX_EMAIL_CHARS: usize = 254;
const MAX_NAME_CHARS: usize = 80;
const MIN_PHONE_DIGITS: usize = 8;
const MAX_PHONE_CHARS: usize = 30;

pub fn email(value: &str) -> Result<(), ValidationError> {
    if value.is_empty() {
        return Err(issue("required", "Informe seu e-mail."));
    }
    // A regra da biblioteca aceita qualquer coisa antes de um IP entre colchetes.
    let refused = |c: char| c.is_whitespace() || c.is_control() || is_invisible(c);
    if value.chars().count() > MAX_EMAIL_CHARS
        || value.chars().any(refused)
        || !validator::ValidateEmail::validate_email(&value)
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
    if value.chars().any(is_invisible) || value.chars().all(|c| is_joiner(c) || c.is_whitespace()) {
        return Err(issue(
            "invisible_characters",
            "Tire os caracteres invisíveis do nome.",
        ));
    }
    Ok(())
}

/// Emojis e algumas escritas precisam destes dois no meio do texto, mas sozinhos não são um nome.
const fn is_joiner(c: char) -> bool {
    matches!(c, '\u{200C}' | '\u{200D}')
}

/// O que a pessoa consegue ver.
const fn shows(c: char) -> bool {
    !(c.is_whitespace() || is_joiner(c) || is_invisible(c))
}

/// Caracteres que não aparecem, ou que invertem a ordem da leitura. Num nome, só servem para
/// imitar outro ou esconder o que ele diz.
pub(super) const fn is_invisible(c: char) -> bool {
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

pub fn issue(code: &'static str, message: &'static str) -> ValidationError {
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
    use serde_json::json;
    use validator::Validate;

    use super::{
        ValidatedJson, email, label, long_text, multiline, normalized_email, optional,
        optional_email, person_name, phone, short_text, single_line, trimmed,
    };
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

    #[derive(Debug, Deserialize, Validate)]
    struct Inner {
        #[serde(deserialize_with = "single_line")]
        #[validate(custom(function = "label::<3>"))]
        postal_code: String,
    }

    #[derive(Debug, Deserialize, Validate)]
    struct Record {
        #[serde(deserialize_with = "single_line")]
        #[validate(custom(function = "label::<120>"))]
        name: String,
        #[serde(deserialize_with = "optional")]
        #[validate(custom(function = "short_text::<5>"))]
        role: Option<String>,
        #[serde(deserialize_with = "optional_email")]
        #[validate(custom(function = "super::email"))]
        email: Option<String>,
        #[serde(deserialize_with = "multiline")]
        #[validate(custom(function = "long_text::<2000>"))]
        notes: Option<String>,
        #[validate(nested)]
        address: Option<Inner>,
    }

    #[derive(Debug, Deserialize, Validate)]
    struct Listed {
        #[validate(nested)]
        items: Vec<Inner>,
        #[validate(nested)]
        address: Inner,
    }

    /// Dentro de uma lista, o erro diz de qual item é. Contando do zero, como no JSON.
    #[tokio::test]
    async fn erro_de_item_diz_a_posicao() {
        let inner = |code: &str| json!({ "postal_code": code });
        let body = json!({ "items": [inner("1"), inner(""), inner("1234")], "address": inner("") });
        let request = Request::post("/")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let error = ValidatedJson::<Listed>::from_request(request, &())
            .await
            .unwrap_err();
        let expected = [
            ("items.1.postal_code", "required"),
            ("items.2.postal_code", "too_long"),
            ("postal_code", "required"),
        ];
        let expected = expected.map(|(field, code)| (field.to_owned(), code.to_owned()));
        assert_eq!(codes(error), expected);
    }

    async fn record(body: serde_json::Value) -> Result<Record, AppError> {
        let request = Request::post("/")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        ValidatedJson::from_request(request, &())
            .await
            .map(|ValidatedJson(value)| value)
    }

    fn codes(error: AppError) -> Vec<(String, String)> {
        let AppError::Validation(fields) = error else {
            panic!("{error:?}");
        };
        fields
            .into_iter()
            .map(|field| (field.field.into_owned(), field.code.into_owned()))
            .collect()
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

    #[test]
    fn email_recusa_espacos_e_o_que_nao_se_ve() {
        for invalid in [
            "ana",
            "a b@x.com",
            "ana@qualquer coisa[1.1.1.1]",
            "a@\u{0}[1.1.1.1]",
            "ana@x\u{200B}[1.1.1.1]",
        ] {
            assert!(email(invalid).is_err(), "{invalid:?}");
        }
        for valid in ["ana@x.com", "ana+loja@casa.example", "joao@ótica.example"] {
            assert!(email(valid).is_ok(), "{valid:?}");
        }
    }

    /// Texto colado costuma trazer caracteres que ninguém vê, e a pessoa não teria como tirar.
    #[tokio::test]
    async fn texto_opcional_perde_o_que_nao_se_ve() {
        for (typed, saved) in [
            ("AB-1\u{200B}", Some("AB-1")),
            ("\u{202A}Loja\u{202C}", Some("Loja")),
            ("\u{200B}", None),
            ("\u{200D}", None),
            ("A\u{2028}B", Some("A B")),
            ("👩\u{200D}🚀", Some("👩\u{200D}🚀")),
        ] {
            let found = record(json!({
                "name": "Ana", "role": typed, "email": null, "notes": null, "address": null,
            }))
            .await
            .unwrap();
            assert_eq!(found.role.as_deref(), saved, "{typed:?}");
        }
    }

    #[tokio::test]
    async fn vazio_e_o_mesmo_que_nada() {
        let found = record(json!({
            "name": "  Ótica \t Central ", "role": " ", "email": " ANA@X.com ", "notes": "\r\n ",
            "address": null,
        }))
        .await
        .unwrap();
        assert_eq!(found.name, "Ótica Central");
        assert_eq!(found.role, None);
        assert_eq!(found.email.as_deref(), Some("ana@x.com"));
        assert_eq!(found.notes, None);
        assert!(found.address.is_none());
    }

    #[tokio::test]
    async fn texto_longo_normaliza_quebras() {
        let base = json!({ "name": "A", "role": null, "email": null, "address": null });
        let with_notes = |notes: String| {
            let mut data = base.clone();
            data["notes"] = notes.into();
            data
        };
        let found = record(with_notes("a\r\n".repeat(1000))).await.unwrap();
        assert_eq!(found.notes.unwrap().chars().count(), 1999);
        let found = record(with_notes("a\rb\tc".to_owned())).await.unwrap();
        assert_eq!(found.notes.as_deref(), Some("a\nb\tc"));
        for (notes, code) in [
            ("a".repeat(2001), "too_long"),
            ("a\0b".to_owned(), "invalid_characters"),
        ] {
            let error = record(with_notes(notes)).await.unwrap_err();
            assert_eq!(codes(error), [("notes".to_owned(), code.to_owned())]);
        }
    }

    #[tokio::test]
    async fn erro_de_campo_aninhado_aparece() {
        let error = record(json!({
            "name": "", "role": "Gerente", "email": null, "notes": null,
            "address": { "postal_code": "0131" },
        }))
        .await
        .unwrap_err();
        let expected = [
            ("name", "required"),
            ("postal_code", "too_long"),
            ("role", "too_long"),
        ];
        let expected = expected.map(|(field, code)| (field.to_owned(), code.to_owned()));
        assert_eq!(codes(error), expected);
    }

    #[test]
    fn nome_de_cadastro() {
        for (invalid, code) in [
            ("", "required"),
            ("\u{200B}", "required"),
            ("\u{200D} \u{3164}", "required"),
            (&"a".repeat(121), "too_long"),
            ("a\0b", "invalid_characters"),
            ("Ana \u{202E}aminA", "invisible_characters"),
        ] {
            let error = label::<120>(invalid).unwrap_err();
            assert_eq!(error.code, code, "{invalid:?}");
        }
        for valid in ["Loja www.x.com", "👩\u{200D}🚀 Ótica", &"é".repeat(120)] {
            assert!(label::<120>(valid).is_ok(), "{valid:?}");
        }
    }

    #[test]
    fn telefone_como_foi_digitado() {
        for valid in ["(11) 98765-4321", "+55 11 3333-4444 ramal 21", "33334444"] {
            assert!(phone(valid).is_ok(), "{valid}");
        }
        for invalid in ["1234-567", "ramal", "3333\u{0}4444", &"9".repeat(31)] {
            let error = phone(invalid).unwrap_err();
            assert_eq!(error.code, "invalid_phone", "{invalid:?}");
        }
    }
}
