//! Itens gravados no catálogo, como os outros contextos os recebem.

use std::collections::{BTreeMap, HashMap};
use std::hash::BuildHasher;

use serde_json::Value;
use uuid::Uuid;

use super::package::{ItemOrigin, Manifest, QuestionOption, SolutionLine, SupportText};
use super::provenance::Provenance;

/// Procedência gravada: fonte e licença sempre presentes; o ano pode faltar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredOrigin {
    pub source: String,
    pub year: Option<i16>,
    pub license: String,
    pub provenance: Provenance,
}

impl StoredOrigin {
    /// Fonte e licença do item, ou as do manifesto quando o item não traz as próprias (RF-13).
    #[must_use]
    pub fn resolve(origin: &ItemOrigin, manifest: &Manifest) -> Self {
        Self {
            source: origin
                .source
                .clone()
                .unwrap_or_else(|| manifest.source.clone()),
            year: origin.year,
            license: origin
                .license
                .clone()
                .unwrap_or_else(|| manifest.license.clone()),
            provenance: origin.provenance,
        }
    }
}

/// Os blocos da lição com o `src` de cada mídia trocado pelo endereço da mídia gravada.
#[must_use]
pub fn media_api_blocks<S: BuildHasher>(
    blocks: &[Value],
    media: &HashMap<&str, Uuid, S>,
) -> Vec<Value> {
    blocks
        .iter()
        .map(|block| {
            let mut block = block.clone();
            if block.get("type").and_then(Value::as_str) == Some("media")
                && let Some(id) = block
                    .get("src")
                    .and_then(Value::as_str)
                    .and_then(|src| media.get(src))
            {
                block["src"] = Value::String(format!("/api/v1/media/{id}"));
            }
            block
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct Lesson {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub title: String,
    pub blocks: Vec<Value>,
    pub block_count: i32,
    pub origin: StoredOrigin,
}

/// Questão sem o gabarito, que só sai pelo `answer_key`.
#[derive(Debug, Clone)]
pub struct Question {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub statement: String,
    pub options: Vec<QuestionOption>,
    pub hints: Option<Vec<String>>,
    pub solution_lines: Vec<SolutionLine>,
    pub origin: StoredOrigin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerKey {
    /// Uma letra de `A` a `E`.
    pub answer: char,
    pub topic_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct TopicSummary {
    pub id: Uuid,
    pub title: String,
    pub summary: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ThemeSummary {
    pub id: Uuid,
    pub title: String,
    pub topics: Vec<TopicSummary>,
}

#[derive(Debug, Clone)]
pub struct LessonSummary {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub title: String,
    pub block_count: i32,
}

#[derive(Debug, Clone)]
pub struct Topic {
    pub id: Uuid,
    pub title: String,
    pub summary: Option<String>,
    pub lessons: Vec<LessonSummary>,
    pub question_ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub struct Card {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub front: String,
    pub back: String,
    pub origin: StoredOrigin,
}

#[derive(Debug, Clone)]
pub struct MockExamQuestion {
    pub question_id: Uuid,
    pub area: String,
}

#[derive(Debug, Clone)]
pub struct MockExam {
    pub id: Uuid,
    pub title: String,
    pub duration_minutes: i32,
    pub area_weights: BTreeMap<String, f64>,
    /// Em ordem de aplicação.
    pub questions: Vec<MockExamQuestion>,
    pub origin: StoredOrigin,
}

#[derive(Debug, Clone)]
pub struct EssayPrompt {
    pub id: Uuid,
    pub title: String,
    pub prompt: String,
    pub support_texts: Vec<SupportText>,
    pub min_lines: i32,
    pub max_lines: i32,
    pub origin: StoredOrigin,
}

#[derive(Debug, Clone)]
pub struct MediaAsset {
    pub id: Uuid,
    pub stored_name: String,
    pub content_type: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn media_src_becomes_the_api_url() {
        let id = Uuid::nil();
        let media = HashMap::from([("media/a.webp", id)]);
        let blocks = vec![
            json!({ "type": "media", "kind": "image", "src": "media/a.webp", "alt": "A" }),
            json!({ "type": "step", "body": "src: media/a.webp" }),
        ];

        let rewritten = media_api_blocks(&blocks, &media);

        assert_eq!(rewritten[0]["src"], format!("/api/v1/media/{id}"));
        assert_eq!(rewritten[1], blocks[1]);
    }
}
