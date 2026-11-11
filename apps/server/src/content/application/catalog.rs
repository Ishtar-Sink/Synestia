//! Catálogo para os outros contextos ([project/architecture-10]): só tipos do domínio.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use sqlx::PgPool;
use uuid::Uuid;

use crate::content::domain::catalog::{
    AnswerKey, Card, EssayPrompt, Lesson, LessonSummary, MediaAsset, MockExam, Question,
    ThemeSummary, Topic,
};
use crate::content::infrastructure::{catalog_repository as repo, exam_repository as exams};

pub async fn list_themes(db: &PgPool) -> Result<Vec<ThemeSummary>, sqlx::Error> {
    repo::list_themes(db).await
}

pub async fn get_topic(db: &PgPool, id: Uuid) -> Result<Option<Topic>, sqlx::Error> {
    repo::get_topic(db, id).await
}

pub async fn get_lesson(db: &PgPool, id: Uuid) -> Result<Option<Lesson>, sqlx::Error> {
    repo::get_lesson(db, id).await
}

/// A questão sem o gabarito.
pub async fn get_question(db: &PgPool, id: Uuid) -> Result<Option<Question>, sqlx::Error> {
    repo::get_question(db, id).await
}

/// O gabarito (`A` a `E`) e o tópico, para corrigir a resposta no servidor.
pub async fn answer_key(db: &PgPool, question_id: Uuid) -> Result<Option<AnswerKey>, sqlx::Error> {
    repo::answer_key(db, question_id).await
}

pub async fn topic_cards(db: &PgPool, topic_id: Uuid) -> Result<Vec<Card>, sqlx::Error> {
    exams::topic_cards(db, topic_id).await
}

/// Todas as lições na ordem de estudo: tema, tópico e lição.
pub async fn lessons_in_order(db: &PgPool) -> Result<Vec<LessonSummary>, sqlx::Error> {
    repo::lessons_in_order(db).await
}

/// O simulado com as questões em ordem e as áreas.
pub async fn get_mock_exam(db: &PgPool, id: Uuid) -> Result<Option<MockExam>, sqlx::Error> {
    exams::get_mock_exam(db, id).await
}

pub async fn get_essay_prompt(db: &PgPool, id: Uuid) -> Result<Option<EssayPrompt>, sqlx::Error> {
    exams::get_essay_prompt(db, id).await
}

pub async fn get_media(db: &PgPool, id: Uuid) -> Result<Option<MediaAsset>, sqlx::Error> {
    repo::get_media(db, id).await
}
