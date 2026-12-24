use axum::{Json, extract::State};
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    authority,
    dto::{Member, MembersPage},
    repo,
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, MembersRead},
    shared::{
        error::{AppError, Problem},
        pagination::{Page, PageQuery},
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(list_members))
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
