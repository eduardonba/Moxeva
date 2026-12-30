//! API da plataforma de gestão comercial.
//!
//! Monólito modular (ADR-0001): `shared` reúne a infraestrutura transversal
//! (configuração, erros, banco, telemetria, middleware) e `modules` contém um
//! módulo por domínio de negócio.

pub mod app;
pub mod cli;
pub mod demo;
pub mod modules;
pub mod openapi;
pub mod shared;

pub use app::{AppState, RouterOptions, build_router};
