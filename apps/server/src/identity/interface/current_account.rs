//! Extratores que resolvem a sessão do cookie. `CurrentAccount` é o que os outros contextos usam.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use time::Date;
use uuid::Uuid;

use super::problem_mapping::IdentityProblem;
use super::session_cookie::COOKIE_NAME;
use crate::http::state::AppState;
use crate::identity::application::sessions::{ResolvedSession, resolve_session};
use crate::identity::domain::errors::IdentityError;

/// Sessão válida, com ou sem 2FA confirmado: serve às rotas de configuração do próprio 2FA.
pub struct PendingAccount {
    pub account_id: Uuid,
    pub session_id: Uuid,
}

/// Sessão válida com 2FA confirmado: serve a todas as rotas de estudo e de conta.
pub struct CurrentAccount {
    pub account_id: Uuid,
    pub session_id: Uuid,
    pub time_zone: String,
    pub target_date: Option<Date>,
}

async fn resolve(parts: &Parts, state: &AppState) -> Result<ResolvedSession, IdentityProblem> {
    let jar = CookieJar::from_headers(&parts.headers);
    let token = jar
        .get(COOKIE_NAME)
        .map(|cookie| cookie.value().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or(IdentityError::Unauthenticated)?;
    Ok(resolve_session(state, &token).await?)
}

impl FromRequestParts<AppState> for PendingAccount {
    type Rejection = IdentityProblem;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let session = resolve(parts, state).await?;
        Ok(Self {
            account_id: session.account_id,
            session_id: session.session_id,
        })
    }
}

impl FromRequestParts<AppState> for CurrentAccount {
    type Rejection = IdentityProblem;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let session = resolve(parts, state).await?;
        if !session.totp_verified {
            return Err(IdentityError::TotpRequired.into());
        }
        Ok(Self {
            account_id: session.account_id,
            session_id: session.session_id,
            time_zone: session.time_zone,
            target_date: session.target_date,
        })
    }
}
