//! Monta o pacote lido a partir dos arquivos, validando cada um pelo schema.

use serde::de::DeserializeOwned;
use serde_json::Value;

use super::schema_validator::{Kind, parse_yaml, schema_issues};
use super::zip_reader::RawFile;
use crate::content::domain::import_issue::{ImportIssue, IssueCode};
use crate::content::domain::package::{Item, Manifest, MediaFile, ParsedPackage};

fn to_doc<T: DeserializeOwned>(path: &str, value: Value) -> Result<Item<T>, ImportIssue> {
    serde_json::from_value(value)
        .map(|doc| Item {
            path: path.to_owned(),
            doc,
        })
        .map_err(|error| ImportIssue::new(path, "", IssueCode::SchemaViolation, error.to_string()))
}

/// Valida todos os arquivos pelo schema e monta o pacote lido.
///
/// # Errors
///
/// Todos os problemas de todos os arquivos: sintaxe do YAML, schema e manifesto ausente.
pub fn parse_package(files: Vec<RawFile>) -> Result<ParsedPackage, Vec<ImportIssue>> {
    let mut issues = Vec::new();
    let mut documents = Vec::new();
    let mut media = Vec::new();
    for file in files {
        if file.path.starts_with("media/") {
            media.push(MediaFile {
                path: file.path,
                bytes: file.bytes,
            });
            continue;
        }
        let Some(kind) = Kind::of(&file.path) else {
            continue;
        };
        match parse_yaml(&file) {
            Ok(value) => {
                let found = schema_issues(&file.path, kind, &value);
                if found.is_empty() {
                    documents.push((kind, file.path, value));
                } else {
                    issues.extend(found);
                }
            }
            Err(issue) => issues.push(issue),
        }
    }
    let has_manifest = documents.iter().any(|(kind, ..)| *kind == Kind::Manifest)
        || issues.iter().any(|issue| issue.path == "manifest.json");
    if !has_manifest {
        issues.push(ImportIssue::new(
            "manifest.json",
            "",
            IssueCode::ManifestMissing,
            "o pacote não tem manifest.json",
        ));
    }
    if !issues.is_empty() {
        return Err(issues);
    }

    let mut manifest: Option<Manifest> = None;
    let mut package = ParsedPackage {
        manifest: Manifest {
            schema_version: String::new(),
            package_id: String::new(),
            version: String::new(),
            title: String::new(),
            license: String::new(),
            source: String::new(),
        },
        themes: Vec::new(),
        lessons: Vec::new(),
        questions: Vec::new(),
        cards: Vec::new(),
        essays: Vec::new(),
        mock_exams: Vec::new(),
        media,
    };
    for (kind, path, value) in documents {
        let result = match kind {
            Kind::Manifest => {
                to_doc::<Manifest>(&path, value).map(|item| manifest = Some(item.doc))
            }
            Kind::Theme => to_doc(&path, value).map(|item| package.themes.push(item)),
            Kind::Lesson => to_doc(&path, value).map(|item| package.lessons.push(item)),
            Kind::Question => to_doc(&path, value).map(|item| package.questions.push(item)),
            Kind::Card => to_doc(&path, value).map(|item| package.cards.push(item)),
            Kind::Essay => to_doc(&path, value).map(|item| package.essays.push(item)),
            Kind::MockExam => to_doc(&path, value).map(|item| package.mock_exams.push(item)),
        };
        if let Err(issue) = result {
            issues.push(issue);
        }
    }
    match manifest {
        Some(found) if issues.is_empty() => {
            package.manifest = found;
            Ok(package)
        }
        _ => Err(issues),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, content: &str) -> RawFile {
        RawFile {
            path: path.to_owned(),
            bytes: content.as_bytes().to_vec(),
        }
    }

    const MANIFEST_OK: &str = r#"{"schema_version":"1.0.0","package_id":"exemplo","version":"1.0.0","title":"Exemplo","license":"CC-BY-4.0","source":"Autoral"}"#;

    #[test]
    fn required_field_pointer_names_the_field() {
        let question = "id: q-1\ntopic: t\nstatement: S\noptions: []\nsolution_lines: []\nsource: X\nyear: 2026\nprovenance: authored\n";

        let issues = parse_package(vec![
            file("manifest.json", MANIFEST_OK),
            file("questions/q-1.yaml", question),
        ])
        .expect_err("questão inválida");

        assert!(
            issues
                .iter()
                .any(|i| i.pointer == "/answer" && i.code == IssueCode::SchemaViolation),
            "{issues:?}"
        );
        assert!(issues.iter().all(|i| i.path == "questions/q-1.yaml"));
    }

    #[test]
    fn reports_yaml_syntax_with_line() {
        let issues = parse_package(vec![
            file("manifest.json", MANIFEST_OK),
            file("cards/c-1.yaml", "id: c-1\nfront: [aberto\n"),
        ])
        .expect_err("yaml inválido");

        assert_eq!(issues[0].code, IssueCode::YamlSyntax);
        assert!(
            issues[0].detail.starts_with("linha "),
            "{}",
            issues[0].detail
        );
    }

    #[test]
    fn rejects_other_schema_version() {
        let manifest = MANIFEST_OK.replace("1.0.0\",\"package_id", "2.0.0\",\"package_id");

        let issues = parse_package(vec![file("manifest.json", &manifest)]).expect_err("versão");

        assert_eq!(issues[0].pointer, "/schema_version");
    }

    #[test]
    fn reports_missing_manifest() {
        let issues = parse_package(vec![]).expect_err("sem manifesto");

        assert_eq!(issues[0].code, IssueCode::ManifestMissing);
    }
}
