use uuid::Uuid;

use super::{
    dto::{AuditPage, AuditQuery, unknown},
    repo::{self, Point},
};
use crate::{
    app::AppState,
    modules::tenants::access::{AuditRead, Authorized},
    shared::{
        audit::{Subject, TenantAction},
        error::AppError,
        pagination::PAGE_SIZE,
    },
};

pub async fn read(
    state: &AppState,
    access: &Authorized<AuditRead>,
    query: &AuditQuery,
) -> Result<AuditPage, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let (since, until) = repo::limits(&mut tx, query.from, query.to).await?;
    let person = match query.actor {
        Some(id) => {
            let found = repo::find(&mut tx, id).await?;
            Some(
                found
                    .and_then(|(_, by)| by)
                    .ok_or_else(|| unknown("actor"))?,
            )
        }
        None => None,
    };
    // Um limite superior só: com dois, o banco começa pelo registro mais novo de todos.
    let mut start: Point = (until, Uuid::nil());
    if let Some(id) = query.before {
        let (seen, _) = repo::find(&mut tx, id)
            .await?
            .ok_or_else(|| unknown("before"))?;
        start = start.min(seen);
    }

    let mut ids = match (query.subject, person) {
        (None, None) => repo::recent(&mut tx, since, start).await?,
        (Some(subject), None) => repo::by_action(&mut tx, since, start, &subject.actions()).await?,
        (subject, Some(person)) => {
            let actions = subject.map_or_else(every_action, Subject::actions);
            repo::by_person(&mut tx, since, start, &actions, person).await?
        }
    };
    let page = PAGE_SIZE as usize;
    let more = ids.len() > page;
    ids.truncate(page);
    let items = repo::entries(&mut tx, &ids).await?;
    let people = repo::people(&mut tx).await?;
    tx.commit().await?;

    let people = people.into_iter().map(|(user, mut listed)| {
        // O mesmo registro que veio no pedido, para a escolha continuar marcada.
        if let Some(asked) = query.actor.filter(|_| person == Some(user)) {
            listed.id = asked;
        }
        listed
    });
    Ok(AuditPage {
        next: ids.last().copied().filter(|_| more),
        items,
        people: people.collect(),
    })
}

fn every_action() -> Vec<String> {
    let keys = TenantAction::ALL.iter().map(|action| action.key());
    keys.map(str::to_owned).collect()
}
