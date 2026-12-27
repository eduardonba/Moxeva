//! Datas sem horário, como `2027-01-31`.

use serde::Serializer;
use time::{Date, macros::format_description};
use validator::ValidationError;

use super::validation::issue;

pub fn parse(typed: &str) -> Option<Date> {
    let date = Date::parse(typed, format_description!("[year]-[month]-[day]")).ok()?;
    // Um ano como 0202 é erro de digitação.
    (2000..=2999).contains(&date.year()).then_some(date)
}

/// Uma data que já passou vale: quem precisa de uma no futuro confere depois.
pub fn valid(typed: &str) -> Result<(), ValidationError> {
    parse(typed)
        .map(drop)
        .ok_or_else(|| issue("invalid_date", "Informe uma data que exista."))
}

/// Para `#[serde(serialize_with)]`.
pub fn serialize<S: Serializer>(date: &Date, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(date)
}

/// Para `#[serde(with)]`: uma data que pode faltar.
pub mod iso {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use time::Date;

    pub fn serialize<S: Serializer>(date: &Option<Date>, serializer: S) -> Result<S::Ok, S::Error> {
        match date {
            Some(date) => serializer.collect_str(date),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Date>, D::Error> {
        let text = Option::<String>::deserialize(deserializer)?;
        text.map(|text| super::parse(&text).ok_or_else(|| D::Error::custom("data inválida")))
            .transpose()
    }
}
