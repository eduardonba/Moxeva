use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
    response::Response,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    calc::Totals,
    dto::{
        BudgetDetails, BudgetFilter, BudgetQuery, BudgetSummary, BudgetUpdate, HistoryEvent,
        NewBudget, PreviewInput,
    },
    service,
};
use crate::{
    app::AppState,
    modules::tenants::access::{Authorized, BudgetsWrite, Member},
    shared::{
        error::{AppError, Problem},
        pagination::{Page, PageQuery},
        pdf::{self, PdfFile},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_budgets, create_budget))
        .routes(routes!(preview_budget))
        .routes(routes!(read_budget, update_budget, delete_budget))
        .routes(routes!(duplicate_budget))
        .routes(routes!(archive_budget))
        .routes(routes!(restore_budget))
        .routes(routes!(read_budget_history))
        .routes(routes!(export_budget))
}

/// Endereço da empresa e identificador do orçamento. Um identificador malformado não existe.
type RecordPath = Result<Path<(String, Uuid)>, PathRejection>;

fn record_id(path: RecordPath) -> Result<Uuid, AppError> {
    path.map(|Path((_, id))| id).map_err(|_| AppError::NotFound)
}

/// Lista do mais novo para o mais antigo, com busca e filtros. Quem busca um número vê primeiro o
/// orçamento que tem esse número.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/budgets",
    tag = "budgets",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("q" = Option<String>, Query, description = "Número, parte do título, ou nome, documento, e-mail ou telefone do cliente", max_length = 120),
        ("customer" = Option<Uuid>, Query, description = "Só os deste cliente"),
        ("state" = Option<BudgetFilter>, Query, description = "Só os que estão nesta situação"),
        ("archived" = Option<bool>, Query, description = "Só os arquivados. Sem isto, só os ativos"),
        PageQuery
    ),
    responses(
        (status = 200, description = "Página de 25", body = Page<BudgetSummary>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Busca, filtro ou página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_budgets(
    State(state): State<AppState>,
    access: Authorized<Member>,
    query: BudgetQuery,
) -> Result<Json<Page<BudgetSummary>>, AppError> {
    service::list(&state, &access, &query).await.map(Json)
}

/// Cria um orçamento sem itens, com o próximo número da empresa.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/budgets",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = NewBudget,
    responses(
        (status = 201, description = "Orçamento criado", body = BudgetDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A empresa já tem 20.000 orçamentos (`budget-limit`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos, ou cliente inexistente (`unknown`) ou arquivado (`archived`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn create_budget(
    State(state): State<AppState>,
    access: Authorized<BudgetsWrite>,
    ValidatedJson(input): ValidatedJson<NewBudget>,
) -> Result<(StatusCode, Json<BudgetDetails>), AppError> {
    let created = service::create(&state, &access, input).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Calcula os totais sem gravar nada. É a mesma conta do salvamento.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/budgets/preview",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(("slug" = String, Path, description = "Endereço da empresa")),
    request_body = PreviewInput,
    responses(
        (status = 200, description = "Totais de cada item, na ordem enviada, e do orçamento", body = Totals),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos. Os campos dos itens vêm com a posição, a partir de zero, como `items.0.quantity`", body = Problem, content_type = "application/problem+json")
    )
)]
async fn preview_budget(
    _access: Authorized<BudgetsWrite>,
    ValidatedJson(input): ValidatedJson<PreviewInput>,
) -> Result<Json<Totals>, AppError> {
    service::preview(&input).map(Json)
}

/// O orçamento em PDF. Depois de uma aprovação, é o que foi aprovado.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/budgets/{id}/pdf",
    tag = "budgets",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 200, description = "O arquivo", body = PdfFile, content_type = "application/pdf"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "PDFs demais no último minuto", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "Outros PDFs estão sendo gerados (`busy`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn export_budget(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
) -> Result<Response, AppError> {
    let (name, bytes) = service::export(&state, &access, record_id(path)?).await?;
    Ok(pdf::response(&name, bytes))
}

/// Um orçamento, com os itens.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/budgets/{id}",
    tag = "budgets",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 200, description = "Dados do orçamento", body = BudgetDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_budget(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
) -> Result<Json<BudgetDetails>, AppError> {
    service::read(&state, &access, record_id(path)?)
        .await
        .map(Json)
}

/// Substitui o conteúdo do orçamento, com todos os itens. Precisa da `revision` atual, para não
/// apagar a edição de outra pessoa.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/budgets/{id}",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    request_body = BudgetUpdate,
    responses(
        (status = 200, description = "Orçamento como ficou", body = BudgetDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Já mudou desde a `revision` enviada (`stale`), ou uma proposta foi aprovada (`already-approved`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos. Os campos dos itens vêm com a posição, a partir de zero, como `items.0.quantity`. O cliente não muda depois do primeiro envio (`locked`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn update_budget(
    State(state): State<AppState>,
    access: Authorized<BudgetsWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<BudgetUpdate>,
) -> Result<Json<BudgetDetails>, AppError> {
    service::update(&state, &access, record_id(path)?, input)
        .await
        .map(Json)
}

/// Exclui o orçamento e os itens dele. Não tem volta, e o número não é reaproveitado.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/budgets/{id}",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 204, description = "Excluído"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Tem proposta, mesmo que só um rascunho (`has-proposals`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn delete_budget(
    State(state): State<AppState>,
    access: Authorized<BudgetsWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::delete(&state, &access, record_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Cria outro orçamento com o mesmo conteúdo e os mesmos preços, sem a validade.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/budgets/{id}/duplicate",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 201, description = "Orçamento criado", body = BudgetDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O cliente está arquivado (`customer-archived`), ou a empresa já tem 20.000 orçamentos (`budget-limit`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn duplicate_budget(
    State(state): State<AppState>,
    access: Authorized<BudgetsWrite>,
    path: RecordPath,
) -> Result<(StatusCode, Json<BudgetDetails>), AppError> {
    let created = service::duplicate(&state, &access, record_id(path)?).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Tira o orçamento das listas, sem apagar nada. Pode ser desfeito.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/budgets/{id}/archive",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 204, description = "Arquivado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Há uma proposta esperando resposta (`proposal-sent`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn archive_budget(
    State(state): State<AppState>,
    access: Authorized<BudgetsWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::set_archived(&state, &access, record_id(path)?, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Traz o orçamento de volta às listas.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/budgets/{id}/restore",
    tag = "budgets",
    extensions(("x-access" = json!("budgets.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 204, description = "Desarquivado"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn restore_budget(
    State(state): State<AppState>,
    access: Authorized<BudgetsWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::set_archived(&state, &access, record_id(path)?, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// O que aconteceu com o orçamento, do mais novo para o mais antigo.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/budgets/{id}/history",
    tag = "budgets",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento"),
        PageQuery
    ),
    responses(
        (status = 200, description = "Página de 25", body = Page<HistoryEvent>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_budget_history(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
    page: PageQuery,
) -> Result<Json<Page<HistoryEvent>>, AppError> {
    service::history(&state, &access, record_id(path)?, page)
        .await
        .map(Json)
}
