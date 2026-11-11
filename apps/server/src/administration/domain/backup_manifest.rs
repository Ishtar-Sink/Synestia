//! Manifesto do arquivo de backup e a compatibilidade com as migrações do binário.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupManifest {
    pub format_version: u32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// A última migração aplicada no banco copiado.
    pub latest_migration: i64,
    /// As tabelas na ordem de importação: pais antes dos filhos.
    pub tables: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    #[error("formato de backup desconhecido: {0}")]
    UnknownFormat(u32),
    #[error("backup da migração {backup}, mais nova que a do binário ({binary})")]
    NewerThanBinary { backup: i64, binary: i64 },
}

impl BackupManifest {
    /// Um backup de migrações iguais ou mais antigas restaura; as que faltam rodam depois.
    ///
    /// # Errors
    ///
    /// Formato desconhecido ou backup de um binário mais novo.
    pub fn check_compatible(&self, binary_latest_migration: i64) -> Result<(), ManifestError> {
        if self.format_version != FORMAT_VERSION {
            return Err(ManifestError::UnknownFormat(self.format_version));
        }
        if self.latest_migration > binary_latest_migration {
            return Err(ManifestError::NewerThanBinary {
                backup: self.latest_migration,
                binary: binary_latest_migration,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    fn manifest(format_version: u32, latest_migration: i64) -> BackupManifest {
        BackupManifest {
            format_version,
            created_at: datetime!(2026-11-11 12:00 UTC),
            latest_migration,
            tables: vec!["accounts".to_owned()],
        }
    }

    #[test]
    fn accepts_backup_from_same_migrations() {
        assert_eq!(manifest(1, 20).check_compatible(20), Ok(()));
    }

    #[test]
    fn accepts_backup_from_older_migrations() {
        assert_eq!(manifest(1, 10).check_compatible(20), Ok(()));
    }

    #[test]
    fn refuses_backup_from_newer_migrations() {
        assert_eq!(
            manifest(1, 30).check_compatible(20),
            Err(ManifestError::NewerThanBinary {
                backup: 30,
                binary: 20
            })
        );
    }

    #[test]
    fn refuses_unknown_format_version() {
        assert_eq!(
            manifest(2, 20).check_compatible(20),
            Err(ManifestError::UnknownFormat(2))
        );
    }
}
