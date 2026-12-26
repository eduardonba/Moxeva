//! Testes de integração da API. Ficam num só executável porque ligar cada um é a parte mais
//! lenta da compilação. O de logs fica à parte: ele captura os logs do processo inteiro.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod access;
mod account;
mod budget_changes;
mod budget_history;
mod budget_preview;
mod budgets;
mod budgets_schema;
mod catalog;
mod common;
mod customer_changes;
mod customer_contacts;
mod customers;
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
mod records_schema;
mod seed_demo;
mod sessions;
mod signup;
mod tenant_context;
mod tenant_create;
mod tenant_isolation;
mod tenants;
