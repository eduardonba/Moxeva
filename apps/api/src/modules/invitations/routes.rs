use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::{StatusCode, header},
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    acceptance,
    dto::{Invitation, InvitationLink, InviteRequest, JoinedTenant, SignupByInvitationRequest},
    service,
};
use crate::{
    app::AppState,
    modules::{
        auth::{
            TokenRequest,
            access::{CurrentSession, PublicRequest},
            session,
        },
        tenants::access::{Authorized, MembersManage, MembersRead},
    },
    shared::{
        error::{AppError, Problem},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_invitations, invite))
        .routes(routes!(cancel_invitation))
        .routes(routes!(resend_invitation))
        .routes(routes!(inspect_invitation))
        .routes(routes!(accept_invitation))
        .routes(routes!(signup_by_invitation))
}

/// Endereço e identificador do convite. Um identificador malformado não existe.
type InvitationPath = Result<Path<(String, Uuid)>, PathRejection>;

fn invitation_id(path: InvitationPath) -> Result<Uuid, AppError> {
    path.map(|Path((_, id))| id).map_err(|_| AppError::NotFound)
}

/// Convites em aberto, do mais novo para o mais antigo. São no máximo 50, com os vencidos.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/invitations",
    tag = "invitations",
    extensions(("x-access" = json!("members.read"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 200, description = "Convites em aberto", body = Vec<Invitation>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_invitations(
    State(state): State<AppState>,
    access: Authorized<MembersRead>,
) -> Result<Json<Vec<Invitation>>, AppError> {
    service::list(&state, &access).await.map(Json)
}

/// Convida alguém por e-mail. Um convite em aberto para o mesmo e-mail é substituído.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/invitations",
    tag = "invitations",
    extensions(("x-access" = json!("members.manage"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = InviteRequest,
    responses(
        (status = 201, description = "Convite enviado", body = Invitation),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função do convite, ou a do que seria substituído, está acima da sua", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A empresa chegou ao limite do plano (`plan-limit`, com `limit`) ou já tem 50 convites em aberto (`invitation-limit`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "E-mail inválido ou de quem já participa", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Convites demais na última hora", body = Problem, content_type = "application/problem+json")
    )
)]
async fn invite(
    State(state): State<AppState>,
    access: Authorized<MembersManage>,
    ValidatedJson(input): ValidatedJson<InviteRequest>,
) -> Result<(StatusCode, Json<Invitation>), AppError> {
    let invitation = service::invite(&state, &access, input).await?;
    Ok((StatusCode::CREATED, Json(invitation)))
}

/// Cancela o convite, e o link para de funcionar.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/invitations/{id}",
    tag = "invitations",
    extensions(("x-access" = json!("members.manage"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do convite")
    ),
    responses(
        (status = 204, description = "Convite cancelado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função do convite está acima da sua", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou convite inexistente, já aceito ou cancelado", body = Problem, content_type = "application/problem+json")
    )
)]
async fn cancel_invitation(
    State(state): State<AppState>,
    access: Authorized<MembersManage>,
    path: InvitationPath,
) -> Result<StatusCode, AppError> {
    service::cancel(&state, &access, invitation_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Manda um link novo, que vale 7 dias. O anterior para de funcionar.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/invitations/{id}/resend",
    tag = "invitations",
    extensions(("x-access" = json!("members.manage"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do convite")
    ),
    responses(
        (status = 204, description = "Convite reenviado, agora com outro identificador"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função do convite está acima da sua", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou convite inexistente, já aceito ou cancelado", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A empresa chegou ao limite do plano (`plan-limit`, com `limit`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "A pessoa já participa", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Convites demais na última hora", body = Problem, content_type = "application/problem+json")
    )
)]
async fn resend_invitation(
    State(state): State<AppState>,
    access: Authorized<MembersManage>,
    path: InvitationPath,
) -> Result<StatusCode, AppError> {
    service::resend(&state, &access, invitation_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Mostra o convite de um link, sem gastá-lo.
#[utoipa::path(
    post,
    path = "/v1/invitations/inspect",
    tag = "invitations",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 200, description = "Link válido", body = InvitationLink),
        (status = 404, description = "Link inválido, usado, vencido ou cancelado", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn inspect_invitation(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<Json<InvitationLink>, AppError> {
    acceptance::inspect(&state, &context, &input.token)
        .await
        .map(Json)
}

/// Aceita o convite com a conta que está aberta. Troca o cookie de sessão.
#[utoipa::path(
    post,
    path = "/v1/invitations/accept",
    tag = "invitations",
    extensions(("x-access" = json!("session"))),
    request_body = TokenRequest,
    responses(
        (status = 200, description = "Convite aceito", body = JoinedTenant, headers(("Set-Cookie" = String, description = "Cookie de sessão"))),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Link inválido, usado, vencido ou cancelado", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O convite é para outro e-mail (`invitation-other-email`) ou a empresa está sem vagas (`no-seat`) ou suspensa (`tenant-unavailable`)", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn accept_invitation(
    State(state): State<AppState>,
    session: CurrentSession,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (slug, token) = acceptance::accept(&state, &session, &input.token).await?;
    let cookie = session::cookie(&token)?;
    Ok(([(header::SET_COOKIE, cookie)], Json(JoinedTenant { slug })))
}

/// Cria a conta do e-mail convidado, aceita o convite e abre uma sessão.
#[utoipa::path(
    post,
    path = "/v1/invitations/signup",
    tag = "invitations",
    extensions(("x-access" = json!("public"))),
    request_body = SignupByInvitationRequest,
    responses(
        (status = 201, description = "Conta criada e convite aceito", body = JoinedTenant, headers(("Set-Cookie" = String, description = "Cookie de sessão"))),
        (status = 404, description = "Link inválido, usado, vencido ou cancelado", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O e-mail convidado já tem conta (`account-exists`) ou a empresa está sem vagas (`no-seat`) ou suspensa (`tenant-unavailable`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Nome ou senha recusados", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn signup_by_invitation(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<SignupByInvitationRequest>,
) -> Result<impl IntoResponse, AppError> {
    let (slug, token) = acceptance::signup(&state, &context, input).await?;
    let cookie = session::cookie(&token)?;
    Ok((
        StatusCode::CREATED,
        [(header::SET_COOKIE, cookie)],
        Json(JoinedTenant { slug }),
    ))
}
