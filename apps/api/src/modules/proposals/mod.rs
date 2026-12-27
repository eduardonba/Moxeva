//! Propostas: o que se manda ao cliente por link, a resposta dele e a história de cada versão.

mod document;
mod dto;
mod public;
pub(super) mod repo;
mod routes;
mod service;
mod state;

pub use dto::{BudgetProposal, ProposalFilter};
pub use routes::router;
pub use state::{Decision, ProposalState};
