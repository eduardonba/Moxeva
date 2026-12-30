//! O que foi feito na empresa no último ano. Só lê: quem grava é `shared::audit`.

mod dto;
mod repo;
mod routes;
mod service;

pub use routes::router;
