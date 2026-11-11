//! Backup do banco e dos arquivos num único arquivo cifrado, trocado de forma atômica (CB-18).

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use time::OffsetDateTime;

use super::BackupError;
use super::ports::{BackupFileSink, BackupLog, DatabaseSnapshot};
use crate::administration::infrastructure::data_dir_files::DataDirFiles;
use crate::administration::infrastructure::encrypted_archive::EncryptingWriter;
use crate::http::state::{Clock, IdGenerator};

pub struct CreateBackup<'a, S: DatabaseSnapshot, L: BackupLog, F: BackupFileSink> {
    pub snapshot: &'a S,
    pub log: &'a L,
    pub sink: &'a F,
    pub files: &'a DataDirFiles,
    pub clock: &'a dyn Clock,
    pub ids: &'a dyn IdGenerator,
    pub key: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSummary {
    pub file_name: String,
    pub size_bytes: u64,
    pub finished_at: OffsetDateTime,
}

fn append_bytes<W: Write>(tar: &mut tar::Builder<W>, path: &str, bytes: &[u8]) -> io::Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_size(bytes.len() as u64);
    header.set_mode(0o600);
    header.set_cksum();
    tar.append_data(&mut header, path, bytes)
}

/// A falta de espaço vira `DiskFull` com a pasta do arquivo, em qualquer etapa.
fn disk_full(error: BackupError, out: &Path) -> BackupError {
    match error {
        BackupError::Io(e) if e.kind() == io::ErrorKind::StorageFull => BackupError::DiskFull {
            dir: out.parent().map_or_else(PathBuf::new, Path::to_path_buf),
        },
        other => other,
    }
}

impl<S: DatabaseSnapshot, L: BackupLog, F: BackupFileSink> CreateBackup<'_, S, L, F> {
    /// # Errors
    ///
    /// `DiskFull` sem espaço, e os erros de disco, de banco e de chave; o backup anterior fica.
    pub async fn run(&self, out: &Path) -> Result<BackupSummary, BackupError> {
        let size_bytes = match self.write(out).await {
            Ok(size) => size,
            Err(error) => {
                self.sink.discard(out);
                return Err(disk_full(error, out));
            }
        };
        let summary = BackupSummary {
            file_name: out
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
            size_bytes,
            finished_at: self.clock.now(),
        };
        self.log
            .record(
                self.ids.new_id(),
                &summary.file_name,
                size_bytes,
                summary.finished_at,
            )
            .await?;
        Ok(summary)
    }

    async fn write(&self, out: &Path) -> Result<u64, BackupError> {
        let (manifest, tables) = self.snapshot.export().await?;
        let manifest = serde_json::to_vec(&manifest).map_err(io::Error::other)?;
        let partial = self.sink.create_partial(out)?;
        let mut tar = tar::Builder::new(EncryptingWriter::new(partial, &self.key)?);
        append_bytes(&mut tar, "manifest.json", &manifest)?;
        for dump in &tables {
            append_bytes(
                &mut tar,
                &format!("db/{}.copy", dump.table),
                &dump.copy_binary,
            )?;
        }
        self.files.append_to(&mut tar)?;
        drop(tar.into_inner()?.finish()?);
        Ok(self.sink.commit(out)?)
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;
    use crate::administration::application::backup_fakes::{FullDiskSink, MemoryLog, backup_with};
    use crate::administration::infrastructure::file_sink::{FileSink, partial_path};

    #[tokio::test]
    async fn disk_full_keeps_previous_backup_and_removes_partial() {
        let dir = tempfile::tempdir().expect("pasta");
        let out = dir.path().join("s.synbak");
        std::fs::write(&out, b"backup anterior").expect("anterior");
        let log = MemoryLog::default();

        let error = backup_with(&FullDiskSink, dir.path(), &out, &log)
            .await
            .expect_err("disco cheio");

        assert!(
            matches!(error, BackupError::DiskFull { ref dir } if dir == out.parent().expect("pasta"))
        );
        assert_eq!(std::fs::read(&out).expect("anterior"), b"backup anterior");
        assert!(!partial_path(&out).exists());
        assert!(log.0.lock().expect("trava").is_empty());
    }

    #[tokio::test]
    async fn success_replaces_previous_backup_atomically() {
        let dir = tempfile::tempdir().expect("pasta");
        let out = dir.path().join("s.synbak");
        std::fs::write(&out, b"backup anterior").expect("anterior");

        backup_with(&FileSink, dir.path(), &out, &MemoryLog::default())
            .await
            .expect("backup");

        assert!(std::fs::read(&out).expect("novo").starts_with(b"SYNBAK01"));
        assert!(!partial_path(&out).exists());
    }

    #[tokio::test]
    async fn success_records_size_and_finish_time() {
        let dir = tempfile::tempdir().expect("pasta");
        let out = dir.path().join("s.synbak");
        let log = MemoryLog::default();

        let summary = backup_with(&FileSink, dir.path(), &out, &log)
            .await
            .expect("backup");

        let size = std::fs::metadata(&out).expect("arquivo").len();
        let recorded = log.0.lock().expect("trava").clone();
        assert_eq!(
            recorded,
            vec![("s.synbak".to_owned(), size, datetime!(2026-11-11 13:00 UTC))]
        );
        assert_eq!(summary.size_bytes, size);
    }
}
