//! Cálculo de um orçamento (especificação da Etapa 5, seção 7). Sem banco nem HTTP: a prévia, o
//! salvamento e a duplicação passam todos por aqui.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::{
    error::AppError,
    money::{Money, Quantity},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum DiscountKind {
    /// Percentual, de 0 a 100.
    Percent,
    /// Valor fixo, em reais.
    Amount,
}

impl DiscountKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Percent => "percent",
            Self::Amount => "amount",
        }
    }

    /// Para o que veio do banco, onde só cabem estes dois.
    pub(super) fn from_stored(key: &str) -> Result<Self, AppError> {
        [Self::Percent, Self::Amount]
            .into_iter()
            .find(|kind| kind.key() == key)
            .ok_or(AppError::Internal("tipo de desconto desconhecido no banco"))
    }
}

/// Desconto já conferido e maior que zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct Discount {
    pub kind: DiscountKind,
    /// Percentual ou valor em reais, sempre com 2 casas depois do ponto.
    #[schema(value_type = String, example = "7.50")]
    pub value: Money,
}

impl Discount {
    /// Como `7,5%` ou `R$ 50,00`.
    pub fn written(&self) -> String {
        match self.kind {
            DiscountKind::Percent => {
                format!("{}%", Quantity::from_stored(self.value.amount()).written())
            }
            DiscountKind::Amount => self.value.written(),
        }
    }
}

/// O que um item tem de números.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub quantity: Quantity,
    pub unit_price: Money,
    pub discount: Option<Discount>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Totals {
    /// Total de cada item, na ordem enviada.
    #[schema(value_type = Vec<String>, example = json!(["45.00"]))]
    pub lines: Vec<Money>,
    /// Soma dos totais dos itens.
    #[schema(value_type = String, example = "45.00")]
    pub subtotal: Money,
    /// Quanto o desconto geral tira, em reais.
    #[schema(value_type = String, example = "0.00")]
    pub discount_total: Money,
    #[schema(value_type = String, example = "45.00")]
    pub total: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcError {
    /// O valor deste item, antes do desconto, passa do máximo.
    LineTooLarge(usize),
    /// O desconto deste item é maior que o valor dele.
    LineDiscount(usize),
    /// O desconto geral é maior que o subtotal.
    Discount,
    /// O subtotal passa do máximo.
    TooLarge,
}

/// Total de cada item e do orçamento. Devolve todos os erros, para a tela marcar cada campo de uma
/// vez.
pub fn totals(lines: &[Line], discount: Option<&Discount>) -> Result<Totals, Vec<CalcError>> {
    let (mut found, mut errors) = (Vec::with_capacity(lines.len()), Vec::new());
    for (position, line) in lines.iter().enumerate() {
        match line_total(position, line) {
            Ok(total) => found.push(total),
            Err(error) => errors.push(error),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // Soma o que a pessoa vê em cada item, e não os valores antes de arredondar.
    let subtotal = found
        .iter()
        .try_fold(Decimal::ZERO, |sum, total| sum.checked_add(total.amount()))
        .and_then(Money::rounded)
        .ok_or_else(|| vec![CalcError::TooLarge])?;
    let (discount_total, total) =
        apply(discount, subtotal).ok_or_else(|| vec![CalcError::Discount])?;
    Ok(Totals {
        lines: found,
        subtotal,
        discount_total,
        total,
    })
}

fn line_total(position: usize, line: &Line) -> Result<Money, CalcError> {
    let gross = line
        .quantity
        .amount()
        .checked_mul(line.unit_price.amount())
        .and_then(Money::rounded)
        .ok_or(CalcError::LineTooLarge(position))?;
    apply(line.discount.as_ref(), gross)
        .map(|(_, total)| total)
        .ok_or(CalcError::LineDiscount(position))
}

/// Quanto o desconto tira do valor e quanto sobra. Vazio se tira mais do que há.
fn apply(discount: Option<&Discount>, base: Money) -> Option<(Money, Money)> {
    let taken = match discount {
        None => Money::ZERO,
        Some(Discount {
            kind: DiscountKind::Amount,
            value,
        }) => *value,
        // Divide por último, para arredondar uma vez só.
        Some(Discount {
            kind: DiscountKind::Percent,
            value,
        }) => Money::rounded(
            base.amount()
                .checked_mul(value.amount())?
                .checked_div(Decimal::ONE_HUNDRED)?,
        )?,
    };
    let left = Money::rounded(base.amount().checked_sub(taken.amount())?)?;
    Some((taken, left))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{CalcError, Discount, DiscountKind, Line, Totals, totals};
    use crate::shared::money::{Money, Quantity};

    fn money(text: &str) -> Money {
        Money::parse(text).unwrap()
    }

    /// `10%`, `R$ 4.90` ou nada.
    fn discount(text: &str) -> Option<Discount> {
        if let Some(value) = text.strip_suffix('%') {
            return Some(Discount {
                kind: DiscountKind::Percent,
                value: money(value),
            });
        }
        text.strip_prefix("R$ ").map(|value| Discount {
            kind: DiscountKind::Amount,
            value: money(value),
        })
    }

    fn line(quantity: &str, unit_price: &str, off: &str) -> Line {
        Line {
            quantity: Quantity::parse(quantity).unwrap(),
            unit_price: money(unit_price),
            discount: discount(off),
        }
    }

    fn written(money: Money) -> String {
        serde_json::to_value(money)
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned()
    }

    const MAX: &str = "999999999999.99";

    #[test]
    fn total_de_cada_item() {
        for (quantity, price, off, total) in [
            ("1.5", "33.33", "", "50.00"),
            ("1.5", "33.33", "10%", "45.00"),
            // Meio centavo sobe. O arredondamento bancário daria 0,12.
            ("0.5", "0.25", "", "0.13"),
            ("1", "0.05", "10%", "0.04"),
            ("0.5", "0.01", "", "0.01"),
            ("0.001", "0.01", "", "0.00"),
            ("0.333", "10.00", "", "3.33"),
            ("1", "99.99", "33.33%", "66.66"),
            ("3", "19.90", "100%", "0.00"),
            ("2", "19.90", "R$ 4.90", "34.90"),
            ("2", "10.00", "R$ 20.00", "0.00"),
            ("5", "0.00", "", "0.00"),
            ("1", MAX, "", MAX),
        ] {
            let found = totals(&[line(quantity, price, off)], None).unwrap();
            assert_eq!(written(found.lines[0]), total, "{quantity} x {price} {off}");
            assert_eq!(found.subtotal, found.lines[0]);
            assert_eq!(found.total, found.subtotal);
            assert_eq!(written(found.discount_total), "0.00");
        }
    }

    #[test]
    fn item_recusado() {
        for (quantity, price, off, error) in [
            ("2", "10.00", "R$ 20.01", CalcError::LineDiscount(0)),
            ("1.001", MAX, "", CalcError::LineTooLarge(0)),
            // O teto vale antes do desconto.
            ("2", "500000000000.00", "50%", CalcError::LineTooLarge(0)),
            // Os dois máximos juntos não podem causar pânico.
            ("999999999.999", MAX, "", CalcError::LineTooLarge(0)),
        ] {
            let found = totals(&[line(quantity, price, off)], None);
            assert_eq!(found, Err(vec![error]), "{quantity} x {price} {off}");
        }
    }

    fn three() -> Vec<Line> {
        vec![
            line("1.5", "33.33", "10%"),
            line("2", "19.90", "R$ 4.90"),
            line("0.5", "0.25", ""),
        ]
    }

    #[test]
    fn total_do_orcamento() {
        let cents = vec![line("0.5", "0.25", ""); 3];
        let many = |price: &str| vec![line("1", price, ""); 200];
        for (lines, off, expected) in [
            (vec![], "", ["0.00", "0.00", "0.00"]),
            (vec![], "10%", ["0.00", "0.00", "0.00"]),
            (three(), "", ["80.03", "0.00", "80.03"]),
            (three(), "7.5%", ["80.03", "6.00", "74.03"]),
            (three(), "12.5%", ["80.03", "10.00", "70.03"]),
            (three(), "100%", ["80.03", "80.03", "0.00"]),
            (three(), "R$ 80.03", ["80.03", "80.03", "0.00"]),
            (
                vec![line("1", "80.20", "")],
                "2.5%",
                ["80.20", "2.01", "78.19"],
            ),
            // A soma do que a pessoa vê em cada item, e não 0,38.
            (cents, "", ["0.39", "0.00", "0.39"]),
            (many("0.01"), "", ["2.00", "0.00", "2.00"]),
            (
                many("4999999999.99"),
                "",
                ["999999999998.00", "0.00", "999999999998.00"],
            ),
        ] {
            let found = totals(&lines, discount(off).as_ref()).unwrap();
            let amounts = [found.subtotal, found.discount_total, found.total].map(written);
            assert_eq!(amounts, expected, "{} itens, {off}", lines.len());
        }
    }

    #[test]
    fn orcamento_recusado() {
        for (lines, off, error) in [
            (three(), "R$ 80.04", CalcError::Discount),
            (vec![], "R$ 0.01", CalcError::Discount),
            (
                vec![line("1", "5000000000.00", ""); 200],
                "",
                CalcError::TooLarge,
            ),
            // O teto vale para o subtotal, mesmo que o total coubesse.
            (
                vec![line("1", "600000000000.00", ""); 2],
                "50%",
                CalcError::TooLarge,
            ),
        ] {
            let found = totals(&lines, discount(off).as_ref());
            assert_eq!(found, Err(vec![error]), "{} itens, {off}", lines.len());
        }
    }

    #[test]
    fn varios_erros_de_uma_vez() {
        let lines = [
            line("1", "10.00", "R$ 10.01"),
            line("1", "10.00", ""),
            line("2", MAX, ""),
        ];
        let expected = vec![CalcError::LineDiscount(0), CalcError::LineTooLarge(2)];
        assert_eq!(totals(&lines, None), Err(expected));
    }

    /// Números sorteados, sempre os mesmos.
    struct Draw(u64);

    impl Draw {
        fn below(&mut self, limit: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % limit
        }

        /// Percentual, valor fixo de até `base` ou nada, em centésimos.
        fn discount(&mut self, base: i128) -> Option<(DiscountKind, i128)> {
            match self.below(3) {
                0 => Some((DiscountKind::Percent, self.below(10_001).into())),
                1 => {
                    let limit = u64::try_from(base + 1).unwrap();
                    Some((DiscountKind::Amount, self.below(limit).into()))
                }
                _ => None,
            }
        }
    }

    fn hundredths(value: i128) -> String {
        format!("{}.{:02}", value / 100, value % 100)
    }

    fn drawn(off: Option<(DiscountKind, i128)>) -> Option<Discount> {
        off.map(|(kind, value)| Discount {
            kind,
            value: money(&hundredths(value)),
        })
    }

    fn taken(off: Option<(DiscountKind, i128)>, base: i128) -> i128 {
        match off {
            Some((DiscountKind::Percent, value)) => (base * value + 5000) / 10_000,
            Some((DiscountKind::Amount, value)) => value,
            None => 0,
        }
    }

    /// A mesma conta feita de outro jeito: só com inteiros, em centavos.
    #[test]
    fn contas_batem_com_inteiros() {
        let mut draw = Draw(0x9E37_79B9_7F4A_7C15);
        for round in 0..10_000 {
            let mut lines = Vec::new();
            let mut expected = Vec::new();
            for _ in 0..draw.below(8) {
                let thousandths = i128::from(draw.below(100_000) + 1);
                let price = i128::from(draw.below(1_000_000));
                let gross = (thousandths * price + 500) / 1000;
                let off = draw.discount(gross);
                expected.push(gross - taken(off, gross));
                let quantity = format!("{}.{:03}", thousandths / 1000, thousandths % 1000);
                lines.push(Line {
                    quantity: Quantity::parse(&quantity).unwrap(),
                    unit_price: money(&hundredths(price)),
                    discount: drawn(off),
                });
            }
            let subtotal: i128 = expected.iter().sum();
            let off = draw.discount(subtotal);
            let discount_total = taken(off, subtotal);
            let amount = |value: i128| {
                assert!(value >= 0, "{round}: {value}");
                money(&hundredths(value))
            };
            let expected = Totals {
                lines: expected.iter().copied().map(amount).collect(),
                subtotal: amount(subtotal),
                discount_total: amount(discount_total),
                total: amount(subtotal - discount_total),
            };
            let found = totals(&lines, drawn(off).as_ref());
            assert_eq!(found, Ok(expected), "{round}: {lines:?} {off:?}");
        }
    }
}
