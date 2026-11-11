//! Entrega do frontend compilado, com volta ao `index.html` nas rotas do app.

use axum::extract::{Request, State};
use axum::response::{IntoResponse, Response};
use tower::ServiceExt;
use tower_http::services::{ServeDir, ServeFile};

use super::problem::Problem;
use super::state::AppState;

pub async fn fallback(State(state): State<AppState>, request: Request) -> Response {
    if request.uri().path().starts_with("/api/") {
        return Problem::not_found().into_response();
    }
    let web_dir = &state.config.web_dir;
    let service = ServeDir::new(web_dir).fallback(ServeFile::new(web_dir.join("index.html")));
    match service.oneshot(request).await {
        Ok(response) => response.into_response(),
        Err(error) => match error {},
    }
}
