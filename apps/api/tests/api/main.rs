//! Testes de integraÃ§Ã£o da API. Ficam num sÃ³ executÃ¡vel porque ligar cada um Ã© a parte mais
//! lenta da compilaÃ§Ã£o. O de logs fica Ã  parte: ele captura os logs do processo inteiro.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod access;
mod account;
mod common;
mod db_pool;
mod http;
mod identity_schema;
mod invitation_accept;
mod invitations;
mod login;
mod member_changes;
mod members;
mod migrations;
mod password;
mod sessions;
mod signup;
mod tenant_context;
mod tenant_create;
mod tenant_isolation;
mod tenants;
