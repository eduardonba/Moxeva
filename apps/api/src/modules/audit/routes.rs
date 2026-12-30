use axum::{Json, extract::State};
use utoipa_axum::{router::OpenApiRouter, routes};

use super::{
    dto::{AuditPage, AuditQuery},
    service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{AuditRead, Authorized},
    shared::{
        audit::Subject,
        error::{AppError, Problem},
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(read_audit))
}

/// O que foi feito na empresa no último ano, do mais novo para o mais antigo. As respostas que os
/// clientes dão pelo link não estão aqui: ficam nos eventos de cada proposta.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/audit",
    tag = "audit",
    extensions(("x-access" = json!("audit.read"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("actor" = Option<Uuid>, Query, description = "Só o que fez a pessoa deste registro. Os de `people` servem"),
        ("subject" = Option<Subject>, Query, description = "Só este assunto"),
        ("from" = Option<String>, Query, description = "Primeiro dia, como `2027-01-31`, em São Paulo"),
        ("to" = Option<String>, Query, description = "Último dia, incluído inteiro"),
        ("before" = Option<Uuid>, Query, description = "Só o que veio antes deste registro. É o `next` da página anterior")
    ),
    responses(
        (status = 200, description = "Até 25 registros", body = AuditPage),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Filtro inválido. `unknown` em `actor` ou `before`: o registro não existe nesta empresa", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_audit(
    State(state): State<AppState>,
    access: Authorized<AuditRead>,
    query: AuditQuery,
) -> Result<Json<AuditPage>, AppError> {
    service::read(&state, &access, &query).await.map(Json)
}
