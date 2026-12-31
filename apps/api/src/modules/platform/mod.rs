//! Administração do Moxeva (ADR-0020): o que o dono da plataforma vê e faz nas empresas. Usa uma
//! conexão própria, com a role `app_admin`, que não alcança cliente, valor, proposta nem senha.

pub mod access;
pub mod command;
mod dto;
mod repo;
mod routes;
mod service;
mod session;

pub use dto::TenantState;
pub use routes::router;
