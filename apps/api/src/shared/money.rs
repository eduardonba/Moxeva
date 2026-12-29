//! Dinheiro em reais, sempre exato: `numeric` no banco, texto no JSON e nunca ponto flutuante.

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use validator::ValidationError;

use super::validation::issue;

const MAX_WHOLE_DIGITS: usize = 12;
const PLACES: u32 = 2;
const MAX_QUANTITY_WHOLE_DIGITS: usize = 9;
const QUANTITY_PLACES: usize = 3;

/// Só algarismos e, se houver casas, um ponto. Nada de sinal, expoente ou separador de milhar.
fn exact(text: &str, max_whole: usize, max_places: usize) -> Option<Decimal> {
    let (whole, places) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |part: &str, max: usize| {
        (1..=max).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    if !digits(whole, max_whole) || !digits(places, max_places) {
        return None;
    }
    text.parse().ok()
}

/// `1234.50` como `1.234,50`, com as casas que tiver.
fn brazilian(amount: Decimal) -> String {
    let text = amount.to_string();
    let (whole, places) = text.split_once('.').unwrap_or((&text, ""));
    let mut written = String::new();
    for (position, digit) in whole.chars().enumerate() {
        if position > 0 && (whole.len() - position).is_multiple_of(3) {
            written.push('.');
        }
        written.push(digit);
    }
    if !places.is_empty() {
        written.push(',');
        written.push_str(places);
    }
    written
}

/// Valor de `0.00` a `999999999999.99`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(Decimal);

impl Serialize for Money {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

/// Para ler de volta o que esta API gravou num documento. O que chega de fora passa por
/// [`Money::parse`], que diz o que está errado.
impl<'de> Deserialize<'de> for Money {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(deserializer)?)
            .map_err(|_| D::Error::custom("valor inválido"))
    }
}

impl Money {
    pub const ZERO: Self = Self(Decimal::from_parts(0, 0, 0, false, PLACES));
    pub const HUNDRED: Self = Self(Decimal::from_parts(10_000, 0, 0, false, PLACES));
    /// `999999999999.99`.
    pub const MAX: Self = Self(Decimal::from_parts(0x107A_3FFF, 0x5AF3, 0, false, PLACES));

    /// Casas a mais são recusadas, não arredondadas.
    pub fn parse(text: &str) -> Result<Self, ValidationError> {
        exact(text, MAX_WHOLE_DIGITS, PLACES as usize)
            .map(Self::from_stored)
            .ok_or_else(|| issue("invalid_amount", "Digite um valor como 1.234,56."))
    }

    /// Resultado de uma conta, com 2 casas. Meio centavo sobe. Vazio se for negativo ou passar do
    /// máximo.
    pub fn rounded(amount: Decimal) -> Option<Self> {
        if amount < Decimal::ZERO {
            return None;
        }
        let cents = amount.round_dp_with_strategy(PLACES, RoundingStrategy::MidpointAwayFromZero);
        Some(Self::from_stored(cents)).filter(|money| *money <= Self::MAX)
    }

    /// Para o que veio de uma coluna `numeric(14, 2)`.
    pub fn from_stored(mut amount: Decimal) -> Self {
        amount.rescale(PLACES);
        Self(amount)
    }

    pub const fn amount(self) -> Decimal {
        self.0
    }

    /// Como `R$ 1.234,50`, sem quebrar a linha no meio.
    pub fn written(self) -> String {
        format!("R$\u{a0}{}", brazilian(self.0))
    }
}

/// Quantidade de um item, de `0.001` a `999999999.999`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantity(Decimal);

impl Serialize for Quantity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

/// Para ler de volta o que esta API gravou num documento. O que chega de fora passa por
/// [`Quantity::parse`], que diz o que está errado.
impl<'de> Deserialize<'de> for Quantity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(deserializer)?)
            .map_err(|_| D::Error::custom("quantidade inválida"))
    }
}

impl Quantity {
    /// Como [`Money::parse`], com até 3 casas, e nunca zero.
    pub fn parse(text: &str) -> Result<Self, ValidationError> {
        exact(text, MAX_QUANTITY_WHOLE_DIGITS, QUANTITY_PLACES)
            .filter(|amount| !amount.is_zero())
            .map(Self::from_stored)
            .ok_or_else(|| issue("invalid_quantity", "Digite uma quantidade como 1,5."))
    }

    /// Para o que veio de uma coluna `numeric(12, 3)`. Sem os zeros à direita: `1.500` é `1.5`.
    pub fn from_stored(amount: Decimal) -> Self {
        Self(amount.normalize())
    }

    pub const fn amount(self) -> Decimal {
        self.0
    }

    /// Como `1.500,5`.
    pub fn written(self) -> String {
        brazilian(self.0)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Money, Quantity};

    #[test]
    fn escritos_em_portugues() {
        for (typed, expected) in [
            ("0", "0,00"),
            ("999.9", "999,90"),
            ("1000", "1.000,00"),
            ("999999999999.99", "999.999.999.999,99"),
        ] {
            let money = Money::parse(typed).unwrap();
            assert_eq!(money.written(), format!("R$\u{a0}{expected}"));
        }
        for (typed, expected) in [
            ("1.50", "1,5"),
            ("100", "100"),
            ("1234567.125", "1.234.567,125"),
        ] {
            assert_eq!(Quantity::parse(typed).unwrap().written(), expected);
        }
    }

    #[test]
    fn quantidade_exata() {
        for (text, written) in [
            ("1", "1"),
            ("1.50", "1.5"),
            ("100", "100"),
            ("0.001", "0.001"),
            ("999999999.999", "999999999.999"),
        ] {
            let json = serde_json::to_string(&Quantity::parse(text).unwrap()).unwrap();
            assert_eq!(json, format!("\"{written}\""), "{text}");
        }
        for invalid in [
            "",
            "0",
            "0.000",
            "-1",
            "1,5",
            "1.2345",
            "1e3",
            "1.",
            ".5",
            "1000000000",
        ] {
            let error = Quantity::parse(invalid).unwrap_err();
            assert_eq!(error.code, "invalid_quantity", "{invalid:?}");
        }
    }

    #[test]
    fn arredondamento_comercial() {
        for (exact, rounded) in [
            ("0.005", Some("0.01")),
            ("0.125", Some("0.13")),
            ("0.0049999", Some("0.00")),
            ("999999999999.994", Some("999999999999.99")),
            ("999999999999.995", None),
            ("-0.001", None),
        ] {
            let found = Money::rounded(exact.parse().unwrap());
            assert_eq!(
                found,
                rounded.map(|text| Money::parse(text).unwrap()),
                "{exact}"
            );
        }
        assert_eq!(Money::MAX, Money::parse("999999999999.99").unwrap());
        assert_eq!(serde_json::json!(Money::ZERO), "0.00");
    }

    #[test]
    fn dinheiro_exato() {
        for (text, written) in [
            ("0", "0.00"),
            ("0.1", "0.10"),
            ("10.5", "10.50"),
            ("007", "7.00"),
            ("999999999999.99", "999999999999.99"),
        ] {
            let json = serde_json::to_string(&Money::parse(text).unwrap()).unwrap();
            assert_eq!(json, format!("\"{written}\""), "{text}");
        }
        for invalid in [
            "",
            " ",
            "-1",
            "+1",
            "1.234",
            "1,5",
            "1e3",
            "1.",
            ".5",
            "1.2.3",
            "1 0",
            "١",
            "1000000000000",
        ] {
            let error = Money::parse(invalid).unwrap_err();
            assert_eq!(error.code, "invalid_amount", "{invalid:?}");
        }
    }
}
