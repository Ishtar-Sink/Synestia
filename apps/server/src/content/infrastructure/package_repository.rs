//! Inserções do pacote, da mídia, dos temas, dos tópicos e dos simulados numa transação.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use std::collections::HashMap;

use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

use super::item_repository::{ItemKeys, insert_items, json_text};
use crate::content::domain::catalog::StoredOrigin;
use crate::content::domain::package::ParsedPackage;
use crate::http::state::IdGenerator;

/// Mídia já inspecionada, com o nome gerado pelo servidor.
#[derive(Debug, Clone)]
pub struct StoredMedia {
    pub id: Uuid,
    pub package_path: String,
    pub stored_name: String,
    pub content_type: &'static str,
    pub byte_size: i32,
}

pub async fn package_exists(db: &PgPool, key: &str, version: &str) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_scalar!(
        r#"select exists(select 1 from content_packages where package_key = $1 and version = $2) as "exists!""#,
        key,
        version
    )
    .fetch_one(db)
    .await?;
    Ok(row)
}

pub async fn insert_package(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    media: &[StoredMedia],
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
) -> Result<Uuid, sqlx::Error> {
    let manifest = &package.manifest;
    let package_id = ids.new_id();
    sqlx::query!(
        "insert into content_packages
            (id, package_key, version, schema_version, title, license, source, imported_at,
             created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $8, $8)",
        package_id,
        manifest.package_id,
        manifest.version,
        manifest.schema_version,
        manifest.title,
        manifest.license,
        manifest.source,
        now
    )
    .execute(&mut **tx)
    .await?;

    let mut media_ids: HashMap<&str, Uuid> = HashMap::new();
    for file in media {
        sqlx::query!(
            "insert into media_assets
                (id, package_id, package_path, stored_name, content_type, byte_size, created_at,
                 updated_at)
             values ($1, $2, $3, $4, $5, $6, $7, $7)",
            file.id,
            package_id,
            file.package_path,
            file.stored_name,
            file.content_type,
            file.byte_size,
            now
        )
        .execute(&mut **tx)
        .await?;
        media_ids.insert(file.package_path.as_str(), file.id);
    }

    let mut topic_ids: HashMap<&str, Uuid> = HashMap::new();
    for theme in &package.themes {
        let theme_id = ids.new_id();
        sqlx::query!(
            "insert into themes (id, package_id, item_key, title, position, created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6, $6)",
            theme_id,
            package_id,
            theme.doc.id,
            theme.doc.title,
            theme.doc.order,
            now
        )
        .execute(&mut **tx)
        .await?;
        for topic in &theme.doc.topics {
            let topic_id = ids.new_id();
            sqlx::query!(
                "insert into topics
                    (id, theme_id, item_key, title, summary, position, created_at, updated_at)
                 values ($1, $2, $3, $4, $5, $6, $7, $7)",
                topic_id,
                theme_id,
                topic.id,
                topic.title,
                topic.summary,
                topic.order,
                now
            )
            .execute(&mut **tx)
            .await?;
            topic_ids.insert(topic.id.as_str(), topic_id);
        }
    }
    let keys = ItemKeys {
        package_id,
        topics: &topic_ids,
        media: &media_ids,
    };
    let questions = insert_items(tx, package, &keys, ids, now).await?;
    insert_mock_exams(tx, package, &keys, ids, now, &questions).await?;

    Ok(package_id)
}

async fn insert_mock_exams(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    keys: &ItemKeys<'_>,
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
    questions: &HashMap<String, Uuid>,
) -> Result<(), sqlx::Error> {
    let manifest = &package.manifest;
    for exam in &package.mock_exams {
        let origin = StoredOrigin::resolve(&exam.doc.origin, manifest);
        let exam_id = ids.new_id();
        sqlx::query!(
            "insert into mock_exams
                (id, package_id, item_key, title, duration_minutes, area_weights, source, year,
                 license, provenance, created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6::text::jsonb, $7, $8, $9, $10, $11, $11)",
            exam_id,
            keys.package_id,
            exam.doc.id,
            exam.doc.title,
            exam.doc.duration_minutes,
            json_text(&exam.doc.area_weights)?,
            origin.source,
            origin.year,
            origin.license,
            origin.provenance.as_str(),
            now
        )
        .execute(&mut **tx)
        .await?;
        for (position, entry) in exam.doc.questions.iter().enumerate() {
            let question_id = questions
                .get(&entry.question)
                .copied()
                .ok_or(sqlx::Error::RowNotFound)?;
            sqlx::query!(
                "insert into mock_exam_questions
                    (id, mock_exam_id, question_id, position, area, created_at, updated_at)
                 values ($1, $2, $3, $4, $5, $6, $6)",
                ids.new_id(),
                exam_id,
                question_id,
                i32::try_from(position).unwrap_or(i32::MAX),
                entry.area,
                now
            )
            .execute(&mut **tx)
            .await?;
        }
    }

    Ok(())
}
