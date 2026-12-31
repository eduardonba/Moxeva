//! Erros da aplicação, convertidos em respostas RFC 9457 (`application/problem+json`).
//!
//! Detalhes internos (mensagens do banco, causas) vão apenas para o log, nunca para o cliente.

use std::borrow::Cow;

use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::rate_limit::RateLimited;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("recurso não encontrado")]
    NotFound,
    /// Token de e-mail inventado, usado ou vencido: a resposta não diz qual dos três.
    #[error("link inválido ou vencido")]
    InvalidLink,
    #[error("corpo da requisição inválido")]
    InvalidBody,
    #[error("corpo grande demais")]
    PayloadTooLarge,
    #[error("tipo de conteúdo não suportado")]
    UnsupportedMediaType,
    #[error("dados inválidos")]
    Validation(Vec<FieldError>),
    #[error("e-mail ou senha incorretos")]
    InvalidCredentials,
    #[error("sessão ausente ou vencida")]
    Unauthenticated,
    /// Só para quem administra o Moxeva. Os outros recebem `NotFound`.
    #[error("sessão administrativa ausente ou vencida")]
    AdminSessionRequired,
    #[error("origem não permitida")]
    OriginMismatch,
    /// Participa da empresa, mas a função não permite. Quem não participa recebe `NotFound`.
    #[error("a função não permite")]
    Forbidden,
    /// A administração do Moxeva suspendeu a empresa: dá para ler, não para mudar.
    #[error("a empresa está suspensa")]
    TenantSuspended,
    /// O mesmo, para quem aceita um convite: ainda não é da empresa, e não fica sabendo por quê.
    #[error("a empresa do convite está suspensa")]
    TenantUnavailable,
    #[error("limite de empresas atingido")]
    TenantLimit,
    #[error("a empresa ficaria sem Dono")]
    LastOwner,
    #[error("limite de convites em aberto atingido")]
    InvitationLimit,
    /// O que se quer acrescentar não cabe no plano da empresa.
    #[error("limite do plano atingido")]
    PlanLimit(PlanLimit),
    /// Quem aceita um convite ainda não é da empresa: não vê o plano nem os números dela.
    #[error("a empresa não tem vaga")]
    NoSeat,
    #[error("convite para outro e-mail")]
    InvitationOtherEmail,
    #[error("o e-mail convidado já tem conta")]
    AccountExists,
    /// Outro cadastro da empresa já usa este valor.
    #[error("cadastro repetido")]
    Duplicate {
        field: FieldError,
        /// Vazio se o outro foi excluído logo depois da recusa.
        existing: Option<Existing>,
    },
    #[error("o cadastro mudou desde que foi lido")]
    Stale,
    #[error("limite de clientes atingido")]
    CustomerLimit,
    #[error("limite de itens do catálogo atingido")]
    CatalogLimit,
    #[error("limite de contatos atingido")]
    ContactLimit,
    #[error("limite de orçamentos atingido")]
    BudgetLimit,
    #[error("o cliente do orçamento está arquivado")]
    CustomerArchived,
    /// Cliente ou item do catálogo que está em algum orçamento, arquivado ou não.
    #[error("cadastro em uso num orçamento")]
    InUse,
    /// Só cabe um rascunho por orçamento. Leva para o que já existe.
    #[error("o orçamento já tem um rascunho de proposta")]
    DraftExists(Existing),
    #[error("uma proposta do orçamento já foi aprovada")]
    AlreadyApproved,
    #[error("limite de versões de proposta atingido")]
    ProposalLimit,
    #[error("a proposta não é mais um rascunho")]
    NotDraft,
    #[error("um rascunho de proposta não tem PDF")]
    ProposalDraft,
    #[error("o orçamento está arquivado")]
    BudgetArchived,
    #[error("a proposta não está mais em aberto")]
    ProposalClosed,
    /// O link foi feito com outra chave: ainda abre, mas não dá para refazê-lo.
    #[error("o link da proposta foi feito com outra chave")]
    LinkKeyChanged,
    #[error("a proposta já tem resposta")]
    AlreadyAnswered,
    #[error("a proposta venceu")]
    ProposalExpired,
    /// Alguém da empresa abriu o link do cliente: pode ver, mas não responder por ele.
    #[error("quem é da empresa não responde pelo link")]
    MemberView,
    /// Arquivar esconderia uma proposta que o cliente ainda pode aprovar.
    #[error("o orçamento tem uma proposta em aberto")]
    ProposalSent,
    #[error("o orçamento tem propostas")]
    HasProposals,
    #[error(transparent)]
    RateLimited(#[from] RateLimited),
    #[error("servidor ocupado")]
    Busy,
    #[error("serviço temporariamente indisponível")]
    ServiceUnavailable,
    #[error("{0}")]
    Internal(&'static str),
    #[error(transparent)]
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        // Todas as conexões em uso, ou banco fora do ar: passa sozinho, e tentar de novo resolve.
        if matches!(error, sqlx::Error::PoolTimedOut) {
            tracing::error!("nenhuma conexão com o banco disponível a tempo");
            return Self::Busy;
        }
        // O gatilho `refuse_when_suspended`: a suspensão chegou depois da conferência da API.
        let code = error.as_database_error().and_then(|error| error.code());
        if code.as_deref() == Some("MX001") {
            return Self::TenantSuspended;
        }
        Self::Database(error)
    }
}

/// Cadastro que já usa o valor enviado, ou que já ocupa a única vaga.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct Existing {
    pub id: Uuid,
    pub archived: bool,
}

/// O que o plano limita.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Resource {
    /// Quem participa e os convites em aberto.
    Members,
    /// Sem os arquivados.
    Customers,
    /// Orçamentos enviados pela primeira vez no mês.
    Proposals,
}

/// O limite que impediu a mudança. O uso pode ser maior que ele, se o plano diminuiu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct PlanLimit {
    pub resource: Resource,
    /// Nome do plano.
    pub plan: String,
    pub max: i32,
    pub used: i64,
    /// Já é o maior plano: trocar não ajuda.
    pub largest: bool,
}

/// Problema num campo do formulário.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct FieldError {
    #[schema(value_type = String)]
    pub field: Cow<'static, str>,
    /// Código estável, para o cliente decidir o que fazer.
    #[schema(value_type = String)]
    pub code: Cow<'static, str>,
    /// Texto em português, pronto para mostrar.
    #[schema(value_type = String)]
    pub message: Cow<'static, str>,
}

impl FieldError {
    pub fn new(field: &'static str, code: &'static str, message: &'static str) -> Self {
        Self {
            field: field.into(),
            code: code.into(),
            message: message.into(),
        }
    }
}

/// Corpo de erro padronizado (RFC 9457).
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    /// Identificador do tipo de erro.
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// Resumo legível, estável para o mesmo tipo.
    pub title: &'static str,
    /// Código HTTP.
    pub status: u16,
    /// Campos com problema, quando o erro é de validação.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[schema(required = false)]
    pub errors: Vec<FieldError>,
    /// O outro cadastro, quando o valor é repetido ou só cabe um.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(required = false, nullable = false)]
    pub existing: Option<Existing>,
    /// O limite do plano, quando é ele que impede.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(required = false, nullable = false)]
    pub limit: Option<PlanLimit>,
}

impl AppError {
    /// O banco recusou a mudança por causa deste índice único ou desta chave estrangeira.
    pub fn violates(&self, constraint: &str) -> bool {
        matches!(self, Self::Database(sqlx::Error::Database(error)) if error.constraint() == Some(constraint))
    }

    fn parts(&self) -> (StatusCode, &'static str, &'static str) {
        match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not-found", "Recurso não encontrado"),
            Self::InvalidLink => (
                StatusCode::NOT_FOUND,
                "invalid-link",
                "Link inválido ou vencido",
            ),
            Self::InvalidBody => (
                StatusCode::BAD_REQUEST,
                "invalid-body",
                "Corpo da requisição inválido",
            ),
            Self::PayloadTooLarge => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "payload-too-large",
                "Corpo da requisição grande demais",
            ),
            Self::UnsupportedMediaType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported-media-type",
                "Envie o corpo como application/json",
            ),
            Self::Validation(_) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation",
                "Dados inválidos",
            ),
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                "invalid-credentials",
                "E-mail ou senha incorretos",
            ),
            Self::Unauthenticated => (
                StatusCode::UNAUTHORIZED,
                "unauthenticated",
                "Entre na sua conta para continuar",
            ),
            Self::AdminSessionRequired => (
                StatusCode::UNAUTHORIZED,
                "admin-session-required",
                "Digite sua senha para abrir a administração",
            ),
            Self::OriginMismatch => (
                StatusCode::FORBIDDEN,
                "origin-mismatch",
                "Origem não permitida",
            ),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "forbidden",
                "Sua função não permite fazer isso",
            ),
            Self::TenantSuspended => (
                StatusCode::FORBIDDEN,
                "tenant-suspended",
                "A empresa está suspensa. Dá para ler e baixar, mas não para mudar",
            ),
            Self::TenantUnavailable => (
                StatusCode::CONFLICT,
                "tenant-unavailable",
                "Não é possível entrar nesta empresa agora",
            ),
            Self::TenantLimit => (
                StatusCode::CONFLICT,
                "tenant-limit",
                "Você já é Dono de 5 empresas, o máximo por pessoa",
            ),
            Self::LastOwner => (
                StatusCode::CONFLICT,
                "last-owner",
                "A empresa precisa de pelo menos um Dono",
            ),
            Self::InvitationLimit => (
                StatusCode::CONFLICT,
                "invitation-limit",
                "A empresa já tem 50 convites em aberto",
            ),
            Self::PlanLimit(_) => (
                StatusCode::CONFLICT,
                "plan-limit",
                "A empresa chegou ao limite do plano",
            ),
            Self::NoSeat => (StatusCode::CONFLICT, "no-seat", "A empresa está sem vagas"),
            Self::InvitationOtherEmail => (
                StatusCode::CONFLICT,
                "invitation-other-email",
                "Este convite foi enviado para outro e-mail",
            ),
            Self::AccountExists => (
                StatusCode::CONFLICT,
                "account-exists",
                "Já existe uma conta com o e-mail convidado",
            ),
            Self::Duplicate { .. } => (
                StatusCode::CONFLICT,
                "duplicate",
                "Outro cadastro da empresa já usa este valor",
            ),
            Self::Stale => (
                StatusCode::CONFLICT,
                "stale",
                "O cadastro mudou depois que você o abriu",
            ),
            Self::CustomerLimit => (
                StatusCode::CONFLICT,
                "customer-limit",
                "A empresa já tem 10.000 clientes, contando os arquivados",
            ),
            Self::CatalogLimit => (
                StatusCode::CONFLICT,
                "catalog-limit",
                "O catálogo já tem 5.000 itens",
            ),
            Self::ContactLimit => (
                StatusCode::CONFLICT,
                "contact-limit",
                "O cliente já tem 10 contatos",
            ),
            Self::BudgetLimit => (
                StatusCode::CONFLICT,
                "budget-limit",
                "A empresa já tem 20.000 orçamentos",
            ),
            Self::CustomerArchived => (
                StatusCode::CONFLICT,
                "customer-archived",
                "O cliente deste orçamento está arquivado",
            ),
            Self::InUse => (
                StatusCode::CONFLICT,
                "in-use",
                "Este cadastro está em um orçamento. Arquive em vez de excluir",
            ),
            Self::DraftExists(_) => (
                StatusCode::CONFLICT,
                "draft-exists",
                "O orçamento já tem um rascunho de proposta",
            ),
            Self::AlreadyApproved => (
                StatusCode::CONFLICT,
                "already-approved",
                "Uma proposta deste orçamento já foi aprovada",
            ),
            Self::ProposalLimit => (
                StatusCode::CONFLICT,
                "proposal-limit",
                "O orçamento já tem 20 versões de proposta",
            ),
            Self::NotDraft => (
                StatusCode::CONFLICT,
                "not-draft",
                "Esta proposta já foi enviada e não muda mais",
            ),
            Self::ProposalDraft => (
                StatusCode::CONFLICT,
                "proposal-draft",
                "Um rascunho não tem PDF. Envie a proposta primeiro",
            ),
            Self::BudgetArchived => (
                StatusCode::CONFLICT,
                "budget-archived",
                "O orçamento está arquivado",
            ),
            Self::ProposalClosed => (
                StatusCode::CONFLICT,
                "proposal-closed",
                "Esta proposta não está mais em aberto",
            ),
            Self::LinkKeyChanged => (
                StatusCode::CONFLICT,
                "link-key-changed",
                "Este link ainda funciona, mas não dá mais para copiá-lo",
            ),
            Self::AlreadyAnswered => (
                StatusCode::CONFLICT,
                "already-answered",
                "Esta proposta já foi respondida",
            ),
            Self::ProposalExpired => (
                StatusCode::CONFLICT,
                "proposal-expired",
                "A validade desta proposta já passou",
            ),
            Self::MemberView => (
                StatusCode::FORBIDDEN,
                "member-view",
                "Quem é da empresa não responde pelo link do cliente",
            ),
            Self::ProposalSent => (
                StatusCode::CONFLICT,
                "proposal-sent",
                "Há uma proposta esperando resposta",
            ),
            Self::HasProposals => (
                StatusCode::CONFLICT,
                "has-proposals",
                "O orçamento tem proposta e não pode ser excluído",
            ),
            Self::RateLimited(_) => (
                StatusCode::TOO_MANY_REQUESTS,
                "rate-limited",
                "Tentativas demais. Aguarde um pouco",
            ),
            Self::Busy => (
                StatusCode::SERVICE_UNAVAILABLE,
                "busy",
                "Servidor ocupado. Tente de novo em instantes",
            ),
            Self::ServiceUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "service-unavailable",
                "Serviço temporariamente indisponível",
            ),
            Self::Internal(_) | Self::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal-error",
                "Erro interno",
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            Self::Database(error) => tracing::error!(%error, "erro de banco de dados"),
            Self::Internal(reason) => tracing::error!(reason, "erro interno"),
            _ => {}
        }
        let (status, kind, title) = self.parts();
        let retry_after = match &self {
            Self::RateLimited(limited) => Some(limited.retry_after.as_secs().max(1)),
            Self::Busy => Some(1),
            _ => None,
        };
        let mut body = Problem {
            kind,
            title,
            status: status.as_u16(),
            errors: Vec::new(),
            existing: None,
            limit: None,
        };
        match self {
            Self::Validation(errors) => body.errors = errors,
            Self::Duplicate { field, existing } => {
                body.errors = vec![field];
                body.existing = existing;
            }
            Self::DraftExists(existing) => body.existing = Some(existing),
            Self::PlanLimit(limit) => body.limit = Some(limit),
            _ => {}
        }
        let mut response = (status, axum::Json(body)).into_response();
        let headers = response.headers_mut();
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        if let Some(seconds) = retry_after {
            headers.insert(header::RETRY_AFTER, seconds.into());
        }
        response
    }
}

/// Resposta para rotas inexistentes.
pub async fn not_found() -> AppError {
    AppError::NotFound
}
