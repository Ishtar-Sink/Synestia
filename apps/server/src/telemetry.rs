//! Logs estruturados em JSON, sem corpo de requisição.

use tracing_subscriber::EnvFilter;

pub fn init(log_level: &str) {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::new(log_level))
        .init();
}
