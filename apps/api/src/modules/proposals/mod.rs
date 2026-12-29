//! Propostas: o que se manda ao cliente por link, a resposta dele e a história de cada versão.

pub(super) mod document;
mod dto;
mod public;
pub(super) mod repo;
mod routes;
mod service;
pub(super) mod sheet;
mod state;

pub use dto::{BudgetProposal, ProposalFilter};
pub use routes::router;
pub use state::{Decision, ProposalState};
