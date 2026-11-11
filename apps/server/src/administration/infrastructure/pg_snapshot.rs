//! Exportação e importação das tabelas com `COPY` binário, cada uma numa transação.

use futures_util::TryStreamExt;
use sqlx::{PgConnection, PgPool};

use crate::administration::application::ports::{DatabaseSnapshot, TableDump};
use crate::administration::application::{BackupError, RestoreError};
use crate::administration::domain::backup_manifest::{BackupManifest, FORMAT_VERSION};
use crate::administration::domain::table_order::order_tables;
use crate::http::state::Clock;

pub struct PgSnapshot<'a> {
    pub pool: PgPool,
    pub clock: &'a dyn Clock,
}

/// Tabelas de `public` e as chaves estrangeiras `(filha, pai)`, só do catálogo do banco.
async fn catalog(
    db: &mut PgConnection,
) -> Result<(Vec<String>, Vec<(String, String)>), sqlx::Error> {
    let tables = sqlx::query_scalar!(
        r#"select c.relname::text as "name!" from pg_class c
           join pg_namespace n on n.oid = c.relnamespace
           where n.nspname = 'public' and c.relkind = 'r' and c.relname <> '_sqlx_migrations'
           order by 1"#
    )
    .fetch_all(&mut *db)
    .await?;
    let keys = sqlx::query!(
        r#"select child.relname::text as "child!", parent.relname::text as "parent!"
           from pg_constraint co
           join pg_class child on child.oid = co.conrelid
           join pg_class parent on parent.oid = co.confrelid
           join pg_namespace n on n.oid = child.relnamespace
           where co.contype = 'f' and n.nspname = 'public'"#
    )
    .fetch_all(&mut *db)
    .await?
    .into_iter()
    .map(|row| (row.child, row.parent))
    .collect();
    Ok((tables, keys))
}

/// O nome vem só do catálogo; as aspas protegem nomes com maiúsculas ([project/security-09]).
fn quoted(table: &str) -> String {
    format!("\"{}\"", table.replace('"', "\"\""))
}

impl DatabaseSnapshot for PgSnapshot<'_> {
    async fn export(&self) -> Result<(BackupManifest, Vec<TableDump>), BackupError> {
        let db_error = |e: sqlx::Error| BackupError::Database(e.to_string());
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        sqlx::query!("set transaction isolation level repeatable read, read only")
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        let (tables, keys) = catalog(&mut tx).await.map_err(db_error)?;
        let ordered =
            order_tables(&tables, &keys).map_err(|e| BackupError::Database(e.to_string()))?;
        let latest_migration = sqlx::query_scalar!("select max(version) from _sqlx_migrations")
            .fetch_one(&mut *tx)
            .await
            .map_err(db_error)?
            .unwrap_or_default();
        let mut dumps = Vec::with_capacity(ordered.len());
        for table in &ordered {
            let statement = format!("COPY {} TO STDOUT (FORMAT binary)", quoted(table));
            let chunks: Vec<_> = tx
                .copy_out_raw(&statement)
                .await
                .map_err(db_error)?
                .try_collect()
                .await
                .map_err(db_error)?;
            dumps.push(TableDump {
                table: table.clone(),
                copy_binary: chunks.concat(),
            });
        }
        tx.commit().await.map_err(db_error)?;
        let manifest = BackupManifest {
            format_version: FORMAT_VERSION,
            created_at: self.clock.now(),
            latest_migration,
            tables: ordered,
        };
        Ok((manifest, dumps))
    }

    async fn import(
        &self,
        manifest: &BackupManifest,
        tables: Vec<TableDump>,
    ) -> Result<(), RestoreError> {
        let db_error = |e: sqlx::Error| RestoreError::Database(e.to_string());
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let (existing, _) = catalog(&mut tx).await.map_err(db_error)?;
        if let Some(unknown) = manifest.tables.iter().find(|t| !existing.contains(t)) {
            return Err(RestoreError::Database(format!(
                "tabela desconhecida: {unknown}"
            )));
        }
        let all: Vec<_> = existing.iter().map(|t| quoted(t)).collect();
        let truncate = format!("TRUNCATE {} RESTART IDENTITY CASCADE", all.join(", "));
        sqlx::query(&truncate)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        for name in &manifest.tables {
            let Some(dump) = tables.iter().find(|d| &d.table == name) else {
                return Err(RestoreError::Corrupted);
            };
            let statement = format!("COPY {} FROM STDIN (FORMAT binary)", quoted(name));
            let mut copy = tx.copy_in_raw(&statement).await.map_err(db_error)?;
            copy.send(dump.copy_binary.as_slice())
                .await
                .map_err(db_error)?;
            copy.finish().await.map_err(db_error)?;
        }
        tx.commit().await.map_err(db_error)
    }
}
