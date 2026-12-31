//! Páginas numeradas e filtros, no mesmo formato em toda lista da API.

use axum::{
    extract::{FromRequestParts, Query},
    http::request::Parts,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use utoipa::{IntoParams, ToSchema};

use super::{
    error::{AppError, FieldError},
    search::Needle,
};

pub const PAGE_SIZE: i64 = 25;

/// Página pedida em `?page=`.
#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Começa em 1. Além da última, a resposta traz a última.
    #[param(minimum = 1)]
    page: Option<i64>,
}

impl PageQuery {
    /// A página que será mostrada. Remover a última pessoa de uma página não pode deixar a
    /// seguinte vazia.
    pub fn within(self, total: i64) -> i64 {
        let last = (total + PAGE_SIZE - 1) / PAGE_SIZE;
        self.page.unwrap_or(1).min(last.max(1))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for PageQuery {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let found = Query::<Self>::from_request_parts(parts, state).await;
        found
            .ok()
            .map(|Query(query)| query)
            .filter(|query| query.page.is_none_or(|page| page >= 1))
            .ok_or_else(|| {
                AppError::Validation(vec![FieldError::new(
                    "page",
                    "invalid_page",
                    "Informe um número de página a partir de 1.",
                )])
            })
    }
}

pub const MAX_QUERY_CHARS: usize = 120;

/// Busca, tipo, situação e página de uma lista de cadastros. `K` são os tipos dela.
#[derive(Clone, Debug)]
pub struct ListQuery<K> {
    needle: Option<Needle>,
    pub kind: Option<K>,
    /// Só os arquivados. Sem isto, só os ativos.
    pub archived: bool,
    pub page: PageQuery,
}

#[derive(Deserialize)]
struct Filters<K> {
    q: Option<String>,
    kind: Option<K>,
    #[serde(default)]
    archived: bool,
}

/// Para listas em que nada tem tipo: qualquer `kind` é recusado.
#[derive(Clone, Copy, Debug, Deserialize)]
pub enum NoKind {}

impl<K> ListQuery<K> {
    /// O que procurar no texto de busca. Vazio traz todos.
    pub fn text(&self) -> Option<&str> {
        self.needle.as_ref().map(|needle| needle.text.as_str())
    }

    /// O mesmo sem pontuação, quando parece documento ou telefone.
    pub fn compact(&self) -> Option<&str> {
        self.needle.as_ref()?.compact.as_deref()
    }

    /// O número de orçamento procurado, quando a busca é um: `12`, `#12` ou `nº 12`.
    pub fn number(&self) -> Option<i32> {
        self.text()?
            .trim_start_matches(['#', 'n', 'º', '°', '.', ' '])
            .parse()
            .ok()
    }
}

impl<S, K> FromRequestParts<S> for ListQuery<K>
where
    S: Send + Sync,
    K: DeserializeOwned + Send,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let page = PageQuery::from_request_parts(parts, state).await?;
        let Query(filters) = Query::<Filters<K>>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Validation(Vec::new()))?;
        let typed = filters.q.unwrap_or_default();
        if typed.chars().count() > MAX_QUERY_CHARS {
            return Err(AppError::Validation(vec![FieldError::new(
                "q",
                "too_long",
                "Use no máximo 120 caracteres.",
            )]));
        }
        Ok(Self {
            needle: Needle::parse(&typed),
            kind: filters.kind,
            archived: filters.archived,
            page,
        })
    }
}

/// Uma página da lista.
#[derive(Debug, Serialize, ToSchema)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: i64,
    pub page_size: i64,
    /// Itens em todas as páginas.
    pub total: i64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, page: i64, total: i64) -> Self {
        Self {
            items,
            page,
            page_size: PAGE_SIZE,
            total,
        }
    }
}

/// Quantas linhas pular para chegar à página.
pub const fn offset(page: i64) -> i64 {
    (page - 1) * PAGE_SIZE
}
