//! Camada HTTP: rotas, cabeçalhos de segurança, CSRF, erros e entrega do frontend.

pub mod csrf;
pub mod health;
pub mod problem;
pub mod router;
pub mod security_headers;
pub mod state;
pub mod static_files;
