//! Servidor do Synestia: API, entrega do frontend e comandos de administração.

pub mod administration;
pub mod config;
pub mod content;
pub mod http;
pub mod identity;
pub mod telemetry;

use std::net::SocketAddr;
use std::sync::Arc;

use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;

use crate::administration::infrastructure::instance_lock::LockError;
use crate::config::{Config, ConfigError};
use crate::http::router::build_router;
use crate::http::state::{AppState, SystemClock, UuidV7Generator};

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("banco de dados: {0}")]
    Database(#[from] sqlx::Error),
    #[error("migração: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("rede: {0}")]
    Io(#[from] std::io::Error),
    #[error("já existe uma instância em execução neste banco")]
    AlreadyRunning,
}

impl From<LockError> for ServeError {
    fn from(error: LockError) -> Self {
        match error {
            LockError::AlreadyHeld => Self::AlreadyRunning,
            LockError::Database(e) => Self::Database(e),
        }
    }
}

/// Abre o pool de conexões com o banco.
///
/// # Errors
///
/// Devolve o erro do `sqlx` quando a URL é inválida ou o banco não responde.
pub async fn connect(config: &Config) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
}

/// Monta o estado de produção, com o relógio do sistema e ids UUID v7.
#[must_use]
pub fn build_state(db: PgPool, config: Config) -> AppState {
    AppState {
        db,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7Generator),
        config: Arc::new(config),
    }
}

/// Conecta, aplica as migrações e serve até receber `ctrl_c` ou `SIGTERM`.
///
/// # Errors
///
/// Devolve [`ServeError`] quando o banco, as migrações ou a porta falham.
pub async fn serve(config: Config) -> Result<(), ServeError> {
    let db = connect(&config).await?;
    MIGRATOR.run(&db).await?;
    // A trava fica com a conexão até o fim do `serve`: o `restore` recusa com a instância no ar.
    let _running = administration::infrastructure::instance_lock::acquire(&db).await?;
    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    tracing::info!(addr = %config.bind_addr, "synestia-server listening");
    let router = build_router(build_state(db, config));
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
