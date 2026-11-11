//! Proteção contra CSRF: alteração só da própria origem (RNF-08).

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::problem::Problem;
use super::state::AppState;

pub async fn guard(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let unsafe_method = matches!(
        *request.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    if !unsafe_method {
        return next.run(request).await;
    }

    let headers = request.headers();
    let allowed = match headers.get("origin").and_then(|v| v.to_str().ok()) {
        Some(origin) => origin == state.config.public_origin(),
        None => headers
            .get("sec-fetch-site")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|site| site == "same-origin"),
    };

    if allowed {
        next.run(request).await
    } else {
        Problem::csrf_rejected().into_response()
    }
}
