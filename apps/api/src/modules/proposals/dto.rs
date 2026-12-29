use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use super::{
    document::ProposalDocument,
    state::{Decision, ProposalState},
};
use crate::{
    modules::customers::CustomerRef,
    shared::{
        audit::changed_fields,
        date,
        error::AppError,
        money::Money,
        pagination::{ListQuery, NoKind},
        secret::Secret,
        validation::{label, long_text, multiline, on_field, optional, person_name, single_line},
    },
};

/// O que se escreve numa proposta. Itens e valores vêm do orçamento. Todo campo precisa ser
/// enviado: `null` ou vazio diz que ele não tem valor.
#[derive(Clone, Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProposalInput {
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub title: String,
    /// Apresentação, em várias linhas.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<5000>"))]
    #[schema(required, nullable, max_length = 5000)]
    pub intro: Option<String>,
    /// Condições, em várias linhas.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<10000>"))]
    #[schema(required, nullable, max_length = 10000)]
    pub terms: Option<String>,
    /// Último dia em que vale, como `2027-01-31`. Num rascunho pode faltar ou já ter passado.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "date::valid"))]
    #[schema(required, nullable, format = Date)]
    pub valid_until: Option<String>,
}

/// Edição: os textos e a revisão em que se baseia.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProposalUpdate {
    /// A `revision` que veio com a proposta. Se ela já mudou, a edição é recusada.
    pub revision: i32,
    #[validate(nested)]
    pub proposal: ProposalInput,
}

/// Envio: as revisões do que a pessoa conferiu na tela.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SendProposal {
    /// A `revision` da proposta.
    pub revision: i32,
    /// A `budget_revision` da proposta.
    pub budget_revision: i32,
}

/// Resposta que o cliente deu por outro meio, registrada por alguém da empresa.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterAnswer {
    pub decision: Decision,
    /// Observação, em várias linhas. Só a empresa vê.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<1000>"))]
    #[schema(required, nullable, max_length = 1000)]
    pub note: Option<String>,
}

/// Endereço que o cliente abre. Quem o tem vê a proposta e pode respondê-la.
#[derive(Serialize, ToSchema)]
pub struct ProposalLink {
    #[schema(example = "https://app.exemplo.com.br/p/<token>")]
    pub url: String,
}

/// Resposta do cliente. Fica assinada com o nome que ele digitar.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "note_only_when_rejected", skip_on_field_errors = false))]
pub struct AnswerRequest {
    pub token: Secret,
    pub decision: Decision,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "person_name"))]
    #[schema(max_length = 80)]
    pub name: String,
    /// Motivo, só numa recusa.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<1000>"))]
    #[schema(required, nullable, max_length = 1000)]
    pub note: Option<String>,
}

fn note_only_when_rejected(input: &AnswerRequest) -> Result<(), ValidationError> {
    if input.decision == Decision::Approved && input.note.is_some() {
        return Err(on_field(
            "note",
            "not_allowed",
            "Só uma recusa leva um motivo.",
        ));
    }
    Ok(())
}

/// Situação para o cliente. Ele não fica sabendo que a empresa vê quando ele abre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum PublicState {
    Sent,
    Approved,
    Rejected,
    Expired,
}

/// A resposta, como o cliente a vê. O motivo não volta: o link pode ser repassado.
#[derive(Debug, Serialize, ToSchema)]
pub struct PublicAnswer {
    pub decision: Decision,
    /// Falso se foi a empresa que registrou.
    pub by_client: bool,
    /// O que o cliente digitou ou, se a empresa registrou, o nome dela.
    pub name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

/// O que o link mostra. Vencida, a proposta não mostra nem os valores.
#[derive(Debug, Serialize, ToSchema)]
pub struct PublicProposal {
    pub state: PublicState,
    pub company: String,
    /// Número do orçamento.
    pub number: i32,
    #[serde(serialize_with = "date::serialize")]
    pub valid_until: Date,
    #[schema(required, nullable)]
    pub document: Option<ProposalDocument>,
    #[schema(required, nullable)]
    pub answer: Option<PublicAnswer>,
    /// Quem abriu é da empresa: a visita não conta, e não dá para responder.
    pub viewing_as_member: bool,
    /// Se há uma logo para pedir.
    pub logo: bool,
}

/// Os textos, com a data já lida.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProposalData {
    pub title: String,
    pub intro: Option<String>,
    pub terms: Option<String>,
    pub valid_until: Option<Date>,
}

impl TryFrom<ProposalInput> for ProposalData {
    type Error = AppError;

    fn try_from(input: ProposalInput) -> Result<Self, Self::Error> {
        let valid_until = match input.valid_until {
            Some(typed) => {
                Some(date::parse(&typed).ok_or(AppError::Internal("proposta não validada"))?)
            }
            None => None,
        };
        Ok(Self {
            title: input.title,
            intro: input.intro,
            terms: input.terms,
            valid_until,
        })
    }
}

impl ProposalData {
    pub(super) fn changed_from(&self, before: &Self) -> Vec<&'static str> {
        changed_fields([
            ("title", self.title != before.title),
            ("intro", self.intro != before.intro),
            ("terms", self.terms != before.terms),
            ("valid_until", self.valid_until != before.valid_until),
        ])
    }
}

/// Linha da lista de propostas.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProposalSummary {
    pub id: Uuid,
    pub budget_id: Uuid,
    /// Número do orçamento.
    pub number: i32,
    pub version: i16,
    pub title: String,
    pub customer: CustomerRef,
    pub state: ProposalState,
    /// O que foi enviado. Num rascunho, o total do orçamento agora, ou nulo se outra versão já foi
    /// aprovada: o orçamento pode ter mudado depois dela.
    #[schema(value_type = Option<String>, example = "45.00", required, nullable)]
    pub total: Option<Money>,
    #[serde(with = "date::iso")]
    #[schema(required, nullable)]
    pub valid_until: Option<Date>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub sent_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub budget_archived: bool,
}

/// Versão da proposta na página do orçamento.
#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetProposal {
    pub id: Uuid,
    pub version: i16,
    pub state: ProposalState,
    /// O que foi enviado. Num rascunho, o total do orçamento agora, ou nulo se outra versão já foi
    /// aprovada: o orçamento pode ter mudado depois dela.
    #[schema(value_type = Option<String>, example = "45.00", required, nullable)]
    pub total: Option<Money>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub sent_at: Option<OffsetDateTime>,
    /// Quando foi respondida, venceu ou foi cancelada.
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub closed_at: Option<OffsetDateTime>,
}

/// Outra proposta do mesmo orçamento.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct LiveProposal {
    pub version: i16,
    pub state: ProposalState,
}

/// A resposta, como a empresa a vê.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProposalAnswer {
    pub decision: Decision,
    /// Falso se foi alguém da empresa que registrou.
    pub by_client: bool,
    /// O que o cliente digitou, ou o nome de quem registrou. `null` se a conta não existe mais.
    #[schema(required, nullable)]
    pub name: Option<String>,
    #[schema(required, nullable)]
    pub note: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProposalEventKind {
    Sent,
    LinkReplaced,
    /// O cliente abriu pela primeira vez.
    Viewed,
    Approved,
    Rejected,
    /// A empresa cancelou.
    Canceled,
    /// Uma versão nova tomou o lugar.
    Superseded,
    /// A validade passou. Não é gravado: sai da data.
    Expired,
}

impl ProposalEventKind {
    const ALL: [Self; 8] = [
        Self::Sent,
        Self::LinkReplaced,
        Self::Viewed,
        Self::Approved,
        Self::Rejected,
        Self::Canceled,
        Self::Superseded,
        Self::Expired,
    ];

    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Sent => "sent",
            Self::LinkReplaced => "link_replaced",
            Self::Viewed => "viewed",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Canceled => "canceled",
            Self::Superseded => "superseded",
            Self::Expired => "expired",
        }
    }

    pub(super) fn from_stored(key: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.key() == key)
            .ok_or(AppError::Internal("evento de proposta desconhecido"))
    }
}

impl From<Decision> for ProposalEventKind {
    fn from(decision: Decision) -> Self {
        match decision {
            Decision::Approved => Self::Approved,
            Decision::Rejected => Self::Rejected,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProposalEvent {
    #[serde(rename = "type")]
    pub kind: ProposalEventKind,
    /// Nome de quem é da empresa. `null` para o cliente, ou se a conta não existe mais.
    #[schema(required, nullable)]
    pub by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

/// Uma versão da proposta, como a empresa a vê. Não traz o link: ele tem uma rota própria.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProposalDetails {
    pub id: Uuid,
    pub budget_id: Uuid,
    /// Número do orçamento.
    pub number: i32,
    pub version: i16,
    pub state: ProposalState,
    pub customer: CustomerRef,
    pub title: String,
    #[schema(required, nullable)]
    pub intro: Option<String>,
    #[schema(required, nullable)]
    pub terms: Option<String>,
    #[serde(with = "date::iso")]
    #[schema(required, nullable)]
    pub valid_until: Option<Date>,
    /// Vai de volta na edição e no envio.
    pub revision: i32,
    /// A do orçamento, que também vai no envio.
    pub budget_revision: i32,
    pub budget_archived: bool,
    /// Num rascunho, montado com o orçamento de agora. Depois do envio, o que foi enviado.
    pub document: ProposalDocument,
    /// A outra versão que está valendo: enviada no prazo ou aprovada.
    #[schema(required, nullable)]
    pub live: Option<LiveProposal>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub sent_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub first_viewed_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub last_viewed_at: Option<OffsetDateTime>,
    /// Quando foi respondida, venceu ou foi cancelada.
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(required, nullable)]
    pub closed_at: Option<OffsetDateTime>,
    #[schema(required, nullable)]
    pub answer: Option<ProposalAnswer>,
    /// Os 100 mais novos, do mais novo para o mais antigo.
    pub events: Vec<ProposalEvent>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Uma das situações, ou `open`: enviada e ainda no prazo, vista ou não.
#[derive(Clone, Copy, Debug, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProposalFilter {
    Draft,
    Sent,
    Viewed,
    Approved,
    Rejected,
    Expired,
    Canceled,
    Open,
}

impl ProposalFilter {
    /// As situações que passam pelo filtro.
    pub(super) fn states(self) -> Vec<String> {
        use ProposalState as State;
        let states: &[State] = match self {
            Self::Draft => &[State::Draft],
            Self::Sent => &[State::Sent],
            Self::Viewed => &[State::Viewed],
            Self::Approved => &[State::Approved],
            Self::Rejected => &[State::Rejected],
            Self::Expired => &[State::Expired],
            Self::Canceled => &[State::Canceled],
            Self::Open => &[State::Sent, State::Viewed],
        };
        states.iter().map(|state| state.key().to_owned()).collect()
    }
}

/// Busca, situação e página da lista.
#[derive(Debug)]
pub struct ProposalQuery {
    pub list: ListQuery<NoKind>,
    pub state: Option<ProposalFilter>,
}

#[derive(Deserialize)]
struct StateFilter {
    state: Option<ProposalFilter>,
}

impl<S: Send + Sync> FromRequestParts<S> for ProposalQuery {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let list = ListQuery::from_request_parts(parts, state).await?;
        let Query(filter) = Query::<StateFilter>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Validation(Vec::new()))?;
        Ok(Self {
            list,
            state: filter.state,
        })
    }
}
