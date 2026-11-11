//! Estado do último backup, para o aviso do painel (RF-65, RN-17).

use super::BackupError;
use super::ports::BackupLog;
use crate::administration::domain::backup_status::BackupStatus;
use crate::http::state::Clock;

/// # Errors
///
/// O erro do registro de backups.
pub async fn backup_status<L: BackupLog>(
    log: &L,
    clock: &dyn Clock,
) -> Result<BackupStatus, BackupError> {
    Ok(BackupStatus::evaluate(
        log.last_finished_at().await?,
        clock.now(),
    ))
}
