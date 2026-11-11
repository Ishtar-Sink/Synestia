//! `GET /api/v1/admin/backup-status`: o estado do último backup, para o aviso do painel (RF-65).

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;

use crate::administration::application::backup_status_query::backup_status;
use crate::administration::domain::backup_status::STALE_AFTER_DAYS;
use crate::administration::infrastructure::pg_backup_log::PgBackupLog;
use crate::http::problem::Problem;
use crate::http::state::AppState;
use crate::identity::interface::current_account::CurrentAccount;

#[derive(Debug, Serialize, ToSchema)]
pub struct BackupStatusResponse {
    #[serde(with = "time::serde::rfc3339::option")]
    last_backup_at: Option<OffsetDateTime>,
    is_stale: bool,
    stale_after_days: i64,
}

/// A conta única da instância pessoal é a administração (RN-01).
///
/// # Errors
///
/// `Problem::internal()` quando o registro de backups não responde.
#[utoipa::path(
    get,
    path = "/admin/backup-status",
    responses((status = 200, body = BackupStatusResponse), (status = 401, body = Problem))
)]
pub async fn get_backup_status(
    _account: CurrentAccount,
    State(state): State<AppState>,
) -> Result<Json<BackupStatusResponse>, Problem> {
    let log = PgBackupLog::new(state.db.clone());
    let status = backup_status(&log, state.clock.as_ref())
        .await
        .map_err(|error| {
            tracing::error!(%error, "falha ao ler o estado do backup");
            Problem::internal()
        })?;
    Ok(Json(BackupStatusResponse {
        last_backup_at: status.last_backup_at,
        is_stale: status.is_stale,
        stale_after_days: STALE_AFTER_DAYS,
    }))
}
