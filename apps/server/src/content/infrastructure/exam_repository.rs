//! Queries do catálogo para revisão, simulado e redação: cartões, simulados e propostas.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use std::collections::BTreeMap;

use sqlx::PgPool;
use uuid::Uuid;

use super::catalog_repository::{from_json, origin};
use crate::content::domain::catalog::{Card, EssayPrompt, MockExam, MockExamQuestion};

pub async fn topic_cards(db: &PgPool, topic_id: Uuid) -> Result<Vec<Card>, sqlx::Error> {
    let rows = sqlx::query!(
        "select id, topic_id, front, back, source, year, license, provenance
         from cards where topic_id = $1 order by item_key",
        topic_id
    )
    .fetch_all(db)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(Card {
                id: row.id,
                topic_id: row.topic_id,
                front: row.front,
                back: row.back,
                origin: origin(row.source, row.year, row.license, &row.provenance)?,
            })
        })
        .collect()
}

pub async fn get_mock_exam(db: &PgPool, id: Uuid) -> Result<Option<MockExam>, sqlx::Error> {
    let Some(row) = sqlx::query!(
        r#"select id, title, duration_minutes, area_weights::text as "area_weights!", source,
                  year, license, provenance
           from mock_exams where id = $1"#,
        id
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    let questions = sqlx::query!(
        "select question_id, area from mock_exam_questions
         where mock_exam_id = $1 order by position",
        id
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|q| MockExamQuestion {
        question_id: q.question_id,
        area: q.area,
    })
    .collect();
    let area_weights: BTreeMap<String, f64> = from_json(&row.area_weights)?;
    Ok(Some(MockExam {
        id: row.id,
        title: row.title,
        duration_minutes: row.duration_minutes,
        area_weights,
        questions,
        origin: origin(row.source, row.year, row.license, &row.provenance)?,
    }))
}

pub async fn get_essay_prompt(db: &PgPool, id: Uuid) -> Result<Option<EssayPrompt>, sqlx::Error> {
    let Some(row) = sqlx::query!(
        r#"select id, title, prompt, support_texts::text as support_texts, min_lines, max_lines,
                  source, year, license, provenance
           from essay_prompts where id = $1"#,
        id
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    Ok(Some(EssayPrompt {
        id: row.id,
        title: row.title,
        prompt: row.prompt,
        support_texts: row
            .support_texts
            .as_deref()
            .map(from_json)
            .transpose()?
            .unwrap_or_default(),
        min_lines: row.min_lines,
        max_lines: row.max_lines,
        origin: origin(row.source, row.year, row.license, &row.provenance)?,
    }))
}
