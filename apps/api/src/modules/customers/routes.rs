use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    contacts,
    dto::{
        Contact, ContactInput, CustomerDetails, CustomerInput, CustomerKind, CustomerSummary,
        CustomerUpdate,
    },
    service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, CustomersWrite, Member},
    shared::{
        error::{AppError, Problem},
        pagination::{ListQuery, Page, PageQuery},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_customers, create_customer))
        .routes(routes!(read_customer, update_customer, delete_customer))
        .routes(routes!(archive_customer))
        .routes(routes!(restore_customer))
        .routes(routes!(add_contact))
        .routes(routes!(update_contact, remove_contact))
}

/// Endereço da empresa e identificador do cliente. Um identificador malformado não existe.
type RecordPath = Result<Path<(String, Uuid)>, PathRejection>;

fn record_id(path: RecordPath) -> Result<Uuid, AppError> {
    path.map(|Path((_, id))| id).map_err(|_| AppError::NotFound)
}

type ContactPath = Result<Path<(String, Uuid, Uuid)>, PathRejection>;

fn contact_ids(path: ContactPath) -> Result<(Uuid, Uuid), AppError> {
    path.map(|Path((_, customer, contact))| (customer, contact))
        .map_err(|_| AppError::NotFound)
}

/// Lista em ordem alfabética, com busca e filtros.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/customers",
    tag = "customers",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("q" = Option<String>, Query, description = "Parte do nome, documento, e-mail ou telefone", max_length = 120),
        ("kind" = Option<CustomerKind>, Query, description = "Só pessoas ou só empresas"),
        ("archived" = Option<bool>, Query, description = "Só os arquivados. Sem isto, só os ativos"),
        PageQuery
    ),
    responses(
        (status = 200, description = "Página de 25", body = Page<CustomerSummary>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Busca, filtro ou página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_customers(
    State(state): State<AppState>,
    access: Authorized<Member>,
    query: ListQuery<CustomerKind>,
) -> Result<Json<Page<CustomerSummary>>, AppError> {
    service::list(&state, &access, &query).await.map(Json)
}

/// Cadastra um cliente.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/customers",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = CustomerInput,
    responses(
        (status = 201, description = "Cliente cadastrado", body = CustomerDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Outro cliente já usa o documento (`duplicate`, com `existing`), a empresa chegou ao limite do plano (`plan-limit`, com `limit`) ou já tem 10.000 clientes, contando os arquivados (`customer-limit`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn create_customer(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    ValidatedJson(input): ValidatedJson<CustomerInput>,
) -> Result<(StatusCode, Json<CustomerDetails>), AppError> {
    let created = service::create(&state, &access, &input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Um cliente, com todos os dados.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/customers/{id}",
    tag = "customers",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente")
    ),
    responses(
        (status = 200, description = "Dados do cliente", body = CustomerDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou cliente inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_customer(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
) -> Result<Json<CustomerDetails>, AppError> {
    service::read(&state, &access, record_id(path)?)
        .await
        .map(Json)
}

/// Substitui os dados do cliente. Precisa da `revision` atual, para não apagar a edição de outra
/// pessoa.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/customers/{id}",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente")
    ),
    request_body = CustomerUpdate,
    responses(
        (status = 200, description = "Cliente como ficou", body = CustomerDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou cliente inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Já mudou desde a `revision` enviada (`stale`), ou outro cliente já usa o documento (`duplicate`, com `existing`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn update_customer(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<CustomerUpdate>,
) -> Result<Json<CustomerDetails>, AppError> {
    service::update(&state, &access, record_id(path)?, &input)
        .await
        .map(Json)
}

/// Tira o cliente das listas, sem apagar nada. Pode ser desfeito.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/customers/{id}/archive",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente")
    ),
    responses(
        (status = 204, description = "Arquivado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou cliente inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn archive_customer(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::set_archived(&state, &access, record_id(path)?, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Traz o cliente de volta às listas.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/customers/{id}/restore",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente")
    ),
    responses(
        (status = 204, description = "Desarquivado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou cliente inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A empresa chegou ao limite do plano (`plan-limit`, com `limit`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn restore_customer(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::set_archived(&state, &access, record_id(path)?, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Exclui o cliente e os contatos dele. Não tem volta. Quem já está num orçamento só pode ser
/// arquivado.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/customers/{id}",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente")
    ),
    responses(
        (status = 204, description = "Excluído"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou cliente inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O cliente está em algum orçamento (`in-use`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn delete_customer(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::delete(&state, &access, record_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Acrescenta um contato ao cliente.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/customers/{id}/contacts",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente")
    ),
    request_body = ContactInput,
    responses(
        (status = 201, description = "Contato cadastrado", body = Contact),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou cliente inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O cliente já tem 10 contatos", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn add_contact(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<ContactInput>,
) -> Result<(StatusCode, Json<Contact>), AppError> {
    let added = contacts::add(&state, &access, record_id(path)?, input).await?;
    Ok((StatusCode::CREATED, Json(added)))
}

/// Substitui os dados de um contato.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/customers/{id}/contacts/{contact_id}",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente"),
        ("contact_id" = Uuid, Path, description = "Identificador do contato")
    ),
    request_body = ContactInput,
    responses(
        (status = 200, description = "Contato como ficou", body = Contact),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa, cliente ou contato inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn update_contact(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: ContactPath,
    ValidatedJson(input): ValidatedJson<ContactInput>,
) -> Result<Json<Contact>, AppError> {
    contacts::update(&state, &access, contact_ids(path)?, input)
        .await
        .map(Json)
}

/// Remove um contato.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/customers/{id}/contacts/{contact_id}",
    tag = "customers",
    extensions(("x-access" = json!("customers.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do cliente"),
        ("contact_id" = Uuid, Path, description = "Identificador do contato")
    ),
    responses(
        (status = 204, description = "Contato removido"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa, cliente ou contato inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn remove_contact(
    State(state): State<AppState>,
    access: Authorized<CustomersWrite>,
    path: ContactPath,
) -> Result<StatusCode, AppError> {
    contacts::remove(&state, &access, contact_ids(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
