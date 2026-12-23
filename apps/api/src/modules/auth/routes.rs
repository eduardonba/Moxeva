use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    access::PublicRequest,
    dto::{
        CompletePasswordResetRequest, CompleteSignupRequest, EmailRequest, LoginRequest,
        SignupLink, TokenRequest,
    },
    service, session,
};
use crate::{
    app::AppState,
    modules::users::Me,
    shared::{
        error::{AppError, Problem},
        request::RequestContext,
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(signup))
        .routes(routes!(inspect_signup))
        .routes(routes!(complete_signup))
        .routes(routes!(login))
        .routes(routes!(logout))
        .routes(routes!(request_password_reset))
        .routes(routes!(inspect_password_reset))
        .routes(routes!(complete_password_reset))
}

/// Pede o link para criar uma conta.
///
/// A resposta é sempre a mesma, exista ou não uma conta com o e-mail.
#[utoipa::path(
    post,
    path = "/v1/auth/signup",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = EmailRequest,
    responses(
        (status = 202, description = "Pedido aceito"),
        (status = 422, description = "E-mail inválido", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn signup(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<EmailRequest>,
) -> Result<StatusCode, AppError> {
    service::request_signup(&state, &context, input.email)?;
    Ok(StatusCode::ACCEPTED)
}

/// Mostra de quem é um link de cadastro, sem gastá-lo.
#[utoipa::path(
    post,
    path = "/v1/auth/signup/inspect",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 200, description = "Link válido", body = SignupLink),
        (status = 404, description = "Link inválido, usado ou vencido", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn inspect_signup(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<Json<SignupLink>, AppError> {
    service::inspect_signup(&state, &context, &input.token)
        .await
        .map(Json)
}

/// Cria a conta e abre uma sessão.
#[utoipa::path(
    post,
    path = "/v1/auth/signup/complete",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = CompleteSignupRequest,
    responses(
        (status = 201, description = "Conta criada", body = Me, headers(("Set-Cookie" = String, description = "Cookie de sessão"))),
        (status = 404, description = "Link inválido, usado ou vencido", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Nome ou senha recusados", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn complete_signup(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<CompleteSignupRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (me, token) = service::complete_signup(&state, &context, input).await?;
    let cookie = session::cookie(&token)?;
    Ok((
        StatusCode::CREATED,
        [(header::SET_COOKIE, cookie)],
        Json(me),
    ))
}

/// Entra na conta.
#[utoipa::path(
    post,
    path = "/v1/auth/login",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Sessão aberta", body = Me, headers(("Set-Cookie" = String, description = "Cookie de sessão"))),
        (status = 401, description = "E-mail ou senha incorretos", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Campos faltando", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn login(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (me, token) = service::login(&state, &context, input).await?;
    let cookie = session::cookie(&token)?;
    Ok(([(header::SET_COOKIE, cookie)], Json(me)))
}

/// Sai da conta neste dispositivo. Também responde 204 sem sessão.
#[utoipa::path(
    post,
    path = "/v1/auth/logout",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    responses((status = 204, description = "Sessão encerrada", headers(("Set-Cookie" = String, description = "Cookie apagado"))))
)]
async fn logout(
    State(state): State<AppState>,
    context: RequestContext,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    service::logout(&state, &context, session::token_from(&headers)).await?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, session::clear_cookie()?)],
    ))
}

/// Pede o link para criar uma nova senha.
///
/// A resposta é sempre a mesma, exista ou não uma conta com o e-mail.
#[utoipa::path(
    post,
    path = "/v1/auth/password-reset",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = EmailRequest,
    responses(
        (status = 202, description = "Pedido aceito"),
        (status = 422, description = "E-mail inválido", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn request_password_reset(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<EmailRequest>,
) -> Result<StatusCode, AppError> {
    service::request_password_reset(&state, &context, input.email)?;
    Ok(StatusCode::ACCEPTED)
}

/// Confere um link de recuperação, sem gastá-lo.
#[utoipa::path(
    post,
    path = "/v1/auth/password-reset/inspect",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 204, description = "Link válido"),
        (status = 404, description = "Link inválido, usado ou vencido", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn inspect_password_reset(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<StatusCode, AppError> {
    service::inspect_password_reset(&state, &context, &input.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Define a nova senha e encerra todas as sessões da conta.
#[utoipa::path(
    post,
    path = "/v1/auth/password-reset/complete",
    tag = "auth",
    extensions(("x-access" = json!("public"))),
    request_body = CompletePasswordResetRequest,
    responses(
        (status = 204, description = "Senha trocada"),
        (status = 404, description = "Link inválido, usado ou vencido", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Senha recusada", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn complete_password_reset(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<CompletePasswordResetRequest>,
) -> Result<StatusCode, AppError> {
    service::complete_password_reset(&state, &context, input).await?;
    Ok(StatusCode::NO_CONTENT)
}
