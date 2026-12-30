//! Criação, edição e exclusão de orçamentos. Cada mudança e o registro dela na auditoria
//! acontecem juntos. A auditoria guarda os campos que mudaram e o total antes e depois. O que o
//! histórico mostra vai também para uma tabela dele, que dura mais do que a auditoria.
//!
//! As travas seguem sempre a mesma ordem: orçamento, cliente, itens do catálogo e, por último, o
//! contador. Assim dois pedidos nunca esperam um pelo outro.

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    calc::{self, CalcError, Discount, Line, Totals},
    dto::{
        BudgetData, BudgetDetails, BudgetQuery, BudgetRow, BudgetSummary, BudgetUpdate,
        HistoryAction, HistoryEvent, NewBudget, PreviewInput,
    },
    repo,
};
use crate::{
    app::AppState,
    modules::{
        catalog,
        customers::{self, CustomerRef},
        proposals::{
            self, BudgetProposal, ProposalState,
            document::{self, StoredDocument, Texts},
            sheet,
        },
        tenants::{
            TenantTx,
            access::{Authorized, BudgetsWrite, Member},
            logo, profile,
        },
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::{AppError, FieldError},
        pagination::{Page, PageQuery},
        rate_limit::PDF_USER,
        request::RequestContext,
    },
};

/// Orçamentos por empresa, contando os arquivados. Pedidos ao mesmo tempo podem passar disto por
/// pouco.
const MAX_BUDGETS: i64 = 20_000;

pub async fn list(
    state: &AppState,
    access: &Authorized<Member>,
    query: &BudgetQuery,
) -> Result<Page<BudgetSummary>, AppError> {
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
) -> Result<BudgetDetails, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    let row = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    let details = details(&mut tx, row).await?;
    tx.commit().await?;
    Ok(details)
}

/// O nome do arquivo e o PDF: o que foi aprovado ou, sem aprovação, o orçamento como está.
pub async fn export(
    state: &AppState,
    access: &Authorized<Member>,
    id: Uuid,
) -> Result<(String, Vec<u8>), AppError> {
    let person = access.session.user.id.to_string();
    state.limiter.hit(&PDF_USER, &person, "")?;
    let mut tx = access.snapshot(&state.db).await?;
    let row = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    let versions = proposals::repo::of_budget(&mut tx, id).await?;
    let document = match approved_document(&mut tx, &versions).await? {
        Some(approved) => approved,
        None => {
            let customer = customers::repo::tax_document(&mut tx, row.customer.id).await?;
            let company = profile::company(&mut tx).await?;
            // O que é da proposta não aparece nesta folha.
            let texts = Texts {
                version: 1,
                title: &row.data.title,
                intro: None,
                terms: None,
                valid_until: None,
                sent_on: None,
            };
            document::build(&texts, &row, customer.as_deref(), &company)
        }
    };
    let logo = logo::read(&mut tx).await?;
    // Devolve a conexão antes de gerar.
    tx.commit().await?;

    let bytes = state.pdf.render(sheet::budget(&document, logo)).await?;

    let mut tx = access.begin(&state.db).await?;
    let changes = json!({ "number": row.number });
    let context = &access.session.context;
    record(
        &mut tx,
        state,
        context,
        TenantAction::BudgetExported,
        id,
        Some(changes),
    )
    .await?;
    tx.commit().await?;
    Ok((sheet::budget_file(&document), bytes))
}

/// A mesma conta do salvamento, sem gravar nada.
pub fn preview(input: &PreviewInput) -> Result<Totals, AppError> {
    let (lines, discount) = input.exact()?;
    checked_totals(&lines, discount.as_ref())
}

pub async fn create(
    state: &AppState,
    access: &Authorized<BudgetsWrite>,
    input: NewBudget,
) -> Result<BudgetDetails, AppError> {
    let data = BudgetData::empty(input);
    let mut tx = access.begin(&state.db).await?;
    room_for_one(&mut tx).await?;
    if usable_customer(&mut tx, data.customer_id).await?.archived {
        return Err(archived_customer());
    }
    insert(tx, state, &access.session.context, &data, None).await
}

pub async fn update(
    state: &AppState,
    access: &Authorized<BudgetsWrite>,
    id: Uuid,
    update: BudgetUpdate,
) -> Result<BudgetDetails, AppError> {
    let data = BudgetData::try_from(update.budget)?;
    let totals = totals_of(&data)?;
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    // Um envio também prende o orçamento. Uma aprovação não, e pode chegar logo depois daqui: a
    // página passa a mostrar o aprovado, e o que esta edição gravar não aparece.
    let versions = proposals::repo::of_budget(&mut tx, id).await?;
    let has = |test: fn(ProposalState) -> bool| versions.iter().any(|v| test(v.state));
    if has(|state| state == ProposalState::Approved) {
        return Err(AppError::AlreadyApproved);
    }
    if current.revision != update.revision {
        return Err(AppError::Stale);
    }
    let fields = data.changed_from(&current.data);
    if !fields.is_empty() {
        // Continuar com o mesmo cliente vale até depois de ele ser arquivado.
        if data.customer_id != current.data.customer_id {
            if has(|state| state != ProposalState::Draft) {
                return Err(locked_customer());
            }
            if usable_customer(&mut tx, data.customer_id).await?.archived {
                return Err(archived_customer());
            }
        }
        if data.items != current.data.items {
            known_catalog_items(&mut tx, &data).await?;
            repo::replace_items(&mut tx, id, &data.items, &totals.lines).await?;
        }
        repo::update(&mut tx, id, current.number, &data, &totals).await?;
        let (from, to) = (current.totals.total, totals.total);
        let mut changes = json!({ "fields": fields });
        if from != to {
            changes["total"] = json!({ "from": from, "to": to });
        }
        record_history(
            &mut tx,
            state,
            &access.session.context,
            HistoryAction::Updated,
            id,
            Some(changes),
        )
        .await?;
    }
    finish(tx, id).await
}

/// Orçamento novo com o mesmo conteúdo: o aprovado, se há um, ou o atual. Os preços são os do
/// original, e não os de hoje no catálogo.
pub async fn duplicate(
    state: &AppState,
    access: &Authorized<BudgetsWrite>,
    id: Uuid,
) -> Result<BudgetDetails, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let original = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    room_for_one(&mut tx).await?;
    if usable_customer(&mut tx, original.data.customer_id)
        .await?
        .archived
    {
        return Err(AppError::CustomerArchived);
    }
    let versions = proposals::repo::of_budget(&mut tx, id).await?;
    let approved = approved_content(&mut tx, &versions, original.customer.id).await?;
    let mut copy = copy_of(approved.as_ref().map_or(&original.data, |(data, _)| data));
    // Os itens do orçamento existem no catálogo, porque ele os usa. Um que foi aprovado pode já
    // não existir: fica como se tivesse sido digitado. Os outros ficam presos antes do contador.
    let gone = missing_catalog_items(&mut tx, &copy).await?;
    for item in &mut copy.items {
        item.catalog_item_id = item.catalog_item_id.filter(|id| !gone.contains(id));
    }
    insert(
        tx,
        state,
        &access.session.context,
        &copy,
        Some(original.number),
    )
    .await
}

/// O que vai para um orçamento duplicado: tudo, menos a validade, que quase sempre já passou.
/// Parte de um conteúdo, e não de um orçamento: duplicar uma proposta aprovada copia o que foi
/// aprovado.
pub fn copy_of(content: &BudgetData) -> BudgetData {
    BudgetData {
        valid_until: None,
        ..content.clone()
    }
}

/// Arquivar o que já está arquivado não muda nem registra nada.
pub async fn set_archived(
    state: &AppState,
    access: &Authorized<BudgetsWrite>,
    id: Uuid,
    archived: bool,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.archived != archived {
        let versions = proposals::repo::of_budget(&mut tx, id).await?;
        if archived && versions.iter().any(|version| version.state.is_open()) {
            return Err(AppError::ProposalSent);
        }
        repo::set_archived(&mut tx, id, archived).await?;
        let action = if archived {
            HistoryAction::Archived
        } else {
            HistoryAction::Restored
        };
        let context = &access.session.context;
        record_history(&mut tx, state, context, action, id, None).await?;
    }
    tx.commit().await
}

pub async fn delete(
    state: &AppState,
    access: &Authorized<BudgetsWrite>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    // Quem cria uma proposta também prende o orçamento, então nenhuma nasce no meio disto.
    repo::delete(&mut tx, id).await.map_err(|error| {
        if error.violates(repo::PROPOSALS_KEY) {
            AppError::HasProposals
        } else {
            error
        }
    })?;
    let changes = json!({ "number": current.number, "total": current.totals.total });
    let context = &access.session.context;
    record(
        &mut tx,
        state,
        context,
        TenantAction::BudgetDeleted,
        id,
        Some(changes),
    )
    .await?;
    tx.commit().await
}

pub async fn history(
    state: &AppState,
    access: &Authorized<Member>,
    id: Uuid,
    page: PageQuery,
) -> Result<Page<HistoryEvent>, AppError> {
    let mut tx = access.snapshot(&state.db).await?;
    if !repo::exists(&mut tx, id).await? {
        return Err(AppError::NotFound);
    }
    let total = repo::count_events(&mut tx, id).await?;
    let page = page.within(total);
    let items = repo::history(&mut tx, id, page).await?;
    tx.commit().await?;
    Ok(Page::new(items, page, total))
}

async fn room_for_one(tx: &mut TenantTx) -> Result<(), AppError> {
    if repo::total(tx).await? >= MAX_BUDGETS {
        return Err(AppError::BudgetLimit);
    }
    Ok(())
}

/// Cliente da empresa, preso para não ser excluído enquanto o orçamento é gravado. A resposta é a
/// mesma para um que não existe e um de outra empresa.
async fn usable_customer(tx: &mut TenantTx, id: Uuid) -> Result<CustomerRef, AppError> {
    customers::repo::reference(tx, id).await?.ok_or_else(|| {
        AppError::Validation(vec![FieldError::new(
            "customer_id",
            "unknown",
            "Escolha um cliente da lista.",
        )])
    })
}

/// Uma proposta enviada diz o nome do cliente: outra versão não pode ser de outra pessoa.
fn locked_customer() -> AppError {
    AppError::Validation(vec![FieldError::new(
        "customer_id",
        "locked",
        "O cliente não muda depois do primeiro envio.",
    )])
}

fn archived_customer() -> AppError {
    AppError::Validation(vec![FieldError::new(
        "customer_id",
        "archived",
        "Este cliente está arquivado.",
    )])
}

/// Todo item copiado do catálogo ainda existe nele, arquivado ou não. O preço não é comparado: a
/// cópia pertence ao orçamento.
async fn known_catalog_items(tx: &mut TenantTx, data: &BudgetData) -> Result<(), AppError> {
    let missing = missing_catalog_items(tx, data).await?;
    if missing.is_empty() {
        return Ok(());
    }
    let errors = data
        .items
        .iter()
        .enumerate()
        .filter_map(|(position, item)| {
            let id = item.catalog_item_id?;
            missing.contains(&id).then(|| FieldError {
                field: format!("items.{position}.catalog_item_id").into(),
                code: "unknown".into(),
                message: "Este item não está mais no catálogo.".into(),
            })
        });
    Err(AppError::Validation(errors.collect()))
}

/// Itens do catálogo que este conteúdo usa e não existem mais. Os outros ficam presos até o fim da
/// transação.
async fn missing_catalog_items(
    tx: &mut TenantTx,
    data: &BudgetData,
) -> Result<Vec<Uuid>, AppError> {
    let mut wanted: Vec<Uuid> = data
        .items
        .iter()
        .filter_map(|item| item.catalog_item_id)
        .collect();
    wanted.sort_unstable();
    wanted.dedup();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    catalog::repo::missing(tx, &wanted).await
}

fn totals_of(data: &BudgetData) -> Result<Totals, AppError> {
    checked_totals(&data.lines(), data.discount.as_ref())
}

/// A conta, com cada erro no campo em que a pessoa o corrige.
fn checked_totals(lines: &[Line], discount: Option<&Discount>) -> Result<Totals, AppError> {
    let on = |field: String, code: &'static str, message: &'static str| FieldError {
        field: field.into(),
        code: code.into(),
        message: message.into(),
    };
    let too_large = "O valor passa de R$ 999.999.999.999,99.";
    let too_much = "O desconto é maior que o valor.";
    calc::totals(lines, discount).map_err(|errors| {
        let errors = errors.into_iter().map(|error| match error {
            CalcError::LineTooLarge(n) => on(format!("items.{n}"), "total_too_large", too_large),
            CalcError::LineDiscount(n) => on(
                format!("items.{n}.discount"),
                "discount_too_large",
                too_much,
            ),
            CalcError::Discount => on("discount".into(), "discount_too_large", too_much),
            CalcError::TooLarge => on("total".into(), "total_too_large", too_large),
        });
        AppError::Validation(errors.collect())
    })
}

async fn insert(
    mut tx: TenantTx,
    state: &AppState,
    context: &RequestContext,
    data: &BudgetData,
    copied_from: Option<i32>,
) -> Result<BudgetDetails, AppError> {
    let totals = totals_of(data)?;
    let number = repo::next_number(&mut tx).await?;
    let id = repo::insert(&mut tx, number, data, &totals).await?;
    let mut changes = json!({ "number": number });
    if let Some(original) = copied_from {
        changes["copied_from"] = json!(original);
        changes["total"] = json!(totals.total);
    }
    let action = HistoryAction::Created;
    record_history(&mut tx, state, context, action, id, Some(changes)).await?;
    finish(tx, id).await
}

/// O orçamento com as propostas dele. Depois de uma aprovação, o conteúdo é o que foi aprovado,
/// mesmo que o orçamento tenha mudado entre o envio e a resposta.
async fn details(tx: &mut TenantTx, mut row: BudgetRow) -> Result<BudgetDetails, AppError> {
    let versions = proposals::repo::of_budget(tx, row.id).await?;
    if let Some((data, totals)) = approved_content(tx, &versions, row.customer.id).await? {
        (row.data, row.totals) = (data, totals);
    }
    Ok(BudgetDetails::new(row, versions))
}

/// O conteúdo da proposta aprovada, se há uma.
async fn approved_content(
    tx: &mut TenantTx,
    versions: &[BudgetProposal],
    customer_id: Uuid,
) -> Result<Option<(BudgetData, Totals)>, AppError> {
    let document = approved_document(tx, versions).await?;
    Ok(document.map(|document| document.into_content(customer_id)))
}

/// A proposta aprovada como foi enviada, se há uma.
async fn approved_document(
    tx: &mut TenantTx,
    versions: &[BudgetProposal],
) -> Result<Option<StoredDocument>, AppError> {
    let approved = versions
        .iter()
        .find(|version| version.state == ProposalState::Approved);
    let Some(approved) = approved else {
        return Ok(None);
    };
    proposals::repo::document(tx, approved.id).await.map(Some)
}

/// Lê o orçamento como ficou e confirma a transação.
async fn finish(mut tx: TenantTx, id: Uuid) -> Result<BudgetDetails, AppError> {
    let row = repo::find(&mut tx, id)
        .await?
        .ok_or(AppError::Internal("orçamento recém-gravado sumiu"))?;
    let details = details(&mut tx, row).await?;
    tx.commit().await?;
    Ok(details)
}

/// O que aparece no histórico do orçamento fica nele e na auditoria.
async fn record_history(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: HistoryAction,
    id: Uuid,
    changes: Option<Value>,
) -> Result<(), AppError> {
    repo::add_event(tx, id, action, changes.as_ref()).await?;
    record(tx, state, context, action.event(), id, changes).await
}

async fn record(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    id: Uuid,
    changes: Option<Value>,
) -> Result<(), AppError> {
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some((repo::ENTITY, id)),
        changes,
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
