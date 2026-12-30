use axum::{
    Json,
    body::Bytes,
    extract::{State, rejection::BytesRejection},
    http::{StatusCode, header},
    response::IntoResponse,
};
use serde_json::json;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    access::{Authorized, Member, TenantUpdate},
    dto::{TenantDetails, TenantNameRequest, TenantSummary},
    logo,
    profile::{self, TenantProfile},
    repo, service,
};
use crate::{
    app::AppState,
    modules::auth::{access::CurrentSession, session},
    shared::{
        audit::{self, AuditEvent, TenantAction},
        error::{AppError, Problem},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_tenant))
        .routes(routes!(open_tenant, rename_tenant))
        .routes(routes!(read_profile, save_profile))
        .routes(routes!(read_logo, save_logo, remove_logo))
}

/// Cria uma empresa, com a pessoa como Dono. A sessão recebe um cookie novo.
#[utoipa::path(
    post,
    path = "/v1/tenants",
    tag = "tenants",
    extensions(("x-access" = json!("session"))),
    request_body = TenantNameRequest,
    responses(
        (status = 201, description = "Empresa criada", body = TenantSummary, headers(("Set-Cookie" = String, description = "Cookie da sessão, com o token trocado"))),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Já é Dono de 5 empresas", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Nome recusado", body = Problem, content_type = "application/problem+json")
    )
)]
async fn create_tenant(
    State(state): State<AppState>,
    current: CurrentSession,
    ValidatedJson(input): ValidatedJson<TenantNameRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (tenant, token) = service::create(&state, &current, input.name).await?;
    let cookie = session::cookie(&token)?;
    Ok((
        StatusCode::CREATED,
        [(header::SET_COOKIE, cookie)],
        Json(tenant),
    ))
}

/// Abre a empresa, que passa a ser a última usada pela pessoa.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}",
    tag = "tenants",
    extensions(("x-access" = json!("member"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 200, description = "Empresa, função e permissões da pessoa", body = TenantDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn open_tenant(
    State(state): State<AppState>,
    access: Authorized<Member>,
) -> Result<Json<TenantDetails>, AppError> {
    let mut tx = access.begin(&state.db).await?;
    repo::remember(&mut tx).await?;
    let logo_updated_at = logo::updated_at(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(TenantDetails::new(access.membership, logo_updated_at)))
}

/// Muda o nome. O endereço continua o mesmo.
#[utoipa::path(
    patch,
    path = "/v1/t/{slug}",
    tag = "tenants",
    extensions(("x-access" = json!("tenant.update"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = TenantNameRequest,
    responses(
        (status = 200, description = "Nome alterado", body = TenantDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Nome recusado", body = Problem, content_type = "application/problem+json")
    )
)]
async fn rename_tenant(
    State(state): State<AppState>,
    access: Authorized<TenantUpdate>,
    ValidatedJson(input): ValidatedJson<TenantNameRequest>,
) -> Result<Json<TenantDetails>, AppError> {
    let mut tx = access.begin(&state.db).await?;
    if let Some(previous) = repo::rename(&mut tx, &input.name).await? {
        let event = AuditEvent {
            action: TenantAction::TenantUpdated.into(),
            actor: Some(tx.user_id()),
            entity: Some(("tenant", tx.tenant_id())),
            changes: Some(json!({ "name": { "from": previous, "to": input.name } })),
        };
        audit::record(tx.conn(), &state.settings, &access.session.context, event).await?;
    }
    let logo_updated_at = logo::updated_at(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(TenantDetails {
        name: input.name,
        ..TenantDetails::new(access.membership, logo_updated_at)
    }))
}

/// Dados da empresa que aparecem nas propostas.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/profile",
    tag = "tenants",
    extensions(("x-access" = json!("member"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 200, description = "Dados da empresa", body = TenantProfile),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_profile(
    State(state): State<AppState>,
    access: Authorized<Member>,
) -> Result<Json<TenantProfile>, AppError> {
    let mut tx = access.begin(&state.db).await?;
    Ok(Json(profile::read(&mut tx).await?))
}

/// Troca os dados da empresa. As propostas já enviadas continuam como foram.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/profile",
    tag = "tenants",
    extensions(("x-access" = json!("tenant.update"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = TenantProfile,
    responses(
        (status = 200, description = "Dados gravados", body = TenantProfile),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Campo recusado", body = Problem, content_type = "application/problem+json")
    )
)]
async fn save_profile(
    State(state): State<AppState>,
    access: Authorized<TenantUpdate>,
    ValidatedJson(profile): ValidatedJson<TenantProfile>,
) -> Result<Json<TenantProfile>, AppError> {
    profile::save(&state, &access, &profile).await?;
    Ok(Json(profile))
}

/// Logo da empresa, como aparece nas propostas.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/logo",
    tag = "tenants",
    extensions(("x-access" = json!("member"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 200, description = "A logo", body = logo::ImageFile, content_type = "image/png"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa sem logo, inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_logo(
    State(state): State<AppState>,
    access: Authorized<Member>,
) -> Result<impl IntoResponse, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let image = logo::read(&mut tx).await?.ok_or(AppError::NotFound)?;
    Ok(([(header::CONTENT_TYPE, logo::CONTENT_TYPE)], image))
}

/// Troca a logo, também nas propostas já enviadas. O corpo é a imagem: PNG ou JPEG de até 1 MB e
/// 4.000 × 4.000 pixels.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/logo",
    tag = "tenants",
    extensions(("x-access" = json!("tenant.update"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body(content = logo::ImageFile, content_type = "application/octet-stream"),
    responses(
        (status = 204, description = "Logo trocada"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 413, description = "Mais de 1 MB", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Imagem recusada", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Trocas demais na última hora", body = Problem, content_type = "application/problem+json")
    )
)]
async fn save_logo(
    State(state): State<AppState>,
    access: Authorized<TenantUpdate>,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, AppError> {
    let bytes = body.map_err(|rejection| match rejection.status() {
        StatusCode::PAYLOAD_TOO_LARGE => AppError::PayloadTooLarge,
        _ => AppError::InvalidBody,
    })?;
    logo::save(&state, &access, bytes).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove a logo, também das propostas já enviadas.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/logo",
    tag = "tenants",
    extensions(("x-access" = json!("tenant.update"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 204, description = "Empresa sem logo"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn remove_logo(
    State(state): State<AppState>,
    access: Authorized<TenantUpdate>,
) -> Result<StatusCode, AppError> {
    logo::remove(&state, &access).await?;
    Ok(StatusCode::NO_CONTENT)
}
