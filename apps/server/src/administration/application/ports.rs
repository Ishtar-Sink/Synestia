//! Portas da administração, implementadas pela infraestrutura e trocadas por falsos nos testes.
//!
//! Os métodos assíncronos devolvem `impl Future + Send`, para os futuros cruzarem `tokio::spawn`.

use std::future::Future;
use std::io::{self, Write};
use std::path::Path;

use time::OffsetDateTime;
use uuid::Uuid;

use super::{BackupError, RestoreError};
use crate::administration::domain::backup_manifest::BackupManifest;

/// O `COPY ... (FORMAT binary)` de uma tabela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableDump {
    pub table: String,
    pub copy_binary: Vec<u8>,
}

pub trait DatabaseSnapshot: Sync {
    fn export(
        &self,
    ) -> impl Future<Output = Result<(BackupManifest, Vec<TableDump>), BackupError>> + Send;

    fn import(
        &self,
        manifest: &BackupManifest,
        tables: Vec<TableDump>,
    ) -> impl Future<Output = Result<(), RestoreError>> + Send;
}

pub trait BackupLog: Sync {
    fn record(
        &self,
        id: Uuid,
        file_name: &str,
        size_bytes: u64,
        finished_at: OffsetDateTime,
    ) -> impl Future<Output = Result<(), BackupError>> + Send;

    fn last_finished_at(
        &self,
    ) -> impl Future<Output = Result<Option<OffsetDateTime>, BackupError>> + Send;
}

/// Destino do arquivo: grava em `<out>.partial` e só troca pelo nome final no `commit`.
pub trait BackupFileSink: Sync {
    /// # Errors
    ///
    /// Erro ao criar o arquivo provisório.
    fn create_partial(&self, out: &Path) -> io::Result<Box<dyn Write + Send>>;

    /// Troca o provisório pelo nome final e devolve o tamanho gravado.
    ///
    /// # Errors
    ///
    /// Erro ao sincronizar ou renomear.
    fn commit(&self, out: &Path) -> io::Result<u64>;

    fn discard(&self, out: &Path);
}
