//! Falsos de banco, de registro e de disco cheio, usados pelos testes do backup e da restauração.

use std::future::{Future, ready};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;

use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

use super::create_backup::{BackupSummary, CreateBackup};
use super::ports::{BackupFileSink, BackupLog, DatabaseSnapshot, TableDump};
use super::{BackupError, RestoreError};
use crate::administration::domain::backup_manifest::{BackupManifest, FORMAT_VERSION};
use crate::administration::infrastructure::data_dir_files::DataDirFiles;
use crate::administration::infrastructure::file_sink::{FileSink, partial_path};
use crate::http::state::{FixedClock, SequentialIds};

pub(crate) const KEY: [u8; 32] = [3; 32];

#[derive(Default)]
pub(crate) struct FakeSnapshot {
    pub latest_migration: i64,
    pub imports: Mutex<usize>,
}

impl DatabaseSnapshot for FakeSnapshot {
    fn export(
        &self,
    ) -> impl Future<Output = Result<(BackupManifest, Vec<TableDump>), BackupError>> + Send {
        let manifest = BackupManifest {
            format_version: FORMAT_VERSION,
            created_at: datetime!(2026-11-11 12:00 UTC),
            latest_migration: self.latest_migration,
            tables: vec!["accounts".to_owned()],
        };
        let dump = TableDump {
            table: "accounts".to_owned(),
            copy_binary: vec![9; 256 * 1024],
        };
        ready(Ok((manifest, vec![dump])))
    }

    fn import(
        &self,
        _: &BackupManifest,
        _: Vec<TableDump>,
    ) -> impl Future<Output = Result<(), RestoreError>> + Send {
        *self.imports.lock().expect("trava") += 1;
        ready(Ok(()))
    }
}

#[derive(Default)]
pub(crate) struct MemoryLog(pub Mutex<Vec<(String, u64, OffsetDateTime)>>);

impl BackupLog for MemoryLog {
    fn record(
        &self,
        _: Uuid,
        name: &str,
        size: u64,
        at: OffsetDateTime,
    ) -> impl Future<Output = Result<(), BackupError>> + Send {
        self.0
            .lock()
            .expect("trava")
            .push((name.to_owned(), size, at));
        ready(Ok(()))
    }

    fn last_finished_at(
        &self,
    ) -> impl Future<Output = Result<Option<OffsetDateTime>, BackupError>> + Send {
        ready(Ok(self.0.lock().expect("trava").last().map(|r| r.2)))
    }
}

/// Escritor que falha com `StorageFull` depois de 1 KiB, como um disco cheio.
struct FullDisk(usize);

impl Write for FullDisk {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0 += data.len();
        if self.0 > 1024 {
            Err(io::ErrorKind::StorageFull.into())
        } else {
            Ok(data.len())
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) struct FullDiskSink;

impl BackupFileSink for FullDiskSink {
    fn create_partial(&self, out: &Path) -> io::Result<Box<dyn Write + Send>> {
        std::fs::write(partial_path(out), b"")?;
        Ok(Box::new(FullDisk(0)))
    }

    fn commit(&self, out: &Path) -> io::Result<u64> {
        FileSink.commit(out)
    }

    fn discard(&self, out: &Path) {
        FileSink.discard(out);
    }
}

pub(crate) async fn backup_with<F: BackupFileSink>(
    sink: &F,
    root: &Path,
    out: &Path,
    log: &MemoryLog,
) -> Result<BackupSummary, BackupError> {
    let files = DataDirFiles {
        root: root.to_path_buf(),
        exclude: None,
    };
    let clock = FixedClock::new(datetime!(2026-11-11 13:00 UTC));
    let ids = SequentialIds::new(1);
    let snapshot = FakeSnapshot::default();
    let backup = CreateBackup {
        snapshot: &snapshot,
        log,
        sink,
        files: &files,
        clock: &clock,
        ids: &ids,
        key: KEY,
    };
    backup.run(out).await
}
