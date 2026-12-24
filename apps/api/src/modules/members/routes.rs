use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    authority,
    dto::{Member, MembersPage, RoleRequest},
    repo, service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{self, Authorized, MembersManage, MembersRead},
    shared::{
        error::{AppError, Problem},
        pagination::{Page, PageQuery},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_members))
        .routes(routes!(change_role, remove_member))
        .routes(routes!(leave))
}

/// Endereço e identificador do vínculo. Um identificador malformado não existe.
type MemberPath = Result<Path<(String, Uuid)>, PathRejection>;

fn member_id(path: MemberPath) -> Result<Uuid, AppError> {
    path.map(|Path((_, id))| id).map_err(|_| AppError::NotFound)
}

/// Pessoas da empresa, em ordem alfabética.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/members",
    tag = "members",
    extensions(("x-access" = json!("members.read"))),
    params(("slug" = String, Path, description = "Endereço da empresa"), PageQuery),
    responses(
        (status = 200, description = "Página de 25 pessoas", body = MembersPage),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_members(
    State(state): State<AppState>,
    access: Authorized<MembersRead>,
    query: PageQuery,
) -> Result<Json<MembersPage>, AppError> {
    let mut tx = access.begin(&state.db).await?;
    let authority = authority::of(&mut tx).await?;
    let total = repo::count(&mut tx).await?;
    let page = query.within(total);
    let rows = repo::list(&mut tx, page).await?;
    let viewer = tx.user_id();
    tx.commit().await?;
    let members = rows
        .into_iter()
        .map(|row| Member::seen_by(row, viewer, &authority))
        .collect();
    Ok(Json(MembersPage {
        page: Page::new(members, page, total),
        assignable_roles: authority.assignable,
    }))
}

/// Muda a função de alguém. Vale já no próximo pedido da pessoa.
#[utoipa::path(
    patch,
    path = "/v1/t/{slug}/members/{id}",
    tag = "members",
    extensions(("x-access" = json!("members.manage"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do vínculo")
    ),
    request_body = RoleRequest,
    responses(
        (status = 200, description = "Função alterada", body = Member),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "É a própria pessoa, ou a função atual ou a nova está acima da sua", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou membro inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A empresa ficaria sem Dono", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Função desconhecida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn change_role(
    State(state): State<AppState>,
    access: Authorized<MembersManage>,
    path: MemberPath,
    ValidatedJson(input): ValidatedJson<RoleRequest>,
) -> Result<Json<Member>, AppError> {
    let id = member_id(path)?;
    service::change_role(&state, &access, id, input.role)
        .await
        .map(Json)
}

/// Remove alguém da empresa e cancela os convites que essa pessoa enviou.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/members/{id}",
    tag = "members",
    extensions(("x-access" = json!("members.manage"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do vínculo")
    ),
    responses(
        (status = 204, description = "Pessoa removida"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "É a própria pessoa, ou a função dela está acima da sua", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou membro inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A empresa ficaria sem Dono", body = Problem, content_type = "application/problem+json")
    )
)]
async fn remove_member(
    State(state): State<AppState>,
    access: Authorized<MembersManage>,
    path: MemberPath,
) -> Result<StatusCode, AppError> {
    service::remove(&state, &access, member_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Sai da empresa. O último Dono não pode sair.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/leave",
    tag = "members",
    extensions(("x-access" = json!("member"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 204, description = "Saiu da empresa"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "É o último Dono", body = Problem, content_type = "application/problem+json")
    )
)]
async fn leave(
    State(state): State<AppState>,
    access: Authorized<access::Member>,
) -> Result<StatusCode, AppError> {
    service::leave(&state, &access).await?;
    Ok(StatusCode::NO_CONTENT)
}
