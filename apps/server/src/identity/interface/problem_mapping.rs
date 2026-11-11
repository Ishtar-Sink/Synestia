//! `IdentityError` → `Problem`: a única camada que conhece o HTTP.

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::http::problem::Problem;
use crate::identity::domain::errors::IdentityError;

pub struct IdentityProblem(pub IdentityError);

impl From<IdentityError> for IdentityProblem {
    fn from(error: IdentityError) -> Self {
        Self(error)
    }
}

impl From<sqlx::Error> for IdentityProblem {
    fn from(error: sqlx::Error) -> Self {
        Self(IdentityError::Storage(error))
    }
}

impl IntoResponse for IdentityProblem {
    fn into_response(self) -> Response {
        let retry_after = match &self.0 {
            IdentityError::RateLimited { retry_after } => Some(retry_after.whole_seconds().max(1)),
            _ => None,
        };
        let mut response = to_problem(&self.0).into_response();
        if let Some(seconds) = retry_after
            && let Ok(value) = HeaderValue::from_str(&seconds.to_string())
        {
            response.headers_mut().insert(header::RETRY_AFTER, value);
        }
        response
    }
}

fn to_problem(error: &IdentityError) -> Problem {
    match error {
        IdentityError::InvalidInput { field } => Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_input",
            "Invalid input",
        )
        .with_detail((*field).to_owned()),
        IdentityError::SetupAlreadyDone => Problem::new(
            StatusCode::CONFLICT,
            "setup_already_done",
            "Setup already done",
        ),
        IdentityError::InvalidCredentials => Problem::new(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Invalid credentials",
        ),
        IdentityError::RateLimited { .. } => Problem::new(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            "Too many attempts",
        ),
        IdentityError::TotpInvalid => Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "totp_invalid",
            "Invalid code",
        ),
        IdentityError::TotpRequired => Problem::new(
            StatusCode::FORBIDDEN,
            "totp_required",
            "Two-factor required",
        ),
        IdentityError::Unauthenticated => Problem::new(
            StatusCode::UNAUTHORIZED,
            "unauthenticated",
            "Sign in required",
        ),
        IdentityError::SessionNotFound => Problem::new(
            StatusCode::NOT_FOUND,
            "session_not_found",
            "Session not found",
        ),
        IdentityError::Internal(_) | IdentityError::Storage(_) => {
            // O erro vai só para o log, sem dado pessoal na resposta.
            tracing::error!(error = %error, "identity failure");
            Problem::internal()
        }
    }
}
