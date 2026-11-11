//! Validação de cada arquivo do pacote pelo schema da TASK-02, compilado no binário.
//!
//! Os `$id` dos schemas são relativos; todos são resolvidos a partir de uma URI base absoluta,
//! a mesma do registro, para os `$ref` a `common.schema.json` resolverem sem rede.

use std::sync::LazyLock;

use jsonschema::error::ValidationErrorKind;
use jsonschema::{Registry, Validator};
use serde_json::Value;

use super::zip_reader::RawFile;
use crate::content::domain::import_issue::{ImportIssue, IssueCode};

const BASE_URI: &str = "https://synestia.local/schema/v1/";

const COMMON: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/common.schema.json");
const MANIFEST: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/manifest.schema.json");
const THEME: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/theme.schema.json");
const LESSON: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/lesson.schema.json");
const QUESTION: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/question.schema.json");
const CARD: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/card.schema.json");
const ESSAY: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/essay.schema.json");
const MOCK_EXAM: &str =
    include_str!("../../../../../packages/package-schema/schema/v1/mock-exam.schema.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Manifest,
    Theme,
    Lesson,
    Question,
    Card,
    Essay,
    MockExam,
}

impl Kind {
    pub(super) fn of(path: &str) -> Option<Self> {
        if path == "manifest.json" {
            return Some(Self::Manifest);
        }
        match path.split_once('/')?.0 {
            "themes" => Some(Self::Theme),
            "lessons" => Some(Self::Lesson),
            "questions" => Some(Self::Question),
            "cards" => Some(Self::Card),
            "essays" => Some(Self::Essay),
            "mock-exams" => Some(Self::MockExam),
            _ => None,
        }
    }
}

struct Validators {
    manifest: Validator,
    theme: Validator,
    lesson: Validator,
    question: Validator,
    card: Validator,
    essay: Validator,
    mock_exam: Validator,
}

impl Validators {
    fn get(&self, kind: Kind) -> &Validator {
        match kind {
            Kind::Manifest => &self.manifest,
            Kind::Theme => &self.theme,
            Kind::Lesson => &self.lesson,
            Kind::Question => &self.question,
            Kind::Card => &self.card,
            Kind::Essay => &self.essay,
            Kind::MockExam => &self.mock_exam,
        }
    }
}

fn parse_schema(source: &str) -> Option<Value> {
    serde_json::from_str(source).ok()
}

fn build_validators() -> Option<Validators> {
    let registry = Registry::new()
        .add(
            format!("{BASE_URI}common.schema.json"),
            parse_schema(COMMON)?,
        )
        .and_then(jsonschema::RegistryBuilder::prepare)
        .ok()?;
    let compile = |source: &str, name: &str| {
        jsonschema::options()
            .with_registry(&registry)
            .with_base_uri(format!("{BASE_URI}{name}"))
            .build(&parse_schema(source)?)
            .ok()
    };
    Some(Validators {
        manifest: compile(MANIFEST, "manifest.schema.json")?,
        theme: compile(THEME, "theme.schema.json")?,
        lesson: compile(LESSON, "lesson.schema.json")?,
        question: compile(QUESTION, "question.schema.json")?,
        card: compile(CARD, "card.schema.json")?,
        essay: compile(ESSAY, "essay.schema.json")?,
        mock_exam: compile(MOCK_EXAM, "mock-exam.schema.json")?,
    })
}

// Os schemas vêm compilados no binário; se um deles não compilar, a importação recusa o pacote
// com o motivo em vez de derrubar o servidor.
static VALIDATORS: LazyLock<Option<Validators>> = LazyLock::new(build_validators);

fn escape_pointer(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
}

/// Todos os erros de schema do arquivo, sem parar no primeiro.
pub(super) fn schema_issues(path: &str, kind: Kind, instance: &Value) -> Vec<ImportIssue> {
    let Some(validators) = VALIDATORS.as_ref() else {
        let detail = "o schema do pacote embutido no servidor não compila";
        return vec![ImportIssue::new(
            path,
            "",
            IssueCode::SchemaViolation,
            detail,
        )];
    };
    validators
        .get(kind)
        .iter_errors(instance)
        .map(|error| {
            let mut pointer = error.instance_path().as_str().to_owned();
            // No campo obrigatório, o `instance_path` aponta para o objeto pai.
            if let ValidationErrorKind::Required { property } = error.kind()
                && let Some(name) = property.as_str()
            {
                pointer.push('/');
                pointer.push_str(&escape_pointer(name));
            }
            ImportIssue::new(path, pointer, IssueCode::SchemaViolation, error.to_string())
        })
        .collect()
}

pub(super) fn parse_yaml(file: &RawFile) -> Result<Value, ImportIssue> {
    serde_yaml_ng::from_slice::<Value>(&file.bytes).map_err(|error| {
        let detail = match error.location() {
            Some(location) => format!("linha {}: {error}", location.line()),
            None => error.to_string(),
        };
        ImportIssue::new(&file.path, "", IssueCode::YamlSyntax, detail)
    })
}
