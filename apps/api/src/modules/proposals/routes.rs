use axum::{
    Json,
    extract::{Path, State, rejection::PathRejection},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{
    dto::{
        AnswerRequest, ProposalDetails, ProposalFilter, ProposalLink, ProposalQuery,
        ProposalSummary, ProposalUpdate, PublicProposal, RegisterAnswer, SendProposal,
    },
    public, service,
};
use crate::{
    app::AppState,
    modules::{
        auth::{
            TokenRequest,
            access::{PublicRequest, Visitor},
        },
        tenants::{
            access::{Authorized, Member, ProposalsWrite},
            logo::{self, ImageFile},
        },
    },
    shared::{
        error::{AppError, Problem},
        pagination::{Page, PageQuery},
        pdf::{self, PdfFile},
        validation::ValidatedJson,
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_proposal))
        .routes(routes!(list_proposals))
        .routes(routes!(export_proposal))
        .routes(routes!(read_proposal, update_proposal, delete_proposal))
        .routes(routes!(send_proposal))
        .routes(routes!(read_proposal_link, replace_proposal_link))
        .routes(routes!(register_proposal_answer))
        .routes(routes!(cancel_proposal))
        .routes(routes!(open_proposal))
        .routes(routes!(mark_proposal_viewed))
        .routes(routes!(answer_proposal))
        .routes(routes!(download_proposal))
        .routes(routes!(read_proposal_logo))
}

/// Endereço da empresa e identificador. Um identificador malformado não existe.
type RecordPath = Result<Path<(String, Uuid)>, PathRejection>;

fn record_id(path: RecordPath) -> Result<Uuid, AppError> {
    path.map(|Path((_, id))| id).map_err(|_| AppError::NotFound)
}

/// Cria o rascunho da próxima versão da proposta de um orçamento.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/budgets/{id}/proposals",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador do orçamento")
    ),
    responses(
        (status = 201, description = "Rascunho criado", body = ProposalDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou orçamento inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Já há um rascunho (`draft-exists`, com `existing`) ou uma aprovada (`already-approved`), o orçamento está arquivado (`budget-archived`) ou já tem 20 versões (`proposal-limit`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn create_proposal(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
) -> Result<(StatusCode, Json<ProposalDetails>), AppError> {
    let created = service::create(&state, &access, record_id(path)?).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Lista da mais nova para a mais antiga, com busca e filtro. Quem busca um número vê primeiro as
/// propostas do orçamento que tem esse número.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/proposals",
    tag = "proposals",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("q" = Option<String>, Query, description = "Número ou parte do título do orçamento, ou nome, documento, e-mail ou telefone do cliente", max_length = 120),
        ("state" = Option<ProposalFilter>, Query, description = "Só as que estão nesta situação"),
        PageQuery
    ),
    responses(
        (status = 200, description = "Página de 25", body = Page<ProposalSummary>),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa inexistente ou de que a pessoa não participa", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Busca, filtro ou página inválida", body = Problem, content_type = "application/problem+json")
    )
)]
async fn list_proposals(
    State(state): State<AppState>,
    access: Authorized<Member>,
    query: ProposalQuery,
) -> Result<Json<Page<ProposalSummary>>, AppError> {
    service::list(&state, &access, &query).await.map(Json)
}

/// Uma versão da proposta, com a folha e a história. O link não vem aqui.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/proposals/{id}",
    tag = "proposals",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    responses(
        (status = 200, description = "Dados da proposta", body = ProposalDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_proposal(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
) -> Result<Json<ProposalDetails>, AppError> {
    service::read(&state, &access, record_id(path)?)
        .await
        .map(Json)
}

/// A proposta em PDF, como foi enviada.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/proposals/{id}/pdf",
    tag = "proposals",
    extensions(("x-access" = json!("member"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    responses(
        (status = 200, description = "O arquivo", body = PdfFile, content_type = "application/pdf"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A proposta ainda é um rascunho (`proposal-draft`)", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "PDFs demais no último minuto", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "Outros PDFs estão sendo gerados (`busy`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn export_proposal(
    State(state): State<AppState>,
    access: Authorized<Member>,
    path: RecordPath,
) -> Result<Response, AppError> {
    let (name, bytes) = service::export(&state, &access, record_id(path)?).await?;
    Ok(pdf::response(&name, bytes))
}

/// Salva os textos de um rascunho. Ele pode ficar incompleto até o envio.
#[utoipa::path(
    put,
    path = "/v1/t/{slug}/proposals/{id}",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    request_body = ProposalUpdate,
    responses(
        (status = 200, description = "Rascunho como ficou", body = ProposalDetails),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Outra pessoa salvou antes (`stale`), a proposta já foi enviada (`not-draft`) ou outra versão foi aprovada (`already-approved`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn update_proposal(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<ProposalUpdate>,
) -> Result<Json<ProposalDetails>, AppError> {
    service::update(&state, &access, record_id(path)?, input)
        .await
        .map(Json)
}

/// Exclui um rascunho. O que já foi enviado não se exclui.
#[utoipa::path(
    delete,
    path = "/v1/t/{slug}/proposals/{id}",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    responses(
        (status = 204, description = "Excluído"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A proposta já foi enviada (`not-draft`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn delete_proposal(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::delete(&state, &access, record_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Congela a folha e devolve o link do cliente. A versão que estava em aberto deixa de valer.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/proposals/{id}/send",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    request_body = SendProposal,
    responses(
        (status = 200, description = "Enviada", body = ProposalLink),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "O orçamento ou a proposta mudou (`stale`), já foi enviada (`not-draft`), outra versão foi aprovada (`already-approved`), o orçamento está arquivado (`budget-archived`) ou a empresa chegou ao limite do plano (`plan-limit`, com `limit`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Falta algo para enviar: `items` ou `valid_until`", body = Problem, content_type = "application/problem+json")
    )
)]
async fn send_proposal(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<SendProposal>,
) -> Result<Json<ProposalLink>, AppError> {
    service::send(&state, &access, record_id(path)?, input)
        .await
        .map(Json)
}

/// O link que o cliente já tem, para copiar de novo.
#[utoipa::path(
    get,
    path = "/v1/t/{slug}/proposals/{id}/link",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    responses(
        (status = 200, description = "Link do cliente", body = ProposalLink),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A proposta não tem link que funcione (`proposal-closed`) ou o link foi feito com outra chave (`link-key-changed`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_proposal_link(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
) -> Result<Json<ProposalLink>, AppError> {
    service::read_link(&state, &access, record_id(path)?)
        .await
        .map(Json)
}

/// Troca o link. O antigo para de abrir na hora, e o conteúdo é o mesmo.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/proposals/{id}/link",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    responses(
        (status = 200, description = "Link novo", body = ProposalLink),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A proposta não tem link que funcione (`proposal-closed`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn replace_proposal_link(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
) -> Result<Json<ProposalLink>, AppError> {
    service::replace_link(&state, &access, record_id(path)?)
        .await
        .map(Json)
}

/// Registra a resposta que o cliente deu por outro meio.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/proposals/{id}/answer",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    request_body = RegisterAnswer,
    responses(
        (status = 204, description = "Registrada"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A proposta não está mais em aberto (`proposal-closed`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json")
    )
)]
async fn register_proposal_answer(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
    ValidatedJson(input): ValidatedJson<RegisterAnswer>,
) -> Result<StatusCode, AppError> {
    service::answer(&state, &access, record_id(path)?, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Cancela uma proposta em aberto. O link para de abrir.
#[utoipa::path(
    post,
    path = "/v1/t/{slug}/proposals/{id}/cancel",
    tag = "proposals",
    extensions(("x-access" = json!("proposals.write"))),
    params(
        ("slug" = String, Path, description = "Endereço da empresa"),
        ("id" = Uuid, Path, description = "Identificador da proposta")
    ),
    responses(
        (status = 204, description = "Cancelada"),
        (status = 401, description = "Sem sessão", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "A função não permite", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Empresa ou proposta inexistente", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "A proposta não está mais em aberto (`proposal-closed`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn cancel_proposal(
    State(state): State<AppState>,
    access: Authorized<ProposalsWrite>,
    path: RecordPath,
) -> Result<StatusCode, AppError> {
    service::cancel(&state, &access, record_id(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Mostra a proposta a quem tem o link. Não conta como visita.
#[utoipa::path(
    post,
    path = "/v1/public/proposals/open",
    tag = "proposals",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 200, description = "Proposta", body = PublicProposal),
        (status = 404, description = "Link trocado, cancelado, substituído ou inexistente: não dá para saber qual (`invalid-link`)", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn open_proposal(
    State(state): State<AppState>,
    visitor: Visitor,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<Json<PublicProposal>, AppError> {
    public::open(&state, &visitor, &input.token).await.map(Json)
}

/// Marca que o cliente viu a proposta. Não muda nada se ela já foi respondida ou venceu, nem para
/// quem é da empresa.
#[utoipa::path(
    post,
    path = "/v1/public/proposals/viewed",
    tag = "proposals",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 204, description = "Recebido, mesmo sem efeito"),
        (status = 404, description = "Link trocado, cancelado, substituído ou inexistente: não dá para saber qual (`invalid-link`)", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn mark_proposal_viewed(
    State(state): State<AppState>,
    visitor: Visitor,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<StatusCode, AppError> {
    public::viewed(&state, &visitor, &input.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Aprova ou recusa pelo link. Só vale a primeira resposta.
#[utoipa::path(
    post,
    path = "/v1/public/proposals/answer",
    tag = "proposals",
    extensions(("x-access" = json!("public"))),
    request_body = AnswerRequest,
    responses(
        (status = 200, description = "Proposta já respondida", body = PublicProposal),
        (status = 403, description = "Quem é da empresa não responde pelo cliente (`member-view`)", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Link trocado, cancelado, substituído ou inexistente: não dá para saber qual (`invalid-link`)", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Já respondida (`already-answered`) ou vencida (`proposal-expired`)", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Dados inválidos", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn answer_proposal(
    State(state): State<AppState>,
    visitor: Visitor,
    ValidatedJson(input): ValidatedJson<AnswerRequest>,
) -> Result<Json<PublicProposal>, AppError> {
    public::answer(&state, &visitor, input).await.map(Json)
}

/// O PDF da proposta para quem tem o link. Não conta como visita nem entra no histórico.
#[utoipa::path(
    post,
    path = "/v1/public/proposals/pdf",
    tag = "proposals",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 200, description = "O arquivo", body = PdfFile, content_type = "application/pdf"),
        (status = 404, description = "Link vencido, trocado, cancelado, substituído ou inexistente: não dá para saber qual (`invalid-link`)", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "PDFs ou tentativas demais", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "Outros PDFs estão sendo gerados (`busy`)", body = Problem, content_type = "application/problem+json")
    )
)]
async fn download_proposal(
    State(state): State<AppState>,
    PublicRequest(context): PublicRequest,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<Response, AppError> {
    let (name, bytes) = public::pdf(&state, &context, &input.token).await?;
    Ok(pdf::response(&name, bytes))
}

/// A logo de hoje da empresa, para quem tem o link.
#[utoipa::path(
    post,
    path = "/v1/public/proposals/logo",
    tag = "proposals",
    extensions(("x-access" = json!("public"))),
    request_body = TokenRequest,
    responses(
        (status = 200, description = "A logo", body = ImageFile, content_type = "image/png"),
        (status = 404, description = "Link vencido, trocado, cancelado, substituído ou inexistente, ou empresa sem logo: não dá para saber qual (`invalid-link`)", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Tentativas demais", body = Problem, content_type = "application/problem+json")
    )
)]
async fn read_proposal_logo(
    State(state): State<AppState>,
    _request: PublicRequest,
    ValidatedJson(input): ValidatedJson<TokenRequest>,
) -> Result<impl IntoResponse, AppError> {
    let image = public::logo(&state, &input.token).await?;
    Ok(([(header::CONTENT_TYPE, logo::CONTENT_TYPE)], image))
}
