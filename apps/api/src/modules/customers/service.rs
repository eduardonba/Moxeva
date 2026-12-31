//! Cadastro, edição e exclusão de clientes. Cada mudança e o registro dela na auditoria acontecem
//! juntos. Da auditoria constam os campos que mudaram, nunca os valores.

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    dto::{CustomerDetails, CustomerInput, CustomerKind, CustomerSummary, CustomerUpdate},
    repo::{self, CustomerRow},
};
use crate::{
    app::AppState,
    modules::{
        billing,
        tenants::{
            TenantTx,
            access::{Authorized, CustomersWrite, Member},
        },
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::{AppError, FieldError, Resource},
        pagination::{ListQuery, Page},
        request::RequestContext,
    },
};

/// Clientes por empresa em qualquer plano, contando os arquivados.
const MAX_CUSTOMERS: i64 = 10_000;

pub async fn list(
    state: &AppState,
    access: &Authorized<Member>,
    query: &ListQuery<CustomerKind>,
) -> Result<Page<CustomerSummary>, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let total = repo::count(&mut tx, query).await?;
    let page = query.page.within(total);
    let items = repo::list(&mut tx, query, page).await?;
    tx.commit().await?;
    Ok(Page::new(items, page, total))
}

pub async fn read(
    state: &AppState,
    access: &Authorized<Member>,
    id: Uuid,
) -> Result<CustomerDetails, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let row = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    let details = details(&mut tx, row).await?;
    tx.commit().await?;
    Ok(details)
}

pub async fn create(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    input: &CustomerInput,
) -> Result<CustomerDetails, AppError> {
    let mut tx = access.begin(&state.db).await?;
    // Prende a assinatura, e por isso vem antes. Mas o teto fala primeiro: contra ele, trocar de
    // plano não ajuda.
    let room = match billing::require_room(&mut tx, Resource::Customers).await {
        Err(error) if !matches!(error, AppError::PlanLimit(_)) => return Err(error),
        room => room,
    };
    if repo::total(&mut tx).await? >= MAX_CUSTOMERS {
        return Err(AppError::CustomerLimit);
    }
    room?;
    let id = match repo::insert(&mut tx, input).await {
        Err(error) if error.violates(repo::DOCUMENT_INDEX) => {
            drop(tx);
            return Err(duplicate(state, access, input).await);
        }
        done => done?,
    };
    let changes = json!({ "fields": input.filled() });
    record(
        &mut tx,
        state,
        &access.session.context,
        TenantAction::CustomerCreated,
        id,
        Some(changes),
    )
    .await?;
    finish(tx, id).await
}

pub async fn update(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    id: Uuid,
    update: &CustomerUpdate,
) -> Result<CustomerDetails, AppError> {
    let input = &update.customer;
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.revision != update.revision {
        return Err(AppError::Stale);
    }
    let fields = input.changed_from(&current.data);
    if !fields.is_empty() {
        match repo::update(&mut tx, id, input).await {
            Err(error) if error.violates(repo::DOCUMENT_INDEX) => {
                drop(tx);
                return Err(duplicate(state, access, input).await);
            }
            done => done?,
        }
        let changes = json!({ "fields": fields });
        record(
            &mut tx,
            state,
            &access.session.context,
            TenantAction::CustomerUpdated,
            id,
            Some(changes),
        )
        .await?;
    }
    finish(tx, id).await
}

/// Arquivar o que já está arquivado não muda nem registra nada.
pub async fn set_archived(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    id: Uuid,
    archived: bool,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.archived != archived {
        if !archived {
            billing::require_room(&mut tx, Resource::Customers).await?;
        }
        repo::set_archived(&mut tx, id, archived).await?;
        let action = if archived {
            TenantAction::CustomerArchived
        } else {
            TenantAction::CustomerRestored
        };
        record(&mut tx, state, &access.session.context, action, id, None).await?;
    }
    tx.commit().await
}

pub async fn delete(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let deleted = repo::delete(&mut tx, id).await.map_err(|error| {
        if error.violates(repo::BUDGET_KEY) {
            AppError::InUse
        } else {
            error
        }
    })?;
    if !deleted {
        return Err(AppError::NotFound);
    }
    record(
        &mut tx,
        state,
        &access.session.context,
        TenantAction::CustomerDeleted,
        id,
        None,
    )
    .await?;
    tx.commit().await
}

/// Documento que outro cliente já usa. A transação da tentativa foi desfeita pelo banco, então a
/// procura usa outra. O outro cliente pode ter sido excluído nesse meio-tempo.
async fn duplicate(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    input: &CustomerInput,
) -> AppError {
    let search = async {
        let mut tx = access.begin(&state.db).await?;
        let existing = match &input.document {
            Some(document) => repo::by_document(&mut tx, document).await?,
            None => None,
        };
        tx.commit().await?;
        Ok(existing)
    };
    match search.await {
        Ok(existing) => AppError::Duplicate {
            field: FieldError::new(
                "document",
                "duplicate",
                "Outro cliente já usa este documento.",
            ),
            existing,
        },
        Err(error) => error,
    }
}

/// Lê o cliente como ficou e confirma a transação.
async fn finish(mut tx: TenantTx, id: Uuid) -> Result<CustomerDetails, AppError> {
    let row = repo::find(&mut tx, id)
        .await?
        .ok_or(AppError::Internal("cliente recém-gravado sumiu"))?;
    let details = details(&mut tx, row).await?;
    tx.commit().await?;
    Ok(details)
}

async fn details(tx: &mut TenantTx, row: CustomerRow) -> Result<CustomerDetails, AppError> {
    Ok(CustomerDetails {
        contacts: repo::contacts(tx, row.id).await?,
        id: row.id,
        data: row.data,
        revision: row.revision,
        archived: row.archived,
        in_use: row.in_use,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

/// Os contatos também são registrados no cliente, para o histórico dele contar tudo.
pub(super) async fn record(
    tx: &mut TenantTx,
    state: &AppState,
    context: &RequestContext,
    action: TenantAction,
    customer_id: Uuid,
    changes: Option<Value>,
) -> Result<(), AppError> {
    let event = AuditEvent {
        action: action.into(),
        actor: Some(tx.user_id()),
        entity: Some(("customer", customer_id)),
        changes,
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
