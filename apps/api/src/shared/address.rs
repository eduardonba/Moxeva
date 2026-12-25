//! Endereço no Brasil. Todo campo é opcional.

use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;
use validator::{Validate, ValidationError};

use super::validation::{self, issue, short_text};

const STATES: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE",
    "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Address {
    /// CEP, com ou sem hífen. Volta só com os 8 números.
    #[serde(deserialize_with = "postal_code")]
    #[validate(custom(function = "valid_postal_code"))]
    #[schema(required, nullable)]
    pub postal_code: Option<String>,
    #[serde(deserialize_with = "validation::optional")]
    #[validate(custom(function = "short_text::<120>"))]
    #[schema(required, nullable, max_length = 120)]
    pub street: Option<String>,
    #[serde(deserialize_with = "validation::optional")]
    #[validate(custom(function = "short_text::<120>"))]
    #[schema(required, nullable, max_length = 120)]
    pub number: Option<String>,
    #[serde(deserialize_with = "validation::optional")]
    #[validate(custom(function = "short_text::<120>"))]
    #[schema(required, nullable, max_length = 120)]
    pub complement: Option<String>,
    /// Bairro.
    #[serde(deserialize_with = "validation::optional")]
    #[validate(custom(function = "short_text::<120>"))]
    #[schema(required, nullable, max_length = 120)]
    pub district: Option<String>,
    #[serde(deserialize_with = "validation::optional")]
    #[validate(custom(function = "short_text::<120>"))]
    #[schema(required, nullable, max_length = 120)]
    pub city: Option<String>,
    /// Sigla do estado, como `SP`.
    #[serde(deserialize_with = "state")]
    #[validate(custom(function = "valid_state"))]
    #[schema(required, nullable)]
    pub state: Option<String>,
}

/// Para `#[serde(deserialize_with)]`: um endereço todo em branco é o mesmo que nenhum.
pub fn optional<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Address>, D::Error> {
    let typed = Option::<Address>::deserialize(deserializer)?;
    Ok(typed.filter(|address| *address != Address::default()))
}

fn postal_code<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let typed = validation::optional(deserializer)?;
    Ok(typed.map(|typed| typed.replace(['-', '.', ' '], "")))
}

fn state<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let typed = validation::optional(deserializer)?;
    Ok(typed.map(|typed| typed.to_uppercase()))
}

fn valid_postal_code(value: &str) -> Result<(), ValidationError> {
    if value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Ok(());
    }
    Err(issue("invalid_postal_code", "O CEP tem 8 números."))
}

fn valid_state(value: &str) -> Result<(), ValidationError> {
    if STATES.contains(&value) {
        return Ok(());
    }
    Err(issue("invalid_state", "Escolha um estado."))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::{Value, json};
    use validator::Validate;

    use super::Address;

    fn read(field: &str, value: &str) -> Address {
        let mut data = json!({
            "postal_code": null, "street": null, "number": null, "complement": null,
            "district": null, "city": null, "state": null,
        });
        data[field] = Value::from(value);
        serde_json::from_value(data).unwrap()
    }

    #[test]
    fn cep_e_estado() {
        assert_eq!(
            read("postal_code", " 01.310-100").postal_code.as_deref(),
            Some("01310100")
        );
        assert_eq!(read("state", " sp ").state.as_deref(), Some("SP"));
        for (field, value) in [
            ("postal_code", "0131010"),
            ("postal_code", "013101000"),
            ("postal_code", "0131010A"),
            ("postal_code", "-"),
            ("state", "XX"),
            ("state", "S"),
            ("street", &"a".repeat(121)),
        ] {
            assert!(read(field, value).validate().is_err(), "{field} {value}");
        }
        assert!(read("street", &"é".repeat(120)).validate().is_ok());
    }

    #[test]
    fn endereco_em_branco() {
        let kept = |field: &str, value: &str| {
            let sent = serde_json::to_value(read(field, value)).unwrap();
            super::optional(sent).unwrap().is_some()
        };
        assert!(!kept("street", "  "));
        assert!(kept("city", "Santos"));
        assert_eq!(super::optional(Value::Null).unwrap(), None);
    }

    #[test]
    fn campo_ausente_e_recusado() {
        assert!(serde_json::from_value::<Address>(json!({ "city": "Santos" })).is_err());
    }
}
