use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    dto::{CatalogItem, CatalogItemInput, CatalogItemUpdate, CatalogKind},
    service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, CatalogWrite, Member},
    shared::{
        error::{AppError, Problem},
        pagination::{ListQuery, Page, PageQuery},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_catalog_items, create_catalog_item))
        .routes(routes!(
            read_catalog_item,
            update_catalog_item,
            delete_catalog_item
        ))
        .routes(routes!(archive_catalog_item))
        .routes(routes!(restore_catalog_item))
}

/// Endereço da empresa e identificador do item. Um identificador malformado não existe.
type RecordPath = Result<Path<(String, Uuid)>, PathRejection>;

fn record_id(path: RecordPath) -> Result<Uuid, AppError> {
    path.map(|Path((_, id))| id).map_err(|_| AppError::NotFound)
}

/// Lista em ordem alfabética, com busca e filtros.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/catalog",
    tag = "catalog",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("q" = Option<String>, Query, description = "Parte do nome ou do código", max_length = 120),
        ("kind" = Option<CatalogKind>, Query, description = "Só produtos ou só serviços"),
        ("archived" = Option<bool>, Query, description = "Só os arquivados. Sem isto, só os ativos"),
        PageQuery
    ),
    responses(
        (status = 200, description = "Página de 25", body = Page<CatalogItem>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Busca, filtro ou página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_catalog_items(
    State(state): State<AppState>,
    access: Authorized<Member>,
    query: ListQuery<CatalogKind>,
) -> Result<Json<Page<CatalogItem>>, AppError> {
    service::list(&state, &access, &query).await.map(Json)
}

/// Cadastra um item.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/catalog",
    tag = "catalog",
    extensions(("x-access" = json!("catalog.write"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = CatalogItemInput,
    responses(
        (status = 201, description = "Item cadastrado", body = CatalogItem),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Outro item já usa o código (`duplicate`, com `existing`), ou a empresa já tem 5.000 itens", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn create_catalog_item(
    State(state): State<AppState>,
    access: Authorized<CatalogWrite>,
    ValidatedJson(input): ValidatedJson<CatalogItemInput>,
) -> Result<(StatusCode, Json<CatalogItem>), AppError> {
    let created = service::create(&state, &access, &input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Um item, com todos os dados.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/catalog/{id}",
    tag = "catalog",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do item")
    ),
    responses(
        (status = 200, description = "Dados do item", body = CatalogItem),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou item inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_catalog_item(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
) -> Result<Json<CatalogItem>, AppError> {
    service::read(&state, &access, record_id(path)?)
        .await
        .map(Json)
}

/// Substitui os dados do item. Precisa da `revision` atual, para não apagar a edição de outra
/// pessoa.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/catalog/{id}",
    tag = "catalog",
    extensions(("x-access" = json!("catalog.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do item")
    ),
    request_body = CatalogItemUpdate,
    responses(
        (status = 200, description = "Item como ficou", body = CatalogItem),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou item inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Já mudou desde a `revision` enviada (`stale`), ou outro item já usa o código (`duplicate`, com `existing`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn update_catalog_item(
    State(state): State<AppState>,
    access: Authorized<CatalogWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<CatalogItemUpdate>,
) -> Result<Json<CatalogItem>, AppError> {
    service::update(&state, &access, record_id(path)?, &input)
        .await
        .map(Json)
}

/// Tira o item das listas, sem apagar nada. Pode ser desfeito.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/catalog/{id}/archive",
    tag = "catalog",
    extensions(("x-access" = json!("catalog.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do item")
    ),
    responses(
        (status = 204, description = "Arquivado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou item inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn archive_catalog_item(
    State(state): State<AppState>,
    access: Authorized<CatalogWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::set_archived(&state, &access, record_id(path)?, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Traz o item de volta às listas.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/catalog/{id}/restore",
    tag = "catalog",
    extensions(("x-access" = json!("catalog.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do item")
    ),
    responses(
        (status = 204, description = "Desarquivado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou item inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn restore_catalog_item(
    State(state): State<AppState>,
    access: Authorized<CatalogWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::set_archived(&state, &access, record_id(path)?, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Exclui o item. Não tem volta. O que já está num orçamento só pode ser arquivado.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/catalog/{id}",
    tag = "catalog",
    extensions(("x-access" = json!("catalog.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do item")
    ),
    responses(
        (status = 204, description = "Excluído"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou item inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O item está em algum orçamento (`in-use`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn delete_catalog_item(
    State(state): State<AppState>,
    access: Authorized<CatalogWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::delete(&state, &access, record_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
