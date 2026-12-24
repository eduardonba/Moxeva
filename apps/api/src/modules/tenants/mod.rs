//! Empresas: quem participa, o que cada função permite e o isolamento dos dados.

pub mod access;
mod context;
mod dto;
mod repo;
mod role;
mod routes;
mod service;
mod slug;

pub use context::{Membership, TenantContext, TenantTx, UserTx};
pub use role::{Permission, Role};
pub use routes::router;
