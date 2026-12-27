use axum::{
    Json,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
};
use serde_json::json;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    access::{Authorized, Member, TenantUpdate},
    dto::{TenantDetails, TenantNameRequest, TenantSummary},
    profile::{self, TenantProfile},
    repo, service,
};
use crate::{
    app::AppState,
    modules::auth::{access::CurrentSession, session},
    shared::{
        audit::{self, AuditEvent},
        error::{AppError, Problem},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_tenant))
        .routes(routes!(open_tenant, rename_tenant))
        .routes(routes!(read_profile, save_profile))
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
    tx.commit().await?;
    Ok(Json(access.membership.into()))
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
            action: "tenant.updated",
            actor: Some(tx.user_id()),
            entity: Some(("tenant", tx.tenant_id())),
            changes: Some(json!({ "name": { "from": previous, "to": input.name } })),
        };
        audit::record(tx.conn(), &state.settings, &access.session.context, event).await?;
    }
    tx.commit().await?;
    Ok(Json(TenantDetails {
        name: input.name,
        ..access.membership.into()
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
