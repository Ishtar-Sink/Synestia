//! Montagem das rotas: a API em `/api/v1`, o `/healthz` e o frontend.

use axum::Router;
use axum::middleware;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::state::AppState;
use super::{csrf, health, security_headers, static_files};

/// Ponto de registro dos contextos: cada um acrescenta
/// `.merge(crate::<contexto>::interface::routes::routes())`, com caminhos relativos a `/api/v1`.
#[must_use]
pub fn api_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(crate::identity::interface::routes::routes())
        .merge(crate::content::interface::routes::routes())
        .merge(crate::administration::interface::routes::routes())
}

#[derive(OpenApi)]
#[openapi(info(title = "Synestia API", version = "1"))]
struct ApiDoc;

fn split() -> (Router<AppState>, utoipa::openapi::OpenApi) {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health::healthz))
        .nest("/api/v1", api_routes())
        .split_for_parts()
}

/// O contrato `OpenAPI` gerado das rotas.
#[must_use]
pub fn openapi() -> utoipa::openapi::OpenApi {
    split().1
}

/// O router completo, com as camadas de segurança.
pub fn build_router(state: AppState) -> Router {
    let (router, _) = split();
    let (csp, referrer, nosniff, hsts) = security_headers::layers(&state.config);
    router
        .fallback(static_files::fallback)
        .layer(middleware::from_fn_with_state(state.clone(), csrf::guard))
        .layer(tower::util::option_layer(hsts))
        .layer(csp)
        .layer(referrer)
        .layer(nosniff)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
