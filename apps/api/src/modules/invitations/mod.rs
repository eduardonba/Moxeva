//! Convites por e-mail. O link só existe na mensagem: nenhuma resposta, log ou auditoria o contém.

mod dto;
mod repo;
mod routes;
mod service;

pub use routes::router;
