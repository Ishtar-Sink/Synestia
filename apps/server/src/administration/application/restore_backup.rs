//! Restauração: confere o arquivo inteiro antes de tocar no banco e nos arquivos.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use super::RestoreError;
use super::ports::{DatabaseSnapshot, TableDump};
use crate::administration::domain::backup_manifest::BackupManifest;
use crate::administration::infrastructure::data_dir_files::DataDirFiles;
use crate::administration::infrastructure::encrypted_archive::DecryptingReader;

pub struct RestoreBackup<'a, S: DatabaseSnapshot> {
    pub snapshot: &'a S,
    pub files: &'a DataDirFiles,
    pub key: [u8; 32],
}

type Archive = tar::Archive<DecryptingReader<BufReader<File>>>;

impl<S: DatabaseSnapshot> RestoreBackup<'_, S> {
    fn open(&self, from: &Path) -> Result<Archive, RestoreError> {
        let reader = DecryptingReader::new(BufReader::new(File::open(from)?), &self.key)?;
        Ok(tar::Archive::new(reader))
    }

    /// Primeira passada: decifra tudo, descartando os bytes, e lê o manifesto.
    fn verify(&self, from: &Path) -> Result<BackupManifest, RestoreError> {
        let mut archive = self.open(from)?;
        let mut manifest = None;
        for entry in archive.entries()? {
            let mut entry = entry?;
            if entry.path()?.as_ref() == Path::new("manifest.json") {
                let mut text = Vec::new();
                entry.read_to_end(&mut text)?;
                manifest =
                    Some(serde_json::from_slice(&text).map_err(|_| RestoreError::Corrupted)?);
            } else {
                io::copy(&mut entry, &mut io::sink())?;
            }
        }
        // O resto do fluxo traz o último bloco: sem lê-lo, um arquivo truncado passaria.
        io::copy(&mut archive.into_inner(), &mut io::sink())?;
        manifest.ok_or(RestoreError::Corrupted)
    }

    fn table_dumps(&self, from: &Path) -> Result<Vec<TableDump>, RestoreError> {
        let mut dumps = Vec::new();
        for entry in self.open(from)?.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.to_string_lossy().into_owned();
            if let Some(table) = path
                .strip_prefix("db/")
                .and_then(|p| p.strip_suffix(".copy"))
            {
                let mut copy_binary = Vec::new();
                entry.read_to_end(&mut copy_binary)?;
                dumps.push(TableDump {
                    table: table.to_owned(),
                    copy_binary,
                });
            }
        }
        Ok(dumps)
    }

    /// # Errors
    ///
    /// `Corrupted` com chave errada ou arquivo adulterado, `Incompatible` com migrações mais novas.
    pub async fn run(&self, from: &Path, binary_latest_migration: i64) -> Result<(), RestoreError> {
        let manifest = self.verify(from)?;
        manifest.check_compatible(binary_latest_migration)?;
        self.snapshot
            .import(&manifest, self.table_dumps(from)?)
            .await?;
        self.files.restore(&mut self.open(from)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::administration::application::backup_fakes::{
        FakeSnapshot, KEY, MemoryLog, backup_with,
    };
    use crate::administration::domain::backup_manifest::ManifestError;
    use crate::administration::infrastructure::file_sink::FileSink;

    async fn backup_file(dir: &Path) -> std::path::PathBuf {
        let out = dir.join("s.synbak");
        backup_with(&FileSink, dir, &out, &MemoryLog::default())
            .await
            .expect("backup");
        out
    }

    #[tokio::test]
    async fn restore_checks_whole_file_before_importing() {
        let dir = tempfile::tempdir().expect("pasta");
        let out = backup_file(dir.path()).await;
        let mut bytes = std::fs::read(&out).expect("lê");
        let last = bytes.len() - 1;
        bytes[last] ^= 0xff;
        std::fs::write(&out, bytes).expect("adultera");
        let snapshot = FakeSnapshot::default();
        let files = DataDirFiles {
            root: dir.path().join("dados"),
            exclude: None,
        };

        let result = RestoreBackup {
            snapshot: &snapshot,
            files: &files,
            key: KEY,
        }
        .run(&out, 0)
        .await;

        assert!(matches!(result, Err(RestoreError::Corrupted)));
        assert_eq!(*snapshot.imports.lock().expect("trava"), 0);
    }

    #[tokio::test]
    async fn restore_refuses_newer_migrations() {
        let dir = tempfile::tempdir().expect("pasta");
        let out = backup_file(dir.path()).await;
        let snapshot = FakeSnapshot::default();
        let files = DataDirFiles {
            root: dir.path().join("dados"),
            exclude: None,
        };

        let result = RestoreBackup {
            snapshot: &snapshot,
            files: &files,
            key: KEY,
        }
        .run(&out, -1)
        .await;

        assert!(matches!(
            result,
            Err(RestoreError::Incompatible(
                ManifestError::NewerThanBinary { .. }
            ))
        ));
        assert_eq!(*snapshot.imports.lock().expect("trava"), 0);
    }
}
