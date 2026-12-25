//! Dinheiro em reais, sempre exato: `numeric` no banco, texto no JSON e nunca ponto flutuante.

use rust_decimal::Decimal;
use serde::{Serialize, Serializer};
use validator::ValidationError;

use super::validation::issue;

const MAX_WHOLE_DIGITS: usize = 12;
const PLACES: u32 = 2;

/// Valor de `0.00` a `999999999999.99`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Money(Decimal);

impl Serialize for Money {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl Money {
    /// Só algarismos e, se houver centavos, um ponto. Casas a mais são recusadas, não
    /// arredondadas.
    pub fn parse(text: &str) -> Result<Self, ValidationError> {
        let (whole, cents) = text.split_once('.').unwrap_or((text, "0"));
        let digits = |part: &str, max: usize| {
            (1..=max).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
        };
        let invalid = || issue("invalid_amount", "Digite um valor como 1.234,56.");
        if !digits(whole, MAX_WHOLE_DIGITS) || !digits(cents, 2) {
            return Err(invalid());
        }
        text.parse().map(Self::from_stored).map_err(|_| invalid())
    }

    /// Para o que veio de uma coluna `numeric(14, 2)`.
    pub fn from_stored(mut amount: Decimal) -> Self {
        amount.rescale(PLACES);
        Self(amount)
    }

    pub const fn amount(self) -> Decimal {
        self.0
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::Money;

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
