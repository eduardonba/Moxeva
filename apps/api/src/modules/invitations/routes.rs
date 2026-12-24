use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    dto::{Invitation, InviteRequest},
    service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, MembersManage, MembersRead},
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
        (status = 409, description = "Já há 50 convites em aberto", body = Problem, content_type = "application/problem+json"),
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
