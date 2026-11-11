//! Erros do contexto de identidade; só a camada `interface` os converte em resposta HTTP.

use time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    #[error("campo inválido: {field}")]
    InvalidInput { field: &'static str },
    #[error("a instância já tem conta")]
    SetupAlreadyDone,
    #[error("credenciais inválidas")]
    InvalidCredentials,
    #[error("muitas tentativas")]
    RateLimited { retry_after: Duration },
    #[error("código TOTP inválido")]
    TotpInvalid,
    #[error("2FA ainda não confirmado")]
    TotpRequired,
    #[error("sem sessão válida")]
    Unauthenticated,
    #[error("sessão não encontrada")]
    SessionNotFound,
    #[error("falha interna: {0}")]
    Internal(String),
    #[error("banco de dados: {0}")]
    Storage(#[from] sqlx::Error),
}
