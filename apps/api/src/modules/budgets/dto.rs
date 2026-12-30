use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use super::calc::{Discount, DiscountKind, Line, Totals};
use crate::{
    modules::{
        customers::CustomerRef,
        proposals::{BudgetProposal, ProposalState},
    },
    shared::{
        audit::{TenantAction, changed_fields},
        date,
        error::AppError,
        money::{Money, Quantity},
        pagination::{ListQuery, NoKind},
        validation::{
            issue, label, long_text, multiline, nullable, on_field, optional, single_line, trimmed,
        },
    },
};

/// Itens por orçamento. O banco também garante, pela coluna `position`.
const MAX_ITEMS: usize = 200;

/// Orçamento novo. Os itens entram depois, na edição.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewBudget {
    pub customer_id: Uuid,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub title: String,
}

/// Desconto como foi digitado. Zero é o mesmo que nenhum.
// `Serialize` porque o `validator` guarda no erro uma cópia do valor recusado.
#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DiscountInput {
    pub kind: DiscountKind,
    /// Percentual de 0 a 100 ou valor em reais, como texto e com até 2 casas depois do ponto.
    #[serde(deserialize_with = "trimmed")]
    #[schema(example = "7.5")]
    pub value: String,
}

impl DiscountInput {
    fn parse(&self) -> Result<Option<Discount>, ValidationError> {
        let message = match self.kind {
            DiscountKind::Percent => "Use um percentual de 0 a 100, com até 2 casas.",
            DiscountKind::Amount => "Digite um valor como 1.234,56.",
        };
        let value = Money::parse(&self.value)
            .ok()
            .filter(|value| self.kind != DiscountKind::Percent || *value <= Money::HUNDRED)
            .ok_or_else(|| issue("invalid_discount", message))?;
        Ok((value != Money::ZERO).then_some(Discount {
            kind: self.kind,
            value,
        }))
    }
}

/// O erro sai no campo que contém o desconto, e não no valor dentro dele.
fn valid_discount(typed: &DiscountInput) -> Result<(), ValidationError> {
    typed.parse().map(drop)
}

fn valid_quantity(typed: &str) -> Result<(), ValidationError> {
    Quantity::parse(typed).map(drop)
}

fn valid_price(typed: &str) -> Result<(), ValidationError> {
    Money::parse(typed).map(drop)
}

/// A regra fica na lista inteira, e não no campo: a biblioteca não aceita um erro da lista e outro
/// de um item no mesmo campo.
fn few_items(count: usize) -> Result<(), ValidationError> {
    if count > MAX_ITEMS {
        return Err(on_field("items", "too_many", "Use no máximo 200 itens."));
    }
    Ok(())
}

/// Os números de um item, sem o resto: um item ainda sem nome não pode impedir a conta.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PreviewItem {
    /// Maior que zero, como texto e com até 3 casas depois do ponto.
    #[serde(deserialize_with = "trimmed")]
    #[validate(custom(function = "valid_quantity"))]
    #[schema(example = "1.5")]
    pub quantity: String,
    /// Preço em reais, como texto e com até 2 casas depois do ponto.
    #[serde(deserialize_with = "trimmed")]
    #[validate(custom(function = "valid_price"))]
    #[schema(example = "33.33")]
    pub unit_price: String,
    #[serde(deserialize_with = "nullable")]
    #[validate(custom(function = "valid_discount"))]
    #[schema(required, nullable)]
    pub discount: Option<DiscountInput>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "preview_size", skip_on_field_errors = false))]
pub struct PreviewInput {
    /// Até 200.
    #[validate(nested)]
    #[schema(max_items = 200)]
    pub items: Vec<PreviewItem>,
    /// Desconto geral, sobre a soma dos itens.
    #[serde(deserialize_with = "nullable")]
    #[validate(custom(function = "valid_discount"))]
    #[schema(required, nullable)]
    pub discount: Option<DiscountInput>,
}

fn preview_size(input: &PreviewInput) -> Result<(), ValidationError> {
    few_items(input.items.len())
}

/// Item como a pessoa o vê. Um que veio do catálogo é uma cópia: mudar o catálogo não o muda.
#[derive(Clone, Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BudgetItemInput {
    /// De qual item do catálogo veio. `null` se foi digitado.
    #[serde(deserialize_with = "nullable")]
    #[schema(required, nullable)]
    pub catalog_item_id: Option<Uuid>,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub name: String,
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<500>"))]
    #[schema(required, nullable, max_length = 500)]
    pub description: Option<String>,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<12>"))]
    #[schema(max_length = 12)]
    pub unit: String,
    /// Maior que zero, como texto e com até 3 casas depois do ponto.
    #[serde(deserialize_with = "trimmed")]
    #[validate(custom(function = "valid_quantity"))]
    #[schema(example = "1.5")]
    pub quantity: String,
    /// Preço em reais, como texto e com até 2 casas depois do ponto.
    #[serde(deserialize_with = "trimmed")]
    #[validate(custom(function = "valid_price"))]
    #[schema(example = "33.33")]
    pub unit_price: String,
    #[serde(deserialize_with = "nullable")]
    #[validate(custom(function = "valid_discount"))]
    #[schema(required, nullable)]
    pub discount: Option<DiscountInput>,
}

/// Conteúdo de um orçamento. Todo campo precisa ser enviado: `null` ou vazio diz que ele não tem
/// valor.
#[derive(Clone, Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "budget_size", skip_on_field_errors = false))]
pub struct BudgetInput {
    pub customer_id: Uuid,
    #[serde(deserialize_with = "single_line")]
    #[validate(custom(function = "label::<120>"))]
    #[schema(max_length = 120)]
    pub title: String,
    /// Observações, em várias linhas.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<2000>"))]
    #[schema(required, nullable, max_length = 2000)]
    pub notes: Option<String>,
    /// Até quando vale, como `2027-01-31`.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "date::valid"))]
    #[schema(required, nullable, format = Date)]
    pub valid_until: Option<String>,
    /// Desconto geral, sobre a soma dos itens.
    #[serde(deserialize_with = "nullable")]
    #[validate(custom(function = "valid_discount"))]
    #[schema(required, nullable)]
    pub discount: Option<DiscountInput>,
    /// Até 200, na ordem em que aparecem.
    #[validate(nested)]
    #[schema(max_items = 200)]
    pub items: Vec<BudgetItemInput>,
}

fn budget_size(input: &BudgetInput) -> Result<(), ValidationError> {
    few_items(input.items.len())
}

/// Edição: o conteúdo inteiro e a revisão em que se baseia.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BudgetUpdate {
    /// A `revision` que veio com o orçamento. Se ele já mudou, a edição é recusada.
    pub revision: i32,
    #[validate(nested)]
    pub budget: BudgetInput,
}

/// Item com os números já exatos.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub struct BudgetItemData {
    #[schema(required, nullable)]
    pub catalog_item_id: Option<Uuid>,
    pub name: String,
    #[schema(required, nullable)]
    pub description: Option<String>,
    pub unit: String,
    #[schema(value_type = String, example = "1.5")]
    pub quantity: Quantity,
    /// Preço em reais, sempre com 2 casas depois do ponto.
    #[schema(value_type = String, example = "33.33")]
    pub unit_price: Money,
    #[schema(required, nullable)]
    pub discount: Option<Discount>,
}

/// O que se edita num orçamento, com os números já exatos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetData {
    pub customer_id: Uuid,
    pub title: String,
    pub notes: Option<String>,
    pub valid_until: Option<Date>,
    pub discount: Option<Discount>,
    pub items: Vec<BudgetItemData>,
}

fn unchecked() -> AppError {
    AppError::Internal("orçamento que não foi validado")
}

fn exact_discount(typed: Option<&DiscountInput>) -> Result<Option<Discount>, AppError> {
    let parsed = typed.map(DiscountInput::parse).transpose();
    parsed.map(Option::flatten).map_err(|_| unchecked())
}

fn exact_line(
    quantity: &str,
    unit_price: &str,
    discount: Option<&DiscountInput>,
) -> Result<Line, AppError> {
    Ok(Line {
        quantity: Quantity::parse(quantity).map_err(|_| unchecked())?,
        unit_price: Money::parse(unit_price).map_err(|_| unchecked())?,
        discount: exact_discount(discount)?,
    })
}

impl PreviewInput {
    /// O que [`super::calc::totals`] recebe.
    pub(super) fn exact(&self) -> Result<(Vec<Line>, Option<Discount>), AppError> {
        let lines = self
            .items
            .iter()
            .map(|item| exact_line(&item.quantity, &item.unit_price, item.discount.as_ref()));
        Ok((
            lines.collect::<Result<_, _>>()?,
            exact_discount(self.discount.as_ref())?,
        ))
    }
}

impl TryFrom<BudgetItemInput> for BudgetItemData {
    type Error = AppError;

    fn try_from(input: BudgetItemInput) -> Result<Self, Self::Error> {
        let line = exact_line(&input.quantity, &input.unit_price, input.discount.as_ref())?;
        Ok(Self {
            catalog_item_id: input.catalog_item_id,
            name: input.name,
            description: input.description,
            unit: input.unit,
            quantity: line.quantity,
            unit_price: line.unit_price,
            discount: line.discount,
        })
    }
}

impl TryFrom<BudgetInput> for BudgetData {
    type Error = AppError;

    fn try_from(input: BudgetInput) -> Result<Self, Self::Error> {
        Ok(Self {
            customer_id: input.customer_id,
            title: input.title,
            notes: input.notes,
            valid_until: match input.valid_until {
                Some(typed) => Some(date::parse(&typed).ok_or_else(unchecked)?),
                None => None,
            },
            discount: exact_discount(input.discount.as_ref())?,
            items: input
                .items
                .into_iter()
                .map(BudgetItemData::try_from)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl BudgetData {
    /// Como nasce um orçamento.
    pub(super) fn empty(input: NewBudget) -> Self {
        Self {
            customer_id: input.customer_id,
            title: input.title,
            notes: None,
            valid_until: None,
            discount: None,
            items: Vec::new(),
        }
    }

    pub(crate) fn lines(&self) -> Vec<Line> {
        self.items
            .iter()
            .map(|item| Line {
                quantity: item.quantity,
                unit_price: item.unit_price,
                discount: item.discount,
            })
            .collect()
    }

    /// Campos em que os dois diferem.
    pub(super) fn changed_from(&self, before: &Self) -> Vec<&'static str> {
        changed_fields([
            ("customer", self.customer_id != before.customer_id),
            ("title", self.title != before.title),
            ("notes", self.notes != before.notes),
            ("valid_until", self.valid_until != before.valid_until),
            ("items", self.items != before.items),
            ("discount", self.discount != before.discount),
        ])
    }
}

/// Item de um orçamento gravado.
#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetItem {
    #[serde(flatten)]
    pub data: BudgetItemData,
    /// Com o desconto do item.
    #[schema(value_type = String, example = "45.00")]
    pub total: Money,
}

/// Situação de um orçamento: a da proposta que mais importa nele. Na ordem: aprovada, em aberto,
/// rascunho e, por fim, a encerrada mais nova.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum BudgetState {
    /// Ainda sem proposta.
    None,
    Draft,
    Sent,
    Viewed,
    Approved,
    Rejected,
    Expired,
    Canceled,
}

impl BudgetState {
    /// `proposals` vem da mais nova para a mais antiga. As consultas da lista e do filtro repetem
    /// esta regra em SQL, e um teste confere que as três concordam.
    fn of(proposals: &[BudgetProposal]) -> Self {
        let rank = |state: ProposalState| match state {
            ProposalState::Approved => 0,
            ProposalState::Sent | ProposalState::Viewed => 1,
            ProposalState::Draft => 2,
            _ => 3,
        };
        // Entre iguais, `min_by_key` fica com a primeira, que é a mais nova.
        proposals
            .iter()
            .map(|proposal| proposal.state)
            .min_by_key(|state| rank(*state))
            .map_or(Self::None, Self::from)
    }

    /// Para o que veio do banco. Vazio: sem proposta.
    pub(super) fn from_stored(key: Option<&str>) -> Result<Self, AppError> {
        let state = key.map(ProposalState::from_stored).transpose()?;
        Ok(state.map_or(Self::None, Self::from))
    }
}

impl From<ProposalState> for BudgetState {
    fn from(state: ProposalState) -> Self {
        match state {
            ProposalState::Draft => Self::Draft,
            ProposalState::Sent => Self::Sent,
            ProposalState::Viewed => Self::Viewed,
            ProposalState::Approved => Self::Approved,
            ProposalState::Rejected => Self::Rejected,
            ProposalState::Expired => Self::Expired,
            ProposalState::Canceled => Self::Canceled,
        }
    }
}

/// Orçamento numa lista.
#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetSummary {
    pub id: Uuid,
    /// Único na empresa. Cresce de 1 em 1, e o de um orçamento excluído não volta.
    pub number: i32,
    pub title: String,
    pub customer: CustomerRef,
    /// Se há uma proposta aprovada, o total dela.
    #[schema(value_type = String, example = "1234.50")]
    pub total: Money,
    #[serde(with = "date::iso")]
    #[schema(required, nullable)]
    pub valid_until: Option<Date>,
    pub state: BudgetState,
    pub archived: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Orçamento completo.
#[derive(Debug, Serialize, ToSchema)]
pub struct BudgetDetails {
    pub id: Uuid,
    /// Único na empresa. Cresce de 1 em 1, e o de um orçamento excluído não volta.
    pub number: i32,
    pub title: String,
    pub customer: CustomerRef,
    #[schema(required, nullable)]
    pub notes: Option<String>,
    #[serde(with = "date::iso")]
    #[schema(required, nullable)]
    pub valid_until: Option<Date>,
    #[schema(required, nullable)]
    pub discount: Option<Discount>,
    pub items: Vec<BudgetItem>,
    /// Soma dos totais dos itens.
    #[schema(value_type = String, example = "45.00")]
    pub subtotal: Money,
    /// Quanto o desconto geral tira, em reais.
    #[schema(value_type = String, example = "3.38")]
    pub discount_total: Money,
    #[schema(value_type = String, example = "41.62")]
    pub total: Money,
    /// Sobe a cada edição.
    pub revision: i32,
    pub state: BudgetState,
    /// Há uma proposta aprovada: o conteúdo é o dela, e não se edita mais.
    pub locked: bool,
    /// Alguma proposta já foi enviada: o cliente não se troca mais.
    pub customer_locked: bool,
    /// Da versão mais nova para a mais antiga.
    pub proposals: Vec<BudgetProposal>,
    pub archived: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// Orçamento lido do banco.
#[derive(Debug)]
pub struct BudgetRow {
    pub id: Uuid,
    pub number: i32,
    pub customer: CustomerRef,
    pub data: BudgetData,
    pub totals: Totals,
    pub revision: i32,
    pub archived: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

impl BudgetDetails {
    /// Se há uma aprovada, `row` já traz o conteúdo dela.
    pub(super) fn new(row: BudgetRow, proposals: Vec<BudgetProposal>) -> Self {
        let any = |test: fn(ProposalState) -> bool| proposals.iter().any(|p| test(p.state));
        let (locked, customer_locked) = (
            any(|state| state == ProposalState::Approved),
            any(|state| state != ProposalState::Draft),
        );
        let items = row.data.items.into_iter().zip(row.totals.lines);
        Self {
            id: row.id,
            number: row.number,
            title: row.data.title,
            customer: row.customer,
            notes: row.data.notes,
            valid_until: row.data.valid_until,
            discount: row.data.discount,
            items: items
                .map(|(data, total)| BudgetItem { data, total })
                .collect(),
            subtotal: row.totals.subtotal,
            discount_total: row.totals.discount_total,
            total: row.totals.total,
            revision: row.revision,
            state: BudgetState::of(&proposals),
            locked,
            customer_locked,
            proposals,
            archived: row.archived,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Busca, cliente, situação e página da lista.
#[derive(Debug)]
pub struct BudgetQuery {
    pub list: ListQuery<NoKind>,
    pub customer: Option<Uuid>,
    pub state: Option<BudgetFilter>,
}

/// `none`, uma das situações da proposta ou `open`: enviada e ainda no prazo, vista ou não.
#[derive(Clone, Copy, Debug, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum BudgetFilter {
    None,
    Draft,
    Sent,
    Viewed,
    Approved,
    Rejected,
    Expired,
    Canceled,
    Open,
}

impl BudgetFilter {
    /// As situações que passam pelo filtro.
    pub(super) fn states(self) -> Vec<String> {
        let states: &[&str] = match self {
            Self::None => &["none"],
            Self::Draft => &["draft"],
            Self::Sent => &["sent"],
            Self::Viewed => &["viewed"],
            Self::Approved => &["approved"],
            Self::Rejected => &["rejected"],
            Self::Expired => &["expired"],
            Self::Canceled => &["canceled"],
            Self::Open => &["sent", "viewed"],
        };
        states.iter().map(ToString::to_string).collect()
    }
}

#[derive(Deserialize)]
struct Filters {
    customer: Option<Uuid>,
    state: Option<BudgetFilter>,
}

impl<S: Send + Sync> FromRequestParts<S> for BudgetQuery {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let list = ListQuery::from_request_parts(parts, state).await?;
        let Query(filter) = Query::<Filters>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Validation(Vec::new()))?;
        Ok(Self {
            list,
            customer: filter.customer,
            state: filter.state,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum HistoryAction {
    Created,
    Updated,
    Archived,
    Restored,
}

impl HistoryAction {
    pub(super) const ALL: [Self; 4] =
        [Self::Created, Self::Updated, Self::Archived, Self::Restored];

    /// Nome no histórico do orçamento.
    pub(super) const fn kind(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Archived => "archived",
            Self::Restored => "restored",
        }
    }

    /// Nome do evento na auditoria.
    pub(super) const fn event(self) -> TenantAction {
        match self {
            Self::Created => TenantAction::BudgetCreated,
            Self::Updated => TenantAction::BudgetUpdated,
            Self::Archived => TenantAction::BudgetArchived,
            Self::Restored => TenantAction::BudgetRestored,
        }
    }
}

/// Total antes e depois de uma edição, em reais.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct TotalChange {
    #[schema(example = "45.00")]
    pub from: String,
    #[schema(example = "74.03")]
    pub to: String,
}

/// O que aconteceu com o orçamento.
#[derive(Debug, Serialize, ToSchema)]
pub struct HistoryEvent {
    pub action: HistoryAction,
    /// Nome de quem fez. `null` se a conta não existe mais.
    #[schema(required, nullable)]
    pub by: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// O que mudou numa edição: `customer`, `title`, `notes`, `valid_until`, `items` ou
    /// `discount`.
    pub fields: Vec<String>,
    /// Só nas edições que mudaram o total.
    #[schema(required, nullable)]
    pub total: Option<TotalChange>,
    /// Número do orçamento de que este foi duplicado.
    #[schema(required, nullable)]
    pub copied_from: Option<i32>,
}
