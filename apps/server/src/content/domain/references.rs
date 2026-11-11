//! Referências entre os itens do pacote: as mesmas regras do validador TypeScript
//! (`packages/package-schema/src/validate/check-references.ts`), conferidas de novo no servidor.

use std::collections::{HashMap, HashSet};

use super::import_issue::{ImportIssue, IssueCode};
use super::package::{Item, ParsedPackage};

/// Confere nomes de arquivo, chaves repetidas, tópicos, mídia e simulados (RF-11).
#[must_use]
pub fn check_references(package: &ParsedPackage) -> Vec<ImportIssue> {
    let mut issues = Vec::new();
    for kind in item_kinds(package) {
        check_file_names(&kind, &mut issues);
        duplicates(
            kind.iter().map(|&(path, id)| (path, id, "/id".to_owned())),
            &mut issues,
        );
    }
    let topics: Vec<_> = package
        .themes
        .iter()
        .flat_map(|theme| {
            theme
                .doc
                .topics
                .iter()
                .enumerate()
                .map(move |(index, topic)| {
                    (
                        theme.path.as_str(),
                        topic.id.as_str(),
                        format!("/topics/{index}/id"),
                    )
                })
        })
        .collect();
    duplicates(topics.iter().cloned(), &mut issues);
    let known: HashSet<&str> = topics.iter().map(|(_, key, _)| *key).collect();
    check_topics(package, &known, &mut issues);
    check_media(package, &mut issues);
    check_mock_exams(package, &mut issues);
    issues
}

/// `(caminho, id)` de cada item, agrupados por tipo: as chaves só se repetem dentro de um tipo.
fn item_kinds(package: &ParsedPackage) -> Vec<Vec<(&str, &str)>> {
    fn pairs<T>(items: &[Item<T>], id: impl Fn(&T) -> &str) -> Vec<(&str, &str)> {
        items
            .iter()
            .map(|i| (i.path.as_str(), id(&i.doc)))
            .collect()
    }
    vec![
        pairs(&package.themes, |d| &d.id),
        pairs(&package.lessons, |d| &d.id),
        pairs(&package.questions, |d| &d.id),
        pairs(&package.cards, |d| &d.id),
        pairs(&package.essays, |d| &d.id),
        pairs(&package.mock_exams, |d| &d.id),
    ]
}

fn file_id(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".yaml").unwrap_or(name)
}

fn check_file_names(items: &[(&str, &str)], issues: &mut Vec<ImportIssue>) {
    for (path, id) in items.iter().filter(|(path, id)| file_id(path) != *id) {
        issues.push(ImportIssue::new(
            *path,
            "/id",
            IssueCode::IdMismatch,
            format!("o nome do arquivo deve ser igual ao id \"{id}\""),
        ));
    }
}

fn duplicates<'a>(
    keys: impl Iterator<Item = (&'a str, &'a str, String)>,
    issues: &mut Vec<ImportIssue>,
) {
    let mut seen: HashMap<&str, &str> = HashMap::new();
    for (path, key, pointer) in keys {
        match seen.get(key) {
            Some(first) => issues.push(ImportIssue::new(
                path,
                pointer,
                IssueCode::DuplicateItem,
                format!("\"{key}\" já existe em {first}"),
            )),
            None => {
                seen.insert(key, path);
            }
        }
    }
}

fn missing(path: &str, pointer: impl Into<String>, detail: String) -> ImportIssue {
    ImportIssue::new(path, pointer, IssueCode::MissingReference, detail)
}

fn check_topics(package: &ParsedPackage, known: &HashSet<&str>, issues: &mut Vec<ImportIssue>) {
    let topics = (package.lessons.iter().map(|i| (&i.path, &i.doc.topic)))
        .chain(package.questions.iter().map(|i| (&i.path, &i.doc.topic)))
        .chain(package.cards.iter().map(|i| (&i.path, &i.doc.topic)));
    for (path, topic) in topics.filter(|(_, topic)| !known.contains(topic.as_str())) {
        let detail = format!("tópico \"{topic}\" não existe em nenhum tema");
        issues.push(missing(path, "/topic", detail));
    }
}

/// O `src` dos blocos `media` de cada lição, com o índice do bloco.
#[must_use]
pub fn media_sources(blocks: &[serde_json::Value]) -> Vec<(usize, &str)> {
    blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.get("type").and_then(|t| t.as_str()) == Some("media"))
        .filter_map(|(index, block)| block.get("src")?.as_str().map(|src| (index, src)))
        .collect()
}

fn check_media(package: &ParsedPackage, issues: &mut Vec<ImportIssue>) {
    let existing: HashSet<&str> = package.media.iter().map(|m| m.path.as_str()).collect();
    for lesson in &package.lessons {
        for (index, src) in media_sources(&lesson.doc.blocks) {
            if !existing.contains(src) {
                let detail = format!("mídia \"{src}\" não existe em media/");
                issues.push(missing(
                    &lesson.path,
                    format!("/blocks/{index}/src"),
                    detail,
                ));
            }
        }
    }
}

fn check_mock_exams(package: &ParsedPackage, issues: &mut Vec<ImportIssue>) {
    let questions: HashSet<&str> = package
        .questions
        .iter()
        .map(|q| q.doc.id.as_str())
        .collect();
    for exam in &package.mock_exams {
        for (index, entry) in exam.doc.questions.iter().enumerate() {
            if !questions.contains(entry.question.as_str()) {
                let detail = format!("questão \"{}\" não existe no pacote", entry.question);
                issues.push(missing(
                    &exam.path,
                    format!("/questions/{index}/question"),
                    detail,
                ));
            }
            if !exam.doc.area_weights.contains_key(&entry.area) {
                let detail = format!("área \"{}\" sem peso em area_weights", entry.area);
                issues.push(missing(
                    &exam.path,
                    format!("/questions/{index}/area"),
                    detail,
                ));
            }
        }
    }
}

#[cfg(test)]
#[path = "references_tests.rs"]
pub(crate) mod tests;
