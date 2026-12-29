use axum::{Json, extract::State};
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    dto::{Dashboard, Period},
    service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, Member},
    shared::error::{AppError, Problem},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(read_dashboard))
}

/// Indicadores, gráfico e atividades da empresa. Os dias são os de São Paulo.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/dashboard",
    tag = "dashboard",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("period" = Option<Period>, Query, description = "Sem isto, 30 dias")
    ),
    responses(
        (status = 200, description = "Painel", body = Dashboard),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Período desconhecido", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_dashboard(
    State(state): State<AppState>,
    access: Authorized<Member>,
    period: Period,
) -> Result<Json<Dashboard>, AppError> {
    service::read(&state, &access, period).await.map(Json)
}
