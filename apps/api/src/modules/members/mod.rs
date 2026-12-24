//! Pessoas de uma empresa: quem são, mudar a função, remover e sair.

pub mod authority;
mod dto;
mod repo;
mod routes;
mod service;

pub use routes::router;
