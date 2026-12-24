//! Testes de integração da API. Ficam num só executável porque ligar cada um é a parte mais
//! lenta da compilação. O de logs fica à parte: ele captura os logs do processo inteiro.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod access;
mod account;
mod common;
mod db_pool;
mod http;
mod identity_schema;
mod login;
mod members;
mod migrations;
mod password;
mod sessions;
mod signup;
mod tenant_context;
mod tenant_create;
mod tenant_isolation;
mod tenants;
