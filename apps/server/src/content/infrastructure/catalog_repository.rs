//! Queries do catálogo, convertidas em tipos do domínio.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use serde::de::DeserializeOwned;
use sqlx::PgPool;
use uuid::Uuid;

use crate::content::domain::catalog::{
    AnswerKey, Lesson, LessonSummary, MediaAsset, Question, StoredOrigin, ThemeSummary, Topic,
    TopicSummary,
};
use crate::content::domain::provenance::Provenance;

pub(super) fn decode_error(error: impl std::error::Error + Send + Sync + 'static) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

pub(super) fn from_json<T: DeserializeOwned>(text: &str) -> Result<T, sqlx::Error> {
    serde_json::from_str(text).map_err(decode_error)
}

#[derive(Debug, thiserror::Error)]
#[error("procedência desconhecida: {0}")]
struct BadProvenance(String);

pub(super) fn origin(
    source: String,
    year: Option<i16>,
    license: String,
    provenance: &str,
) -> Result<StoredOrigin, sqlx::Error> {
    Ok(StoredOrigin {
        source,
        year,
        license,
        provenance: provenance
            .parse::<Provenance>()
            .map_err(|_| decode_error(BadProvenance(provenance.to_owned())))?,
    })
}

pub async fn get_lesson(db: &PgPool, id: Uuid) -> Result<Option<Lesson>, sqlx::Error> {
    let Some(row) = sqlx::query!(
        r#"select id, topic_id, title, blocks::text as "blocks!", block_count, source, year,
                  license, provenance
           from lessons where id = $1"#,
        id
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    Ok(Some(Lesson {
        id: row.id,
        topic_id: row.topic_id,
        title: row.title,
        blocks: from_json(&row.blocks)?,
        block_count: row.block_count,
        origin: origin(row.source, row.year, row.license, &row.provenance)?,
    }))
}

pub async fn get_question(db: &PgPool, id: Uuid) -> Result<Option<Question>, sqlx::Error> {
    let Some(row) = sqlx::query!(
        r#"select id, topic_id, statement, options::text as "options!", hints::text as hints,
                  solution_lines::text as "solution_lines!", source, year, license, provenance
           from questions where id = $1"#,
        id
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    Ok(Some(Question {
        id: row.id,
        topic_id: row.topic_id,
        statement: row.statement,
        options: from_json(&row.options)?,
        hints: row.hints.as_deref().map(from_json).transpose()?,
        solution_lines: from_json(&row.solution_lines)?,
        origin: origin(row.source, row.year, row.license, &row.provenance)?,
    }))
}

pub async fn answer_key(db: &PgPool, question_id: Uuid) -> Result<Option<AnswerKey>, sqlx::Error> {
    let row = sqlx::query!(
        "select answer, topic_id from questions where id = $1",
        question_id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.and_then(|row| {
        row.answer.chars().next().map(|answer| AnswerKey {
            answer,
            topic_id: row.topic_id,
        })
    }))
}

pub async fn list_themes(db: &PgPool) -> Result<Vec<ThemeSummary>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select th.id as theme_id, th.title as theme_title, tp.id as topic_id,
                  tp.title as topic_title, tp.summary
           from themes th
           join content_packages p on p.id = th.package_id
           join topics tp on tp.theme_id = th.id
           order by p.imported_at, th.position, th.item_key, tp.position, tp.item_key"#
    )
    .fetch_all(db)
    .await?;
    let mut themes: Vec<ThemeSummary> = Vec::new();
    for row in rows {
        let topic = TopicSummary {
            id: row.topic_id,
            title: row.topic_title,
            summary: row.summary,
        };
        match themes.last_mut() {
            Some(theme) if theme.id == row.theme_id => theme.topics.push(topic),
            _ => themes.push(ThemeSummary {
                id: row.theme_id,
                title: row.theme_title,
                topics: vec![topic],
            }),
        }
    }
    Ok(themes)
}

pub async fn get_topic(db: &PgPool, id: Uuid) -> Result<Option<Topic>, sqlx::Error> {
    let Some(topic) = sqlx::query!("select id, title, summary from topics where id = $1", id)
        .fetch_optional(db)
        .await?
    else {
        return Ok(None);
    };
    let lessons = sqlx::query_as!(
        LessonSummary,
        "select id, topic_id, title, block_count from lessons
         where topic_id = $1 order by position, item_key",
        id
    )
    .fetch_all(db)
    .await?;
    let question_ids = sqlx::query_scalar!(
        "select id from questions where topic_id = $1 order by item_key",
        id
    )
    .fetch_all(db)
    .await?;
    Ok(Some(Topic {
        id: topic.id,
        title: topic.title,
        summary: topic.summary,
        lessons,
        question_ids,
    }))
}

pub async fn lessons_in_order(db: &PgPool) -> Result<Vec<LessonSummary>, sqlx::Error> {
    sqlx::query_as!(
        LessonSummary,
        "select l.id, l.topic_id, l.title, l.block_count
         from lessons l
         join topics tp on tp.id = l.topic_id
         join themes th on th.id = tp.theme_id
         join content_packages p on p.id = th.package_id
         order by p.imported_at, th.position, th.item_key, tp.position, tp.item_key,
                  l.position, l.item_key"
    )
    .fetch_all(db)
    .await
}

pub async fn get_media(db: &PgPool, id: Uuid) -> Result<Option<MediaAsset>, sqlx::Error> {
    sqlx::query_as!(
        MediaAsset,
        "select id, stored_name, content_type from media_assets where id = $1",
        id
    )
    .fetch_optional(db)
    .await
}
