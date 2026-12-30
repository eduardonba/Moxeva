//! Contatos de um cliente. Toda mudança prende o cliente antes: assim a contagem é exata, e
//! ninguém grava um contato num cliente que está sendo excluído.

use serde_json::json;
use uuid::Uuid;

use super::{
    dto::{Contact, ContactInput},
    repo,
    service::record,
};
use crate::{
    app::AppState,
    modules::tenants::{
        TenantTx,
        access::{Authorized, CustomersWrite},
    },
    shared::{audit::TenantAction, error::AppError},
};

const MAX_CONTACTS: usize = 10;

/// Prende o cliente e traz os contatos dele.
async fn lock(tx: &mut TenantTx, customer_id: Uuid) -> Result<Vec<Contact>, AppError> {
    repo::lock(tx, customer_id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::contacts(tx, customer_id).await
}

pub async fn add(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    customer_id: Uuid,
    input: ContactInput,
) -> Result<Contact, AppError> {
    let mut tx = access.begin(&state.db).await?;
    if lock(&mut tx, customer_id).await?.len() >= MAX_CONTACTS {
        return Err(AppError::ContactLimit);
    }
    let id = repo::insert_contact(&mut tx, customer_id, &input).await?;
    let changes = json!({ "contact": id, "fields": input.filled() });
    let context = &access.session.context;
    let action = TenantAction::ContactAdded;
    record(&mut tx, state, context, action, customer_id, Some(changes)).await?;
    tx.commit().await?;
    Ok(Contact { id, data: input })
}

pub async fn update(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    (customer_id, id): (Uuid, Uuid),
    input: ContactInput,
) -> Result<Contact, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let contacts = lock(&mut tx, customer_id).await?;
    let current = contacts
        .into_iter()
        .find(|contact| contact.id == id)
        .ok_or(AppError::NotFound)?;
    let fields = input.changed_from(&current.data);
    if !fields.is_empty() {
        repo::update_contact(&mut tx, customer_id, id, &input).await?;
        let changes = json!({ "contact": id, "fields": fields });
        let context = &access.session.context;
        let action = TenantAction::ContactUpdated;
        record(&mut tx, state, context, action, customer_id, Some(changes)).await?;
    }
    tx.commit().await?;
    Ok(Contact { id, data: input })
}

pub async fn remove(
    state: &AppState,
    access: &Authorized<CustomersWrite>,
    (customer_id, id): (Uuid, Uuid),
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    lock(&mut tx, customer_id).await?;
    if !repo::delete_contact(&mut tx, customer_id, id).await? {
        return Err(AppError::NotFound);
    }
    let changes = json!({ "contact": id });
    let context = &access.session.context;
    let action = TenantAction::ContactRemoved;
    record(&mut tx, state, context, action, customer_id, Some(changes)).await?;
    tx.commit().await
}
