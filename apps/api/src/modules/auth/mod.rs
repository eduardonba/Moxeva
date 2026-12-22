//! Contas e sessões: cadastro, entrada, saída e recuperação de senha.

pub mod access;
mod dto;
pub mod password;
mod repo;
mod routes;
pub mod service;
pub mod session;

pub use routes::router;
