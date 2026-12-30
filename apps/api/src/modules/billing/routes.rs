use axum::{Json, extract::State, http::StatusCode};
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    dto::{Plan, PlanRequest, Subscription},
    service,
};
use crate::{
    app::AppState,
    modules::{
        auth::access::CurrentSession,
        tenants::access::{Authorized, BillingManage, Member},
    },
    shared::{
        error::{AppError, Problem},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_plans))
        .routes(routes!(read_subscription, change_plan))
        .routes(routes!(cancel_plan_change))
}

/// Os planos, do menor para o maior.
#[utoipa::path(
    get,
    path = "/v1/plans",
    tag = "billing",
    extensions(("x-access" = json!("session"))),
    responses(
        (status = 200, description = "Planos", body = [Plan]),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_plans(
    State(state): State<AppState>,
    _: CurrentSession,
) -> Result<Json<Vec<Plan>>, AppError> {
    service::plans(&state).await.map(Json)
}

/// Plano da empresa, quanto dele já foi usado e a troca marcada.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/subscription",
    tag = "billing",
    extensions(("x-access" = json!("member"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 200, description = "Plano e uso", body = Subscription),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_subscription(
    State(state): State<AppState>,
    access: Authorized<Member>,
) -> Result<Json<Subscription>, AppError> {
    service::read(&state, &access).await.map(Json)
}

/// Troca o plano. Um maior vale na hora; um menor, no próximo dia 1º em São Paulo. Pedir o atual
/// desiste da troca marcada. Nada é cobrado.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/subscription",
    tag = "billing",
    extensions(("x-access" = json!("billing.manage"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = PlanRequest,
    responses(
        (status = 200, description = "Como ficou", body = Subscription),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Plano desconhecido", body = Problem, content_type = "application/problem+json")
    )
)]
async fn change_plan(
    State(state): State<AppState>,
    access: Authorized<BillingManage>,
    ValidatedJson(input): ValidatedJson<PlanRequest>,
) -> Result<Json<Subscription>, AppError> {
    service::change(&state, &access, &input.plan)
        .await
        .map(Json)
}

/// Desiste da troca marcada. Sem uma, não faz nada.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/subscription/next",
    tag = "billing",
    extensions(("x-access" = json!("billing.manage"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    responses(
        (status = 204, description = "Nenhuma troca marcada"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn cancel_plan_change(
    State(state): State<AppState>,
    access: Authorized<BillingManage>,
) -> Result<StatusCode, AppError> {
    service::cancel(&state, &access).await?;
    Ok(StatusCode::NO_CONTENT)
}
