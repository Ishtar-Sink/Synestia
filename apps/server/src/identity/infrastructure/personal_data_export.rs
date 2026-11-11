//! Exportação dos dados pessoais: descobre as tabelas com `account_id` e monta JSON ou ZIP de CSV.

use std::collections::BTreeMap;
use std::io::Write;

use serde_json::{Map, Value, json};
use sqlx::PgPool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use super::account_repository::AccountRow;
use crate::identity::domain::errors::IdentityError;

/// Tabelas com `account_id` que não são dados de estudo e ficam fora da exportação.
const EXCLUDED_TABLES: [&str; 3] = ["sessions", "recovery_codes", "auth_throttles"];

pub struct PersonalDataExport {
    pub exported_at: String,
    pub account: Map<String, Value>,
    pub sections: BTreeMap<String, Vec<Map<String, Value>>>,
}

fn internal(error: impl std::fmt::Display) -> IdentityError {
    IdentityError::Internal(error.to_string())
}

/// # Errors
///
/// `Storage` quando uma consulta falha.
pub async fn collect(
    db: &PgPool,
    account: &AccountRow,
    now: OffsetDateTime,
) -> Result<PersonalDataExport, IdentityError> {
    let exported_at = now.format(&Rfc3339).map_err(internal)?;
    let created_at = account.created_at.format(&Rfc3339).map_err(internal)?;
    let account_json = json!({
        "name": account.name,
        "email": account.email,
        "time_zone": account.time_zone,
        "target_exam_name": account.target_exam_name,
        "target_date": account.target_date.map(|d| d.to_string()),
        "created_at": created_at,
    });
    let mut sections = BTreeMap::new();
    for table in study_tables(db).await? {
        sections.insert(table.clone(), rows_of(db, &table, account.id).await?);
    }
    Ok(PersonalDataExport {
        exported_at,
        account: account_json.as_object().cloned().unwrap_or_default(),
        sections,
    })
}

async fn study_tables(db: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    let names: Vec<String> = sqlx::query_scalar(
        "select c.table_name::text from information_schema.columns c
         join information_schema.tables t
           on t.table_schema = c.table_schema and t.table_name = c.table_name
         where c.table_schema = 'public' and c.column_name = 'account_id'
           and c.data_type = 'uuid' and t.table_type = 'BASE TABLE'
         order by c.table_name",
    )
    .fetch_all(db)
    .await?;
    Ok(names
        .into_iter()
        .filter(|n| !EXCLUDED_TABLES.contains(&n.as_str()))
        .collect())
}

async fn rows_of(
    db: &PgPool,
    table: &str,
    account_id: Uuid,
) -> Result<Vec<Map<String, Value>>, sqlx::Error> {
    let quoted: String = sqlx::query_scalar("select quote_ident($1)")
        .bind(table)
        .fetch_one(db)
        .await?;
    let sql = format!("select to_jsonb(t) from public.{quoted} t where t.account_id = $1");
    let rows: Vec<Value> = sqlx::query_scalar(&sql)
        .bind(account_id)
        .fetch_all(db)
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| match row {
            Value::Object(map) => Some(map),
            _ => None,
        })
        .collect())
}

impl PersonalDataExport {
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "exported_at": self.exported_at,
            "account": self.account,
            "sections": self.sections,
        })
    }

    /// ZIP com `account.csv` e um `<tabela>.csv` por seção.
    ///
    /// # Errors
    ///
    /// `Internal` quando a escrita do ZIP ou do CSV falha.
    pub fn to_csv_zip(&self) -> Result<Vec<u8>, IdentityError> {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        let mut files = vec![("account".to_owned(), vec![self.account.clone()])];
        files.extend(self.sections.iter().map(|(k, v)| (k.clone(), v.clone())));
        for (name, rows) in files {
            zip.start_file(format!("{name}.csv"), options)
                .map_err(internal)?;
            zip.write_all(&csv_bytes(&rows)?).map_err(internal)?;
        }
        Ok(zip.finish().map_err(internal)?.into_inner())
    }
}

fn cell(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
    }
}

fn csv_bytes(rows: &[Map<String, Value>]) -> Result<Vec<u8>, IdentityError> {
    let mut columns: Vec<&String> = rows.iter().flat_map(Map::keys).collect();
    columns.sort();
    columns.dedup();
    let mut writer = csv::Writer::from_writer(Vec::new());
    if !columns.is_empty() {
        writer.write_record(&columns).map_err(internal)?;
    }
    for row in rows {
        writer
            .write_record(columns.iter().map(|c| cell(row.get(*c))))
            .map_err(internal)?;
    }
    writer.into_inner().map_err(internal)
}
