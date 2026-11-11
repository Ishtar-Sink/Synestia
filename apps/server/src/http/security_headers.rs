//! Cabeçalhos de segurança de todas as respostas (RNF-09).

use axum::http::{HeaderName, HeaderValue};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::config::Config;

const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; \
img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; worker-src 'self'; \
manifest-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; \
frame-ancestors 'none'";

/// Camadas com os cabeçalhos fixos; o HSTS só existe quando a instância usa HTTPS.
#[must_use]
pub fn layers(
    config: &Config,
) -> (
    SetResponseHeaderLayer<HeaderValue>,
    SetResponseHeaderLayer<HeaderValue>,
    SetResponseHeaderLayer<HeaderValue>,
    Option<SetResponseHeaderLayer<HeaderValue>>,
) {
    let header = |name: &'static str, value: &'static str| {
        SetResponseHeaderLayer::overriding(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        )
    };
    (
        header("content-security-policy", CSP),
        header("referrer-policy", "no-referrer"),
        header("x-content-type-options", "nosniff"),
        config
            .uses_tls()
            .then(|| header("strict-transport-security", "max-age=31536000")),
    )
}
