//! Cadastro, edição e exclusão de itens do catálogo. Cada mudança e o registro dela na auditoria
//! acontecem juntos. De um preço que mudou, a auditoria guarda o antes e o depois.

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    dto::{CatalogItem, CatalogItemData, CatalogItemInput, CatalogItemUpdate, CatalogKind},
    repo,
};
use crate::{
    app::AppState,
    modules::tenants::{
        TenantTx,
        access::{Authorized, CatalogWrite, Member},
    },
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::{AppError, FieldError},
        pagination::{ListQuery, Page},
        request::RequestContext,
    },
};

/// Itens por empresa, contando os arquivados. Pedidos ao mesmo tempo podem passar disto por pouco.
const MAX_ITEMS: i64 = 5_000;

pub async fn list(
    state: &AppState,
    access: &Authorized<Member>,
    query: &ListQuery<CatalogKind>,
) -> Result<Page<CatalogItem>, AppError> {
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
) -> Result<CatalogItem, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let item = repo::find(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    tx.commit().await?;
    Ok(item)
}

pub async fn create(
    state: &AppState,
    access: &Authorized<CatalogWrite>,
    input: &CatalogItemInput,
) -> Result<CatalogItem, AppError> {
    let data = CatalogItemData::try_from(input.clone())?;
    let mut tx = access.begin(&state.db).await?;
    if repo::total(&mut tx).await? >= MAX_ITEMS {
        return Err(AppError::CatalogLimit);
    }
    let id = match repo::insert(&mut tx, &data).await {
        Err(error) if error.violates(repo::CODE_INDEX) => {
            drop(tx);
            return Err(duplicate(state, access, &data).await);
        }
        done => done?,
    };
    let changes = json!({ "fields": data.filled() });
    record(
        &mut tx,
        state,
        &access.session.context,
        TenantAction::CatalogCreated,
        id,
        Some(changes),
    )
    .await?;
    finish(tx, id).await
}

pub async fn update(
    state: &AppState,
    access: &Authorized<CatalogWrite>,
    id: Uuid,
    update: &CatalogItemUpdate,
) -> Result<CatalogItem, AppError> {
    let data = CatalogItemData::try_from(update.item.clone())?;
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.revision != update.revision {
        return Err(AppError::Stale);
    }
    let fields = data.changed_from(&current.data);
    if !fields.is_empty() {
        match repo::update(&mut tx, id, &data).await {
            Err(error) if error.violates(repo::CODE_INDEX) => {
                drop(tx);
                return Err(duplicate(state, access, &data).await);
            }
            done => done?,
        }
        let (from, to) = (current.data.unit_price, data.unit_price);
        let mut changes = json!({ "fields": fields });
        if from != to {
            changes["unit_price"] = json!({ "from": from, "to": to });
        }
        record(
            &mut tx,
            state,
            &access.session.context,
            TenantAction::CatalogUpdated,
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
    access: &Authorized<CatalogWrite>,
    id: Uuid,
    archived: bool,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.archived != archived {
        repo::set_archived(&mut tx, id, archived).await?;
        let action = if archived {
            TenantAction::CatalogArchived
        } else {
            TenantAction::CatalogRestored
        };
        record(&mut tx, state, &access.session.context, action, id, None).await?;
    }
    tx.commit().await
}

pub async fn delete(
    state: &AppState,
    access: &Authorized<CatalogWrite>,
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
        TenantAction::CatalogDeleted,
        id,
        None,
    )
    .await?;
    tx.commit().await
}

/// Código que outro item já usa. A transação da tentativa foi desfeita pelo banco, então a procura
/// usa outra. O outro item pode ter sido excluído nesse meio-tempo.
async fn duplicate(
    state: &AppState,
    access: &Authorized<CatalogWrite>,
    data: &CatalogItemData,
) -> AppError {
    let search = async {
        let mut tx = access.begin(&state.db).await?;
        let existing = match &data.code {
            Some(code) => repo::by_code(&mut tx, code).await?,
            None => None,
        };
        tx.commit().await?;
        Ok(existing)
    };
    match search.await {
        Ok(existing) => AppError::Duplicate {
            field: FieldError::new("code", "duplicate", "Outro item já usa este código."),
            existing,
        },
        Err(error) => error,
    }
}

/// Lê o item como ficou e confirma a transação.
async fn finish(mut tx: TenantTx, id: Uuid) -> Result<CatalogItem, AppError> {
    let item = repo::find(&mut tx, id)
        .await?
        .ok_or(AppError::Internal("item recém-gravado sumiu"))?;
    tx.commit().await?;
    Ok(item)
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
        entity: Some(("catalog_item", id)),
        changes,
    };
    audit::record(tx.conn(), &state.settings, context, event).await
}
