//! Rascunho, envio e encerramento de propostas. Cada mudança e o registro dela acontecem juntos.
//!
//! As travas seguem a ordem dos orçamentos: orçamento, propostas dele da menor para a maior
//! versão, cliente, itens do catálogo e contador. O que mexe numa proposta só prende a linha dela.
//! Ninguém prende uma proposta e depois um orçamento.

use serde_json::{Value, json};
use time::Date;
use uuid::Uuid;

use super::{
    document::{self, Texts},
    dto::{
        ProposalData, ProposalDetails, ProposalEvent, ProposalEventKind, ProposalLink,
        ProposalQuery, ProposalSummary, ProposalUpdate, RegisterAnswer, SendProposal,
    },
    repo,
    sheet::{self, Signer},
    state::ProposalState,
};
use crate::{
    app::AppState,
    modules::{
        billing,
        budgets::{self, dto::BudgetRow},
        customers,
        tenants::{
            TenantTx, Trace,
            access::{Authorized, Member, ProposalsWrite},
            logo, profile,
        },
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        date,
        error::{AppError, Existing, FieldError, Resource},
        pagination::Page,
        rate_limit::PDF_USER,
        request::RequestContext,
        token::Token,
    },
};

/// Versões por orçamento. O banco também garante.
const MAX_VERSIONS: i16 = 20;

pub async fn list(
    state: &AppState,
    access: &Authorized<Member>,
    query: &ProposalQuery,
) -> Result<Page<ProposalSummary>, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let total = repo::count(&mut tx, query).await?;
    let page = query.list.page.within(total);
    let items = repo::list(&mut tx, query, page).await?;
    tx.commit().await?;
    Ok(Page::new(items, page, total))
}

pub async fn read(
    state: &AppState,
    access: &Authorized<Member>,
    id: Uuid,
) -> Result<ProposalDetails, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let found = details(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    tx.commit().await?;
    Ok(found)
}

/// O nome do arquivo e o PDF do que foi enviado, com a logo de hoje.
pub async fn export(
    state: &AppState,
    access: &Authorized<Member>,
    id: Uuid,
) -> Result<(String, Vec<u8>), AppError> {
    let person = access.session.user.id.to_string();
    state.limiter.hit(&PDF_USER, &person, "")?;
    let mut tx = access.snapshot(&state.db).await?;
    let row = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    let document = row.document.ok_or(AppError::ProposalDraft)?.shown;
    let closed_on = match row.closed_at {
        Some(at) => Some(date::local_day(tx.conn(), at).await?),
        None => None,
    };
    let logo = logo::read(&mut tx).await?;
    // Devolve a conexão antes de gerar.
    tx.commit().await?;

    let by = row.answer.as_ref().map(|answer| match &answer.name {
        Some(name) if answer.by_client => Signer::Client(name),
        _ => Signer::Company(&document.company.name),
    });
    let notice = sheet::notice(row.state, closed_on, by);
    let bytes = state
        .pdf
        .render(sheet::proposal(&document, notice, logo))
        .await?;

    let mut tx = access.begin(&state.db).await?;
    let changes = json!({ "number": row.number });
    let context = &access.session.context;
    record(
        &mut tx,
        state,
        context,
        TenantAction::ProposalExported,
        id,
        changes,
    )
    .await?;
    tx.commit().await?;
    Ok((sheet::proposal_file(&document), bytes))
}

/// Rascunho da próxima versão. O número de um rascunho excluído volta: ninguém de fora o viu.
pub async fn create(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    budget_id: Uuid,
) -> Result<ProposalDetails, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let budget = budgets::repo::lock(&mut tx, budget_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if budget.archived {
        return Err(AppError::BudgetArchived);
    }
    let versions = repo::lock_versions(&mut tx, budget_id).await?;
    let with = |state| versions.iter().find(move |other| other.state == state);
    if with(ProposalState::Approved).is_some() {
        return Err(AppError::AlreadyApproved);
    }
    if let Some(draft) = with(ProposalState::Draft) {
        return Err(AppError::DraftExists(Existing {
            id: draft.id,
            archived: false,
        }));
    }
    let valid_until = budget.data.valid_until;
    let (version, id) = match versions.last() {
        Some(last) if last.version >= MAX_VERSIONS => return Err(AppError::ProposalLimit),
        Some(last) => {
            let version = last.version + 1;
            let (title, intro, terms) = (&last.title, last.intro.as_deref(), last.terms.as_deref());
            let id = repo::insert(
                &mut tx,
                budget_id,
                version,
                title,
                intro,
                terms,
                valid_until,
            );
            (version, id.await?)
        }
        None => {
            let terms = profile::read(&mut tx).await?.proposal_terms;
            let (title, terms) = (&budget.data.title, terms.as_deref());
            let id = repo::insert(&mut tx, budget_id, 1, title, None, terms, valid_until);
            (1, id.await?)
        }
    };
    let changes = json!({ "number": budget.number, "version": version });
    let context = &access.session.context;
    record(
        &mut tx,
        state,
        context,
        TenantAction::ProposalCreated,
        id,
        changes,
    )
    .await?;
    finish(tx, id).await
}

/// O rascunho pode ficar incompleto: só o envio confere se falta algo.
pub async fn update(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
    update: ProposalUpdate,
) -> Result<ProposalDetails, AppError> {
    let data = ProposalData::try_from(update.proposal)?;
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.state != ProposalState::Draft {
        return Err(AppError::NotDraft);
    }
    let live = repo::live(&mut tx, current.budget_id, id).await?;
    if live.is_some_and(|live| live.state == ProposalState::Approved) {
        return Err(AppError::AlreadyApproved);
    }
    if current.revision != update.revision {
        return Err(AppError::Stale);
    }
    let fields = data.changed_from(&current.data);
    if !fields.is_empty() {
        repo::update(&mut tx, id, &data).await?;
        let changes = json!({ "fields": fields });
        let context = &access.session.context;
        record(
            &mut tx,
            state,
            context,
            TenantAction::ProposalUpdated,
            id,
            changes,
        )
        .await?;
    }
    finish(tx, id).await
}

pub async fn delete(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.state != ProposalState::Draft {
        return Err(AppError::NotDraft);
    }
    repo::delete(&mut tx, id).await?;
    let changes = json!({ "number": current.number, "version": current.version });
    let context = &access.session.context;
    record(
        &mut tx,
        state,
        context,
        TenantAction::ProposalDeleted,
        id,
        changes,
    )
    .await?;
    tx.commit().await
}

/// Congela o rascunho e cria o link. A versão que estava em aberto deixa de valer na mesma
/// transação: nunca há duas esperando resposta.
pub async fn send(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
    seen: SendProposal,
) -> Result<ProposalLink, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let budget_id = repo::budget_of(&mut tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let budget = budgets::repo::lock(&mut tx, budget_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let versions = repo::lock_versions(&mut tx, budget_id).await?;
    let draft = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if draft.state != ProposalState::Draft {
        return Err(AppError::NotDraft);
    }
    if versions
        .iter()
        .any(|other| other.state == ProposalState::Approved)
    {
        return Err(AppError::AlreadyApproved);
    }
    if draft.revision != seen.revision || budget.revision != seen.budget_revision {
        return Err(AppError::Stale);
    }
    if budget.archived {
        return Err(AppError::BudgetArchived);
    }
    let (today, latest) = repo::sending_days(&mut tx).await?;
    let missing = missing_to_send(&budget, draft.data.valid_until, today, latest);
    if !missing.is_empty() {
        return Err(AppError::Validation(missing));
    }
    // Uma versão nova do mesmo orçamento não gasta outra proposta do plano.
    if draft.version == 1 {
        billing::require_room(&mut tx, Resource::Proposals).await?;
    }

    let trace = Trace::of(&state.settings, &access.session.context)?;
    let replaced = repo::retire(&mut tx, budget_id).await?;
    if let Some((old, _)) = replaced {
        repo::add_event(&mut tx, old, ProposalEventKind::Superseded, &trace).await?;
    }
    let customer = customers::repo::tax_document(&mut tx, budget.customer.id).await?;
    let company = profile::company(&mut tx).await?;
    let texts = Texts::of(draft.version, &draft.data, Some(today));
    let document = document::build(&texts, &budget, customer.as_deref(), &company);
    let (link_id, token) = new_link(state)?;
    repo::send(&mut tx, id, &document, link_id, token.hash()).await?;
    repo::add_event(&mut tx, id, ProposalEventKind::Sent, &trace).await?;
    let mut changes = json!({
        "number": draft.number, "version": draft.version, "total": document.shown.total,
    });
    if let Some((_, version)) = replaced {
        changes["replaced"] = json!(version);
    }
    let context = &access.session.context;
    record(
        &mut tx,
        state,
        context,
        TenantAction::ProposalSent,
        id,
        changes,
    )
    .await?;
    tx.commit().await?;
    Ok(link_to(state, &token))
}

/// Tudo o que falta de uma vez, para a pessoa não descobrir um problema por tentativa.
fn missing_to_send(
    budget: &BudgetRow,
    valid_until: Option<Date>,
    today: Date,
    latest: Date,
) -> Vec<FieldError> {
    let items = budget.data.items.is_empty().then(|| {
        FieldError::new(
            "items",
            "required",
            "Adicione pelo menos um item ao orçamento.",
        )
    });
    let on = |code, message| Some(FieldError::new("valid_until", code, message));
    let date = match valid_until {
        None => on("required", "Diga até quando a proposta vale."),
        Some(date) if date < today => on("past", "A validade já passou."),
        Some(date) if date > latest => on("too_far", "Use uma data de até 1 ano."),
        Some(_) => None,
    };
    items.into_iter().chain(date).collect()
}

/// O link que já está com o cliente, refeito.
pub async fn read_link(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
) -> Result<ProposalLink, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let current = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if !has_usable_link(current.state) {
        return Err(AppError::ProposalClosed);
    }
    let link = repo::link(&mut tx, id)
        .await?
        .ok_or(AppError::Internal("proposta enviada sem link"))?;
    tx.commit().await?;
    let token = Token::derive(&state.settings.share_link_key, link.id)?;
    if token.hash().as_slice() != link.hash {
        return Err(AppError::LinkKeyChanged);
    }
    Ok(link_to(state, &token))
}

/// Link novo para o mesmo conteúdo. O antigo para de abrir na hora.
pub async fn replace_link(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
) -> Result<ProposalLink, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if !has_usable_link(current.state) {
        return Err(AppError::ProposalClosed);
    }
    let (link_id, token) = new_link(state)?;
    repo::replace_link(&mut tx, id, link_id, token.hash()).await?;
    let context = &access.session.context;
    let trace = Trace::of(&state.settings, context)?;
    repo::add_event(&mut tx, id, ProposalEventKind::LinkReplaced, &trace).await?;
    let changes = json!({ "number": current.number, "version": current.version });
    let action = TenantAction::ProposalLinkReplaced;
    record(&mut tx, state, context, action, id, changes).await?;
    tx.commit().await?;
    Ok(link_to(state, &token))
}

pub async fn cancel(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if !current.state.is_open() {
        return Err(AppError::ProposalClosed);
    }
    repo::cancel(&mut tx, id).await?;
    let context = &access.session.context;
    let trace = Trace::of(&state.settings, context)?;
    repo::add_event(&mut tx, id, ProposalEventKind::Canceled, &trace).await?;
    let changes = json!({ "number": current.number, "version": current.version });
    record(
        &mut tx,
        state,
        context,
        TenantAction::ProposalCanceled,
        id,
        changes,
    )
    .await?;
    tx.commit().await
}

/// O cliente respondeu por outro meio, e a empresa anota. Fica escrito que não foi pelo link.
pub async fn answer(
    state: &AppState,
    access: &Authorized<ProposalsWrite>,
    id: Uuid,
    answer: RegisterAnswer,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if !current.state.is_open() {
        return Err(AppError::ProposalClosed);
    }
    repo::answer(&mut tx, id, answer.decision, answer.note.as_deref()).await?;
    let context = &access.session.context;
    let trace = Trace::of(&state.settings, context)?;
    repo::add_event(&mut tx, id, answer.decision.into(), &trace).await?;
    let changes = json!({ "decision": answer.decision });
    record(
        &mut tx,
        state,
        context,
        TenantAction::ProposalAnswered,
        id,
        changes,
    )
    .await?;
    tx.commit().await
}

/// Respondida, o link continua mostrando a resposta. Vencida, ele só diz que venceu.
const fn has_usable_link(state: ProposalState) -> bool {
    state.is_open() || matches!(state, ProposalState::Approved | ProposalState::Rejected)
}

/// Sorteia de que o link é feito. O banco guarda isto e o hash do token, nunca o token.
fn new_link(state: &AppState) -> Result<(Uuid, Token), AppError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)
        .map_err(|_| AppError::Internal("gerador de números aleatórios indisponível"))?;
    let link_id = Uuid::from_bytes(bytes);
    Ok((
        link_id,
        Token::derive(&state.settings.share_link_key, link_id)?,
    ))
}

fn link_to(state: &AppState, token: &Token) -> ProposalLink {
    ProposalLink {
        url: format!("{}/p/{}", state.settings.app_origin, token.expose()),
    }
}

/// Lê a proposta como ficou e confirma a transação.
async fn finish(mut tx: TenantTx, id: Uuid) -> Result<ProposalDetails, AppError> {
    let details = details(&mut tx, id)
        .await?
        .ok_or(AppError::Internal("proposta recém-gravada sumiu"))?;
    tx.commit().await?;
    Ok(details)
}

/// Quem só lê usa uma foto única do banco, para o orçamento e a proposta serem do mesmo instante.
async fn details(tx: &mut TenantTx, id: Uuid) -> Result<Option<ProposalDetails>, AppError> {
    let Some(row) = repo::find(tx, id).await? else {
        return Ok(None);
    };
    let budget = budgets::repo::find(tx, row.budget_id)
        .await?
        .ok_or(AppError::Internal("proposta sem orçamento"))?;
    let document = match row.document {
        Some(sent) => sent,
        None => {
            let customer = customers::repo::tax_document(tx, budget.customer.id).await?;
            let company = profile::company(tx).await?;
            let texts = Texts::of(row.version, &row.data, None);
            document::build(&texts, &budget, customer.as_deref(), &company)
        }
    };
    let mut events = repo::events(tx, id).await?;
    if let (ProposalState::Expired, Some(at)) = (row.state, row.closed_at) {
        let expired = ProposalEvent {
            kind: ProposalEventKind::Expired,
            by: None,
            at,
        };
        // Nada acontece com uma proposta depois de vencida.
        events.insert(0, expired);
    }
    Ok(Some(ProposalDetails {
        id,
        budget_id: row.budget_id,
        number: row.number,
        version: row.version,
        state: row.state,
        customer: budget.customer,
        title: row.data.title,
        intro: row.data.intro,
        terms: row.data.terms,
        valid_until: row.data.valid_until,
        revision: row.revision,
        budget_revision: budget.revision,
        budget_archived: budget.archived,
        document: document.shown,
        live: repo::live(tx, row.budget_id, id).await?,
        sent_at: row.sent_at,
        first_viewed_at: row.first_viewed_at,
        last_viewed_at: row.last_viewed_at,
        closed_at: row.closed_at,
        answer: row.answer,
        events,
        created_at: row.created_at,
    }))
}

async fn record(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    id: Uuid,
    changes: Value,
) -> Result<(), AppError> {
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some((repo::ENTITY, id)),
        changes: Some(changes),
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
