//! Corpos das leituras do catálogo: lição e questão, com fonte, ano, licença e procedência.

use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::content::domain::catalog::{Lesson, Question, StoredOrigin};
use crate::content::domain::provenance::Provenance;

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceDto {
    Authored,
    Imported,
    AiReviewed,
    AiUnreviewed,
}

impl From<Provenance> for ProvenanceDto {
    fn from(provenance: Provenance) -> Self {
        match provenance {
            Provenance::Authored => Self::Authored,
            Provenance::Imported => Self::Imported,
            Provenance::AiReviewed => Self::AiReviewed,
            Provenance::AiUnreviewed => Self::AiUnreviewed,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LessonDto {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub title: String,
    /// Blocos tipados conforme `lesson.schema.json`; o `src` da mídia já é `/api/v1/media/{id}`.
    #[schema(value_type = Vec<Object>)]
    pub blocks: Vec<Value>,
    pub block_count: i32,
    pub source: String,
    pub year: Option<i16>,
    pub license: String,
    pub provenance: ProvenanceDto,
}

impl From<Lesson> for LessonDto {
    fn from(lesson: Lesson) -> Self {
        let StoredOrigin {
            source,
            year,
            license,
            provenance,
        } = lesson.origin;
        Self {
            id: lesson.id,
            topic_id: lesson.topic_id,
            title: lesson.title,
            blocks: lesson.blocks,
            block_count: lesson.block_count,
            source,
            year,
            license,
            provenance: provenance.into(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QuestionOptionDto {
    /// `A` a `E`.
    pub id: String,
    pub text: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SolutionLineDto {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// A questão sem o gabarito.
#[derive(Debug, Serialize, ToSchema)]
pub struct QuestionDto {
    pub id: Uuid,
    pub topic_id: Uuid,
    pub statement: String,
    pub options: Vec<QuestionOptionDto>,
    pub hints: Option<Vec<String>>,
    pub solution_lines: Vec<SolutionLineDto>,
    pub source: String,
    pub year: Option<i16>,
    pub license: String,
    pub provenance: ProvenanceDto,
    /// Gerada por IA e ainda não revisada: a interface mostra o selo (RN-15).
    pub ai_unreviewed: bool,
}

impl From<Question> for QuestionDto {
    fn from(question: Question) -> Self {
        let StoredOrigin {
            source,
            year,
            license,
            provenance,
        } = question.origin;
        Self {
            id: question.id,
            topic_id: question.topic_id,
            statement: question.statement,
            options: question
                .options
                .into_iter()
                .map(|o| QuestionOptionDto {
                    id: o.id,
                    text: o.text,
                })
                .collect(),
            hints: question.hints,
            solution_lines: question
                .solution_lines
                .into_iter()
                .map(|l| SolutionLineDto {
                    text: l.text,
                    why: l.why,
                })
                .collect(),
            source,
            year,
            license,
            provenance: provenance.into(),
            ai_unreviewed: provenance.needs_flag(),
        }
    }
}
