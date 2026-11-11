//! Corpos da importação do pacote, com o schema do `OpenAPI`.

use serde::Serialize;
use utoipa::ToSchema;

use crate::content::domain::import_issue::ImportIssue;
use crate::content::domain::import_report::ImportReport;
use crate::http::problem::Problem;

/// Corpo `multipart/form-data` da importação.
#[derive(ToSchema)]
pub struct PackageUpload {
    /// O pacote `.zip`, até 50 MiB.
    #[schema(value_type = String, format = Binary)]
    pub package: Vec<u8>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StageDto {
    /// `read`, `validate`, `media` ou `store`.
    pub stage: String,
    /// `done` ou `failed`.
    pub status: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ItemCountsDto {
    pub themes: usize,
    pub topics: usize,
    pub lessons: usize,
    pub questions: usize,
    pub cards: usize,
    pub essays: usize,
    pub mock_exams: usize,
    pub media: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportReportDto {
    pub package_key: String,
    pub version: String,
    pub title: String,
    pub stages: Vec<StageDto>,
    pub counts: ItemCountsDto,
}

impl From<ImportReport> for ImportReportDto {
    fn from(report: ImportReport) -> Self {
        let counts = report.counts;
        Self {
            package_key: report.package_key,
            version: report.version,
            title: report.title,
            stages: report
                .stages
                .iter()
                .map(|s| StageDto {
                    stage: s.stage.as_str().to_owned(),
                    status: s.status.as_str().to_owned(),
                })
                .collect(),
            counts: ItemCountsDto {
                themes: counts.themes,
                topics: counts.topics,
                lessons: counts.lessons,
                questions: counts.questions,
                cards: counts.cards,
                essays: counts.essays,
                mock_exams: counts.mock_exams,
                media: counts.media,
            },
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportIssueDto {
    /// Arquivo dentro do pacote.
    pub path: String,
    /// Ponteiro JSON dentro do arquivo; vazio para o arquivo inteiro.
    pub pointer: String,
    /// Código estável, traduzido no frontend.
    pub code: String,
    pub detail: String,
}

impl From<ImportIssue> for ImportIssueDto {
    fn from(issue: ImportIssue) -> Self {
        Self {
            path: issue.path,
            pointer: issue.pointer,
            code: issue.code.as_str().to_owned(),
            detail: issue.detail,
        }
    }
}

/// O 422 `package_invalid`: o `Problem` com a lista de todos os problemas (RF-11).
#[derive(Debug, Serialize, ToSchema)]
pub struct PackageInvalidProblem {
    #[serde(flatten)]
    pub problem: Problem,
    pub errors: Vec<ImportIssueDto>,
}
