use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
    routing::any,
};
use utoipa_axum::{
    router::{OpenApiRouter, UtoipaMethodRouter},
    routes,
};

use super::{
    access::{Administrator, PlatformAdmin},
    dto::{
        AdminPasswordRequest, AdminSession, PlatformAuditEntry, PlatformTenant, SuspensionRequest,
        TenantState, TenantsQuery,
    },
    service, session,
};
use crate::{
    app::AppState,
    modules::{billing::PlanRequest, tenants::slug},
    shared::{
        error::{self, AppError, Problem},
        pagination::{Page, PageQuery},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(hidden(routes!(read_session, open_session, close_session)))
        .routes(hidden(routes!(list_tenants)))
        .routes(hidden(routes!(read_tenant)))
        .routes(hidden(routes!(change_tenant_plan)))
        .routes(hidden(routes!(suspend, reactivate)))
        .routes(hidden(routes!(list_audit)))
}

/// Com o método errado, o axum responderia 405 e a lista dos certos: diria que o endereço existe.
fn hidden((schemas, paths, methods): UtoipaMethodRouter<AppState>) -> UtoipaMethodRouter<AppState> {
    (schemas, paths, methods.merge(any(error::not_found)))
}

type SlugPath = Result<Path<String>, PathRejection>;

/// Um endereço malformado é o de uma empresa que não existe.
fn known(path: SlugPath) -> Result<String, AppError> {
    path.ok()
        .map(|Path(slug)| slug)
        .filter(|slug| slug::is_valid(slug))
        .ok_or(AppError::NotFound)
}

/// Quem administra, e se já digitou a senha.
#[utoipa::path(
    get,
    path = "/v1/admin/session",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    responses(
        (status = 200, description = "Quem administra", body = AdminSession),
        (status = 404, description = "Não administra", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_session(
    who: Administrator,
    headers: HeaderMap,
) -> Result<Json<AdminSession>, AppError> {
    let open = session::is_open(&who.db, &who.session, &headers).await?;
    Ok(Json(AdminSession {
        name: who.session.user.name,
        email: who.session.user.email,
        open,
    }))
}

/// Abre a administração com a senha da conta. Vence com 30 minutos sem uso ou 8 horas.
#[utoipa::path(
    post,
    path = "/v1/admin/session",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    request_body = AdminPasswordRequest,
    responses(
        (status = 204, description = "Administração aberta", headers(("Set-Cookie" = String, description = "Cookie da administração"))),
        (status = 401, description = "Senha errada", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Sem a senha", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn open_session(
    State(state): State<AppState>,
    who: Administrator,
    ValidatedJson(input): ValidatedJson<AdminPasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let token = session::open(&state, &who, input.password).await?;
    let cookie = session::cookie(&token)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]))
}

/// Sai da administração, sem sair da conta.
#[utoipa::path(
    delete,
    path = "/v1/admin/session",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    responses(
        (status = 204, description = "Administração fechada", headers(("Set-Cookie" = String, description = "Cookie apagado"))),
        (status = 404, description = "Não administra", body = Problem, content_type = "application/problem+json")
    )
)]
async fn close_session(who: Administrator) -> Result<impl IntoResponse, AppError> {
    session::close(&who.db, who.session.session_id).await?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, session::clear_cookie()?)],
    ))
}

/// As empresas, da mais nova para a mais antiga. Nada do que elas cadastraram aparece aqui.
#[utoipa::path(
    get,
    path = "/v1/admin/tenants",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    params(
        ("q" = Option<String>, Query, description = "Parte do nome, do endereço ou do e-mail de um Dono", max_length = 120),
        ("plan" = Option<String>, Query, description = "A `key` do plano que vale hoje"),
        ("state" = Option<TenantState>, Query, description = "Só as ativas ou só as suspensas"),
        PageQuery
    ),
    responses(
        (status = 200, description = "Uma página", body = Page<PlatformTenant>),
        (status = 401, description = "Falta digitar a senha", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Filtro inválido", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_tenants(
    admin: PlatformAdmin,
    query: TenantsQuery,
) -> Result<Json<Page<PlatformTenant>>, AppError> {
    Ok(Json(service::list(&admin, &query).await?))
}

/// Uma empresa. Abrir fica registrado, e a empresa não vê esse registro.
#[utoipa::path(
    get,
    path = "/v1/admin/tenants/{slug}",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 200, description = "A empresa", body = PlatformTenant),
        (status = 401, description = "Falta digitar a senha", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra, ou a empresa não existe", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_tenant(
    State(state): State<AppState>,
    admin: PlatformAdmin,
    path: SlugPath,
) -> Result<Json<PlatformTenant>, AppError> {
    Ok(Json(service::open(&state, &admin, &known(path)?).await?))
}

/// Troca o plano na hora, para maior ou menor, e apaga a troca que o Dono tenha marcado. Pedir o
/// atual não muda nada.
#[utoipa::path(
    put,
    path = "/v1/admin/tenants/{slug}/plan",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = PlanRequest,
    responses(
        (status = 200, description = "A empresa, com o plano novo", body = PlatformTenant),
        (status = 401, description = "Falta digitar a senha", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra, ou a empresa não existe", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Plano fora da lista", body = Problem, content_type = "application/problem+json")
    )
)]
async fn change_tenant_plan(
    State(state): State<AppState>,
    admin: PlatformAdmin,
    path: SlugPath,
    ValidatedJson(input): ValidatedJson<PlanRequest>,
) -> Result<Json<PlatformTenant>, AppError> {
    let tenant = service::change_plan(&state, &admin, &known(path)?, &input.plan).await?;
    Ok(Json(tenant))
}

/// Suspende a empresa: ela lê e baixa, mas não muda nada, e os links das propostas param. Suspensa de
/// novo por outro motivo, só o motivo muda.
#[utoipa::path(
    put,
    path = "/v1/admin/tenants/{slug}/suspension",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = SuspensionRequest,
    responses(
        (status = 204, description = "Suspensa"),
        (status = 401, description = "Falta digitar a senha", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra, ou a empresa não existe", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Motivo fora da lista", body = Problem, content_type = "application/problem+json")
    )
)]
async fn suspend(
    State(state): State<AppState>,
    admin: PlatformAdmin,
    path: SlugPath,
    ValidatedJson(input): ValidatedJson<SuspensionRequest>,
) -> Result<StatusCode, AppError> {
    service::suspend(&state, &admin, &known(path)?, &input.reason).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Volta tudo a funcionar, os links inclusive. Sem suspensão, não muda nada.
#[utoipa::path(
    delete,
    path = "/v1/admin/tenants/{slug}/suspension",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 204, description = "Ativa"),
        (status = 401, description = "Falta digitar a senha", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra, ou a empresa não existe", body = Problem, content_type = "application/problem+json")
    )
)]
async fn reactivate(
    State(state): State<AppState>,
    admin: PlatformAdmin,
    path: SlugPath,
) -> Result<StatusCode, AppError> {
    service::reactivate(&state, &admin, &known(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// O que a administração fez, do mais novo para o mais antigo.
#[utoipa::path(
    get,
    path = "/v1/admin/audit",
    tag = "platform",
    extensions(("x-access" = json!("platform"))),
    params(PageQuery),
    responses(
        (status = 200, description = "Uma página", body = Page<PlatformAuditEntry>),
        (status = 401, description = "Falta digitar a senha", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Não administra", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_audit(
    admin: PlatformAdmin,
    page: PageQuery,
) -> Result<Json<Page<PlatformAuditEntry>>, AppError> {
    Ok(Json(service::audit(&admin, page).await?))
}
