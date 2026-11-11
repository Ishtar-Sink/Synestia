//! Tipos do pacote lido, já validado pelo schema.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::provenance::Provenance;

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub schema_version: String,
    pub package_id: String,
    pub version: String,
    pub title: String,
    pub license: String,
    pub source: String,
}

/// Procedência declarada no item; fonte e licença ausentes vêm do manifesto (RF-13).
#[derive(Debug, Clone, Deserialize)]
pub struct ItemOrigin {
    pub provenance: Provenance,
    pub source: Option<String>,
    pub year: Option<i16>,
    pub license: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeDoc {
    pub id: String,
    pub title: String,
    pub order: i32,
    pub topics: Vec<TopicDoc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TopicDoc {
    pub id: String,
    pub title: String,
    pub summary: Option<String>,
    pub order: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LessonDoc {
    pub id: String,
    pub topic: String,
    pub title: String,
    pub order: i32,
    /// Blocos tipados, guardados como vieram do pacote (o schema já conferiu cada tipo).
    pub blocks: Vec<Value>,
    #[serde(flatten)]
    pub origin: ItemOrigin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionOption {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SolutionLine {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuestionDoc {
    pub id: String,
    pub topic: String,
    pub statement: String,
    pub options: Vec<QuestionOption>,
    pub answer: String,
    pub hints: Option<Vec<String>>,
    pub solution_lines: Vec<SolutionLine>,
    #[serde(flatten)]
    pub origin: ItemOrigin,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CardDoc {
    pub id: String,
    pub topic: String,
    pub front: String,
    pub back: String,
    #[serde(flatten)]
    pub origin: ItemOrigin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportText {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EssayDoc {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub support_texts: Vec<SupportText>,
    pub min_lines: i32,
    pub max_lines: i32,
    #[serde(flatten)]
    pub origin: ItemOrigin,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MockExamEntry {
    pub question: String,
    pub area: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MockExamDoc {
    pub id: String,
    pub title: String,
    pub duration_minutes: i32,
    pub questions: Vec<MockExamEntry>,
    pub area_weights: BTreeMap<String, f64>,
    #[serde(flatten)]
    pub origin: ItemOrigin,
}

/// Arquivo de mídia do pacote, ainda não inspecionado.
#[derive(Debug, Clone)]
pub struct MediaFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Um item com o caminho do arquivo de onde veio, para citar nos erros.
#[derive(Debug, Clone)]
pub struct Item<T> {
    pub path: String,
    pub doc: T,
}

#[derive(Debug, Clone)]
pub struct ParsedPackage {
    pub manifest: Manifest,
    pub themes: Vec<Item<ThemeDoc>>,
    pub lessons: Vec<Item<LessonDoc>>,
    pub questions: Vec<Item<QuestionDoc>>,
    pub cards: Vec<Item<CardDoc>>,
    pub essays: Vec<Item<EssayDoc>>,
    pub mock_exams: Vec<Item<MockExamDoc>>,
    pub media: Vec<MediaFile>,
}
