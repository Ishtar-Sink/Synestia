//! Serviços de backup, restauração e estado do backup, e os erros de cada um.

use std::io;
use std::path::PathBuf;

use super::domain::backup_manifest::ManifestError;
use super::infrastructure::encryption_key::KeyError;

#[cfg(test)]
pub(crate) mod backup_fakes;
pub mod backup_status_query;
pub mod create_backup;
pub mod ports;
pub mod restore_backup;

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("sem espaço em disco para gravar o backup em {}", dir.display())]
    DiskFull { dir: PathBuf },
    #[error("disco: {0}")]
    Io(io::Error),
    #[error("banco de dados: {0}")]
    Database(String),
    #[error(transparent)]
    Key(#[from] KeyError),
}

impl From<io::Error> for BackupError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RestoreError {
    #[error("a instância está em execução")]
    InstanceRunning,
    #[error("backup corrompido ou chave errada")]
    Corrupted,
    #[error(transparent)]
    Incompatible(#[from] ManifestError),
    #[error("disco: {0}")]
    Io(io::Error),
    #[error("banco de dados: {0}")]
    Database(String),
    #[error(transparent)]
    Key(#[from] KeyError),
}

impl From<io::Error> for RestoreError {
    /// A falha de autenticação do arquivo cifrado chega como `InvalidData`.
    fn from(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::InvalidData {
            Self::Corrupted
        } else {
            Self::Io(error)
        }
    }
}
