//! Testes das referências entre itens e o pacote consistente usado por outros testes.

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::*;
use crate::content::domain::package::{Manifest, MediaFile, MockExamEntry};

fn item<T: DeserializeOwned>(path: &str, doc: Value) -> Item<T> {
    Item {
        path: path.to_owned(),
        doc: serde_json::from_value(doc).expect("documento de teste"),
    }
}

fn question(id: &str, topic: &str) -> Item<crate::content::domain::package::QuestionDoc> {
    let options: Vec<_> = ["A", "B", "C", "D", "E"]
        .iter()
        .map(|l| json!({ "id": l, "text": l }))
        .collect();
    item(
        &format!("questions/{id}.yaml"),
        json!({
            "id": id, "topic": topic, "statement": "Quanto é 2 + 2?", "options": options,
            "answer": "A", "solution_lines": [{ "text": "4" }], "provenance": "authored"
        }),
    )
}

/// Pacote pequeno e consistente, usado também pelos testes do relatório.
pub(crate) fn consistent_package() -> ParsedPackage {
    let manifest: Manifest = serde_json::from_value(json!({
        "schema_version": "1.0.0", "package_id": "exemplo", "version": "1.0.0",
        "title": "Exemplo", "license": "CC-BY-4.0", "source": "Autoral"
    }))
    .expect("manifesto");
    ParsedPackage {
        manifest,
        themes: vec![item(
            "themes/matematica.yaml",
            json!({
                "id": "matematica", "title": "Matemática", "order": 0,
                "topics": [{ "id": "divisao", "title": "Divisão", "order": 0 }]
            }),
        )],
        lessons: vec![item(
            "lessons/divisao-na-chave.yaml",
            json!({
                "id": "divisao-na-chave", "topic": "divisao", "title": "Divisão na chave",
                "order": 0, "provenance": "authored",
                "blocks": [
                    { "type": "step", "body": "Monte a conta." },
                    { "type": "media", "kind": "image", "src": "media/tabuada.webp", "alt": "Tabuada" }
                ]
            }),
        )],
        questions: vec![question("divisao-001", "divisao")],
        cards: vec![item(
            "cards/divisao-001.yaml",
            json!({
                "id": "divisao-001", "topic": "divisao", "front": "Frente", "back": "Verso",
                "provenance": "authored"
            }),
        )],
        essays: vec![],
        mock_exams: vec![item(
            "mock-exams/simulado.yaml",
            json!({
                "id": "simulado", "title": "Simulado", "duration_minutes": 20,
                "questions": [{ "question": "divisao-001", "area": "matematica" }],
                "area_weights": { "matematica": 1.0 }, "provenance": "authored"
            }),
        )],
        media: vec![MediaFile {
            path: "media/tabuada.webp".to_owned(),
            bytes: vec![1],
        }],
    }
}

fn codes(issues: &[ImportIssue]) -> Vec<(&str, &str, IssueCode)> {
    issues
        .iter()
        .map(|i| (i.path.as_str(), i.pointer.as_str(), i.code))
        .collect()
}

#[test]
fn reports_question_with_unknown_topic() {
    let mut package = consistent_package();
    package.questions.push(question("fracao-001", "fracao"));

    assert_eq!(
        codes(&check_references(&package)),
        vec![(
            "questions/fracao-001.yaml",
            "/topic",
            IssueCode::MissingReference
        )]
    );
}

#[test]
fn reports_lesson_media_not_in_package() {
    let mut package = consistent_package();
    package.media.clear();

    assert_eq!(
        codes(&check_references(&package)),
        vec![(
            "lessons/divisao-na-chave.yaml",
            "/blocks/1/src",
            IssueCode::MissingReference
        )]
    );
}

#[test]
fn reports_mock_exam_question_not_in_package() {
    let mut package = consistent_package();
    package.mock_exams[0].doc.questions.push(MockExamEntry {
        question: "divisao-999".to_owned(),
        area: "historia".to_owned(),
    });

    assert_eq!(
        codes(&check_references(&package)),
        vec![
            (
                "mock-exams/simulado.yaml",
                "/questions/1/question",
                IssueCode::MissingReference
            ),
            (
                "mock-exams/simulado.yaml",
                "/questions/1/area",
                IssueCode::MissingReference
            ),
        ]
    );
}

#[test]
fn reports_duplicate_item_keys() {
    let mut package = consistent_package();
    let mut repeated = package.themes[0].clone();
    repeated.path = "themes/outra.yaml".to_owned();
    repeated.doc.id = "outra".to_owned();
    package.themes.push(repeated);

    assert_eq!(
        codes(&check_references(&package)),
        vec![(
            "themes/outra.yaml",
            "/topics/0/id",
            IssueCode::DuplicateItem
        )]
    );
}

#[test]
fn reports_file_name_different_from_id() {
    let mut package = consistent_package();
    package.cards[0].path = "cards/outro-nome.yaml".to_owned();

    assert_eq!(
        codes(&check_references(&package)),
        vec![("cards/outro-nome.yaml", "/id", IssueCode::IdMismatch)]
    );
}

#[test]
fn accepts_consistent_package() {
    assert!(check_references(&consistent_package()).is_empty());
}
