//! Inserções dos itens do pacote: lições, questões, cartões e propostas de redação.

use std::collections::HashMap;

use sqlx::{Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::content::domain::catalog::{StoredOrigin, media_api_blocks};
use crate::content::domain::package::ParsedPackage;
use crate::http::state::IdGenerator;

/// As chaves do pacote já resolvidas para os UUIDs gravados.
pub struct ItemKeys<'a> {
    pub package_id: Uuid,
    pub topics: &'a HashMap<&'a str, Uuid>,
    pub media: &'a HashMap<&'a str, Uuid>,
}

impl ItemKeys<'_> {
    pub(super) fn topic(&self, key: &str) -> Result<Uuid, sqlx::Error> {
        self.topics
            .get(key)
            .copied()
            .ok_or(sqlx::Error::RowNotFound)
    }
}

pub(super) fn json_text(value: &impl serde::Serialize) -> Result<String, sqlx::Error> {
    serde_json::to_string(value).map_err(|error| sqlx::Error::Encode(Box::new(error)))
}

/// Insere lições, questões, cartões e propostas, e devolve o id de cada questão pela chave.
///
/// # Errors
///
/// O erro do sqlx.
pub async fn insert_items(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    keys: &ItemKeys<'_>,
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
) -> Result<HashMap<String, Uuid>, sqlx::Error> {
    insert_lessons(tx, package, keys, ids, now).await?;
    let questions = insert_questions(tx, package, keys, ids, now).await?;
    insert_cards(tx, package, keys, ids, now).await?;
    insert_essays(tx, package, keys, ids, now).await?;
    Ok(questions)
}

async fn insert_lessons(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    keys: &ItemKeys<'_>,
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    let manifest = &package.manifest;
    for lesson in &package.lessons {
        let origin = StoredOrigin::resolve(&lesson.doc.origin, manifest);
        let blocks = media_api_blocks(&lesson.doc.blocks, keys.media);
        let block_count = i32::try_from(blocks.len()).unwrap_or(i32::MAX);
        sqlx::query!(
            "insert into lessons
                (id, topic_id, item_key, title, blocks, block_count, position, source, year,
                 license, provenance, created_at, updated_at)
             values ($1, $2, $3, $4, $5::text::jsonb, $6, $7, $8, $9, $10, $11, $12, $12)",
            ids.new_id(),
            keys.topic(&lesson.doc.topic)?,
            lesson.doc.id,
            lesson.doc.title,
            json_text(&blocks)?,
            block_count,
            lesson.doc.order,
            origin.source,
            origin.year,
            origin.license,
            origin.provenance.as_str(),
            now
        )
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}

async fn insert_questions(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    keys: &ItemKeys<'_>,
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
) -> Result<HashMap<String, Uuid>, sqlx::Error> {
    let manifest = &package.manifest;
    let mut question_ids: HashMap<String, Uuid> = HashMap::new();
    for question in &package.questions {
        let origin = StoredOrigin::resolve(&question.doc.origin, manifest);
        let question_id = ids.new_id();
        let hints = question.doc.hints.as_ref().map(json_text).transpose()?;
        sqlx::query!(
            "insert into questions
                (id, topic_id, item_key, statement, options, answer, hints, solution_lines,
                 source, year, license, provenance, created_at, updated_at)
             values ($1, $2, $3, $4, $5::text::jsonb, $6, $7::text::jsonb, $8::text::jsonb,
                     $9, $10, $11, $12, $13, $13)",
            question_id,
            keys.topic(&question.doc.topic)?,
            question.doc.id,
            question.doc.statement,
            json_text(&question.doc.options)?,
            question.doc.answer,
            hints,
            json_text(&question.doc.solution_lines)?,
            origin.source,
            origin.year,
            origin.license,
            origin.provenance.as_str(),
            now
        )
        .execute(&mut **tx)
        .await?;
        question_ids.insert(question.doc.id.clone(), question_id);
    }

    Ok(question_ids)
}

async fn insert_cards(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    keys: &ItemKeys<'_>,
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    let manifest = &package.manifest;
    for card in &package.cards {
        let origin = StoredOrigin::resolve(&card.doc.origin, manifest);
        sqlx::query!(
            "insert into cards
                (id, topic_id, item_key, front, back, source, year, license, provenance,
                 created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)",
            ids.new_id(),
            keys.topic(&card.doc.topic)?,
            card.doc.id,
            card.doc.front,
            card.doc.back,
            origin.source,
            origin.year,
            origin.license,
            origin.provenance.as_str(),
            now
        )
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}

async fn insert_essays(
    tx: &mut Transaction<'_, Postgres>,
    package: &ParsedPackage,
    keys: &ItemKeys<'_>,
    ids: &dyn IdGenerator,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    let manifest = &package.manifest;
    for essay in &package.essays {
        let origin = StoredOrigin::resolve(&essay.doc.origin, manifest);
        sqlx::query!(
            "insert into essay_prompts
                (id, package_id, item_key, title, prompt, support_texts, min_lines, max_lines,
                 source, year, license, provenance, created_at, updated_at)
             values ($1, $2, $3, $4, $5, $6::text::jsonb, $7, $8, $9, $10, $11, $12, $13, $13)",
            ids.new_id(),
            keys.package_id,
            essay.doc.id,
            essay.doc.title,
            essay.doc.prompt,
            json_text(&essay.doc.support_texts)?,
            essay.doc.min_lines,
            essay.doc.max_lines,
            origin.source,
            origin.year,
            origin.license,
            origin.provenance.as_str(),
            now
        )
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}
