use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::{StatusCode, header},
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    dto::{Account, ChangePasswordRequest, Me, SessionInfo, UpdateMeRequest},
    repo,
};
use crate::{
    app::AppState,
    modules::{
        auth::{access::CurrentSession, service, session},
        tenants,
    },
    shared::{
        audit::{self, AccountAction, AuditEvent},
        error::{AppError, Problem},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(me, update_me))
        .routes(routes!(change_password))
        .routes(routes!(list_sessions, revoke_other_sessions))
        .routes(routes!(revoke_session))
}

/// Pessoa da sessão atual e as empresas dela.
#[utoipa::path(
    get,
    path = "/v1/me",
    tag = "me",
    extensions(("x-access" = json!("session"))),
    responses(
        (status = 200, description = "Sessão válida", body = Account),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json")
    )
)]
async fn me(
    State(state): State<AppState>,
    session: CurrentSession,
) -> Result<Json<Account>, AppError> {
    let Me { id, name, email } = session.user;
    let (tenants, last_tenant) = tenants::of_person(&state.db, id).await?;
    Ok(Json(Account {
        id,
        name,
        email,
        tenants,
        last_tenant,
    }))
}

/// Muda o nome.
#[utoipa::path(
    patch,
    path = "/v1/me",
    tag = "me",
    extensions(("x-access" = json!("session"))),
    request_body = UpdateMeRequest,
    responses(
        (status = 200, description = "Nome alterado", body = Me),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Nome recusado", body = Problem, content_type = "application/problem+json")
    )
)]
async fn update_me(
    State(state): State<AppState>,
    session: CurrentSession,
    ValidatedJson(input): ValidatedJson<UpdateMeRequest>,
) -> Result<Json<Me>, AppError> {
    repo::rename(&state.db, session.user.id, &input.name).await?;
    Ok(Json(Me {
        name: input.name,
        ..session.user
    }))
}

/// Troca a senha. Os outros dispositivos saem e este recebe um cookie novo.
#[utoipa::path(
    put,
    path = "/v1/me/password",
    tag = "me",
    extensions(("x-access" = json!("session"))),
    request_body = ChangePasswordRequest,
    responses(
        (status = 204, description = "Senha trocada", headers(("Set-Cookie" = String, description = "Cookie da sessão nova"))),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Senha atual errada ou senha nova recusada", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn change_password(
    State(state): State<AppState>,
    current: CurrentSession,
    ValidatedJson(input): ValidatedJson<ChangePasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let token = service::change_password(
        &state,
        &current.context,
        &current.user,
        input.current_password,
        input.new_password,
    )
    .await?;
    let cookie = session::cookie(&token)?;
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]))
}

/// Dispositivos conectados.
#[utoipa::path(
    get,
    path = "/v1/me/sessions",
    tag = "me",
    extensions(("x-access" = json!("session"))),
    responses(
        (status = 200, description = "Sessões válidas, com a atual primeiro (no máximo 100)", body = Vec<SessionInfo>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_sessions(
    State(state): State<AppState>,
    session: CurrentSession,
) -> Result<Json<Vec<SessionInfo>>, AppError> {
    repo::list_sessions(&state.db, session.user.id, session.session_id)
        .await
        .map(Json)
}

/// Encerra todos os outros dispositivos. O atual continua conectado.
#[utoipa::path(
    delete,
    path = "/v1/me/sessions",
    tag = "me",
    extensions(("x-access" = json!("session"))),
    responses(
        (status = 204, description = "Outros dispositivos encerrados"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json")
    )
)]
async fn revoke_other_sessions(
    State(state): State<AppState>,
    session: CurrentSession,
) -> Result<StatusCode, AppError> {
    let mut tx = state.db.begin().await?;
    let revoked =
        repo::delete_other_sessions(&mut *tx, session.user.id, session.session_id).await?;
    if revoked > 0 {
        record_revocation(&mut tx, &state, &session, None).await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Encerra um dispositivo.
#[utoipa::path(
    delete,
    path = "/v1/me/sessions/{id}",
    tag = "me",
    extensions(("x-access" = json!("session"))),
    params(("id" = Uuid, Path, description = "Identificador da sessão")),
    responses(
        (status = 204, description = "Dispositivo encerrado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Sessão inexistente ou de outra pessoa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn revoke_session(
    State(state): State<AppState>,
    session: CurrentSession,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    let mut tx = state.db.begin().await?;
    if !repo::delete_session(&mut *tx, session.user.id, id).await? {
        return Err(AppError::NotFound);
    }
    record_revocation(&mut tx, &state, &session, Some(id)).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `revoked` vazio: todas as outras sessões da pessoa.
async fn record_revocation(
    conn: &mut sqlx::PgConnection,
    state: &AppState,
    session: &CurrentSession,
    revoked: Option<Uuid>,
) -> Result<(), AppError> {
    audit::record(
        conn,
        &state.settings,
        &session.context,
        AuditEvent {
            action: AccountAction::SessionRevoked.into(),
            actor: Some(session.user.id),
            entity: Some(match revoked {
                Some(id) => ("session", id),
                None => ("user", session.user.id),
            }),
            changes: None,
        },
    )
    .await
}
