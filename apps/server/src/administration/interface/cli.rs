//! `synestia-server backup` e `restore`: mensagens e códigos de saída (RF-66, CB-18).

use std::path::Path;
use std::process::ExitCode;

use crate::administration::application::create_backup::CreateBackup;
use crate::administration::application::restore_backup::RestoreBackup;
use crate::administration::application::{BackupError, RestoreError};
use crate::administration::infrastructure::data_dir_files::DataDirFiles;
use crate::administration::infrastructure::encryption_key::MasterKey;
use crate::administration::infrastructure::file_sink::FileSink;
use crate::administration::infrastructure::instance_lock::{self, LockError};
use crate::administration::infrastructure::pg_backup_log::PgBackupLog;
use crate::administration::infrastructure::pg_snapshot::PgSnapshot;
use crate::config::Config;
use crate::http::state::{SystemClock, UuidV7Generator};
use crate::{MIGRATOR, connect};

fn failure(message: &str) -> ExitCode {
    eprintln!("erro: {message}");
    ExitCode::from(1)
}

#[must_use]
pub fn exit_for_backup_error(error: &BackupError) -> (ExitCode, String) {
    let message = match error {
        BackupError::DiskFull { dir } => format!(
            "erro: sem espaço em disco para gravar o backup em {}; o backup anterior foi mantido",
            dir.display()
        ),
        other => format!("erro: {other}"),
    };
    (ExitCode::from(1), message)
}

fn restore_message(error: &RestoreError) -> String {
    match error {
        RestoreError::InstanceRunning => {
            "a instância está em execução; pare o serviço antes de restaurar".to_owned()
        }
        RestoreError::Corrupted => {
            "backup corrompido ou chave errada; nada foi alterado".to_owned()
        }
        RestoreError::Incompatible(_) => {
            "backup de uma versão mais nova do Synestia; atualize antes de restaurar".to_owned()
        }
        other => other.to_string(),
    }
}

fn data_dir_files(config: &Config) -> DataDirFiles {
    DataDirFiles {
        root: config.data_dir.clone(),
        exclude: Some(config.encryption_key_file.clone()),
    }
}

pub async fn run_backup(config: &Config, out: &Path) -> ExitCode {
    let key = match MasterKey::read(&config.encryption_key_file) {
        Ok(key) => key.backup_key(),
        Err(error) => return failure(&error.to_string()),
    };
    let pool = match connect(config).await {
        Ok(pool) => pool,
        Err(error) => return failure(&format!("banco de dados: {error}")),
    };
    let snapshot = PgSnapshot {
        pool: pool.clone(),
        clock: &SystemClock,
    };
    let log = PgBackupLog::new(pool);
    let backup = CreateBackup {
        snapshot: &snapshot,
        log: &log,
        sink: &FileSink,
        files: &data_dir_files(config),
        clock: &SystemClock,
        ids: &UuidV7Generator,
        key,
    };
    match backup.run(out).await {
        Ok(summary) => {
            println!(
                "backup concluído: {} ({} bytes)",
                out.display(),
                summary.size_bytes
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            let (code, message) = exit_for_backup_error(&error);
            eprintln!("{message}");
            code
        }
    }
}

async fn restore(config: &Config, from: &Path) -> Result<(), RestoreError> {
    let key = MasterKey::read(&config.encryption_key_file)?.backup_key();
    let database = |e: &dyn std::fmt::Display| RestoreError::Database(e.to_string());
    let pool = connect(config).await.map_err(|e| database(&e))?;
    let _lock = instance_lock::acquire(&pool)
        .await
        .map_err(|error| match error {
            LockError::AlreadyHeld => RestoreError::InstanceRunning,
            LockError::Database(e) => database(&e),
        })?;
    MIGRATOR.run(&pool).await.map_err(|e| database(&e))?;
    let latest = MIGRATOR.iter().map(|m| m.version).max().unwrap_or_default();
    let snapshot = PgSnapshot {
        pool,
        clock: &SystemClock,
    };
    let files = data_dir_files(config);
    RestoreBackup {
        snapshot: &snapshot,
        files: &files,
        key,
    }
    .run(from, latest)
    .await
}

pub async fn run_restore(config: &Config, from: &Path) -> ExitCode {
    match restore(config, from).await {
        Ok(()) => {
            println!("restauração concluída: {}", from.display());
            ExitCode::SUCCESS
        }
        Err(error) => failure(&restore_message(&error)),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn disk_full_exits_with_code_1_and_clear_message() {
        let error = BackupError::DiskFull {
            dir: PathBuf::from("/backups"),
        };

        let (code, message) = exit_for_backup_error(&error);

        assert_eq!(code, ExitCode::from(1));
        assert_eq!(
            message,
            "erro: sem espaço em disco para gravar o backup em /backups; o backup anterior foi mantido"
        );
    }
}
