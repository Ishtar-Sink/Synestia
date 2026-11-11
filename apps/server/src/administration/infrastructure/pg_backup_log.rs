//! Registro e consulta de `administration_backups`.

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::administration::application::BackupError;
use crate::administration::application::ports::BackupLog;

pub struct PgBackupLog {
    pool: PgPool,
}

impl PgBackupLog {
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn database(error: &sqlx::Error) -> BackupError {
    BackupError::Database(error.to_string())
}

impl BackupLog for PgBackupLog {
    async fn record(
        &self,
        id: Uuid,
        file_name: &str,
        size_bytes: u64,
        finished_at: OffsetDateTime,
    ) -> Result<(), BackupError> {
        let size = i64::try_from(size_bytes).unwrap_or(i64::MAX);
        sqlx::query!(
            "insert into administration_backups (id, file_name, size_bytes, finished_at)
             values ($1, $2, $3, $4)",
            id,
            file_name,
            size,
            finished_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| database(&e))?;
        Ok(())
    }

    async fn last_finished_at(&self) -> Result<Option<OffsetDateTime>, BackupError> {
        sqlx::query_scalar!("select max(finished_at) from administration_backups")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| database(&e))
    }
}
