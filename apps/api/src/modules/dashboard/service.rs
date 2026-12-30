use rust_decimal::Decimal;

use super::{
    dto::{Amount, Dashboard, Period, Point},
    repo::{self, Step},
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, Member},
    shared::{error::AppError, money::Money},
};

pub async fn read(
    state: &AppState,
    access: &Authorized<Member>,
    period: Period,
) -> Result<Dashboard, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let start = repo::start(&mut tx, period).await?;
    let counts = repo::counts(&mut tx, &start).await?;
    let steps = repo::steps(&mut tx, period, &start).await?;
    let activities = repo::activities(&mut tx).await?;
    tx.commit().await?;

    // Os cartões saem dos pontos: assim nunca discordam do gráfico.
    let approvals = steps.iter().map(|step| step.approvals).sum();
    let closed = steps.iter().map(|step| step.closings).sum();
    let total: Decimal = steps.iter().map(|step| step.approved).sum();
    Ok(Dashboard {
        started: counts.started,
        customers: counts.customers,
        budgets: counts.budgets,
        open: counts.open,
        approved: Amount {
            count: approvals,
            total: Money::from_stored(total),
        },
        closed,
        conversion: percent(approvals, closed),
        points: steps.into_iter().map(point).collect(),
        activities,
    })
}

fn point(step: Step) -> Point {
    Point {
        day: step.day,
        sent: Money::from_stored(step.sent),
        approved: Money::from_stored(step.approved),
    }
}

/// O inteiro mais próximo, com o meio para cima. Vazio se não há de quê.
fn percent(part: i64, whole: i64) -> Option<i16> {
    (part * 200 + whole)
        .checked_div(whole * 2)
        .and_then(|percent| i16::try_from(percent).ok())
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn taxa_arredondada() {
        for (part, whole, expected) in [
            (0, 0, None),
            (0, 3, Some(0)),
            (1, 3, Some(33)),
            (2, 3, Some(67)),
            (1, 8, Some(13)),
            (1, 1_000, Some(0)),
            (3, 3, Some(100)),
        ] {
            assert_eq!(percent(part, whole), expected, "{part} de {whole}");
        }
    }
}
