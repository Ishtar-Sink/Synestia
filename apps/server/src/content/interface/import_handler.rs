//! `POST /api/v1/content-packages`: importa o pacote `.zip` enviado em `multipart/form-data`.

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::dto::{ImportIssueDto, ImportReportDto, PackageInvalidProblem, PackageUpload};
use crate::content::application::import_package::{ImportRejection, import_package};
use crate::content::domain::import_issue::ImportIssue;
use crate::http::problem::Problem;
use crate::http::state::AppState;
use crate::identity::interface::current_account::CurrentAccount;

const FIELD: &str = "package";

fn invalid_input(detail: &str) -> Response {
    Problem::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "invalid_input",
        "Invalid input",
    )
    .with_detail(detail.to_owned())
    .into_response()
}

fn package_invalid(mut issues: Vec<ImportIssue>) -> Response {
    issues.sort_by(|a, b| a.path.cmp(&b.path).then_with(|| a.pointer.cmp(&b.pointer)));
    let body = PackageInvalidProblem {
        problem: Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "package_invalid",
            "Package invalid",
        ),
        errors: issues.into_iter().map(ImportIssueDto::from).collect(),
    };
    let mut response = (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    response
}

/// O conteúdo do campo `package`; `None` quando falta ou o envelope é ilegível.
async fn read_field(multipart: &mut Multipart) -> Option<Vec<u8>> {
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some(FIELD) {
            return field.bytes().await.ok().map(|bytes| bytes.to_vec());
        }
    }
    None
}

#[utoipa::path(
    post,
    path = "/content-packages",
    request_body(content = PackageUpload, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ImportReportDto),
        (status = 401, body = Problem),
        (status = 409, body = Problem),
        (status = 422, body = PackageInvalidProblem, content_type = "application/problem+json")
    )
)]
pub async fn import_content_package(
    State(state): State<AppState>,
    _account: CurrentAccount,
    multipart: Result<Multipart, MultipartRejection>,
) -> Response {
    let Ok(mut multipart) = multipart else {
        return invalid_input(FIELD);
    };
    let Some(bytes) = read_field(&mut multipart).await else {
        return invalid_input(FIELD);
    };
    match import_package(&state, &bytes).await {
        Ok(report) => (StatusCode::CREATED, Json(ImportReportDto::from(report))).into_response(),
        Err(ImportRejection::Invalid(issues)) => package_invalid(issues),
        Err(ImportRejection::Duplicate) => Problem::new(
            StatusCode::CONFLICT,
            "package_duplicate",
            "Package already imported",
        )
        .into_response(),
        Err(error) => {
            tracing::error!(%error, "falha ao importar o pacote");
            Problem::internal().into_response()
        }
    }
}
