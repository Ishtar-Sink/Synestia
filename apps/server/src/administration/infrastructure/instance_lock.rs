//! Trava consultiva do PostgreSQL que marca a instância em execução.

use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};

/// `SYNESTIA` em ASCII.
pub const RUNNING_LOCK_KEY: i64 = 0x5359_4E45_5354_4941;

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("a instância já está em execução")]
    AlreadyHeld,
    #[error("banco de dados: {0}")]
    Database(#[from] sqlx::Error),
}

/// Pega a trava numa conexão que o chamador mantém enquanto a instância roda.
///
/// # Errors
///
/// `AlreadyHeld` quando outra sessão tem a trava.
pub async fn acquire(pool: &PgPool) -> Result<PoolConnection<Postgres>, LockError> {
    let mut connection = pool.acquire().await?;
    let locked = sqlx::query_scalar!(
        r#"select pg_try_advisory_lock($1) as "locked!""#,
        RUNNING_LOCK_KEY
    )
    .fetch_one(&mut *connection)
    .await?;
    if locked {
        Ok(connection)
    } else {
        Err(LockError::AlreadyHeld)
    }
}
