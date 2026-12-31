use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
    routing::any,
};
use utoipa_axum::{
    router::{OpenApiRouter, UtoipaMethodRouter},
    routes,
};

use super::{
    access::Administrator,
    dto::{AdminPasswordRequest, AdminSession},
    session,
};
use crate::{
    app::AppState,
    shared::{
        error::{self, AppError, Problem},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(hidden(routes!(read_session, open_session, close_session)))
}

/// Com o método errado, o axum responderia 405 e a lista dos certos: diria que o endereço existe.
fn hidden((schemas, paths, methods): UtoipaMethodRouter<AppState>) -> UtoipaMethodRouter<AppState> {
    (schemas, paths, methods.merge(any(error::not_found)))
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
