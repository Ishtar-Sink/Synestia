//! `GET /api/v1/lessons/{id}`, `/questions/{id}` e `/media/{id}`.

#![allow(
    clippy::missing_errors_doc,
    reason = "os erros estão nas respostas do utoipa"
)]

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use uuid::Uuid;

use super::catalog_dto::{LessonDto, QuestionDto};
use crate::content::application::catalog;
use crate::content::infrastructure::media_store::MediaStore;
use crate::http::problem::Problem;
use crate::http::state::AppState;
use crate::identity::interface::current_account::CurrentAccount;

fn storage_error(error: &sqlx::Error) -> Problem {
    tracing::error!(%error, "falha ao ler o catálogo");
    Problem::internal()
}

#[utoipa::path(
    get,
    path = "/lessons/{id}",
    params(("id" = Uuid, Path, description = "Id da lição")),
    responses((status = 200, body = LessonDto), (status = 401, body = Problem), (status = 404, body = Problem))
)]
pub async fn get_lesson(
    State(state): State<AppState>,
    _account: CurrentAccount,
    Path(id): Path<Uuid>,
) -> Result<Json<LessonDto>, Problem> {
    catalog::get_lesson(&state.db, id)
        .await
        .map_err(|e| storage_error(&e))?
        .map(|lesson| Json(lesson.into()))
        .ok_or_else(Problem::not_found)
}

#[utoipa::path(
    get,
    path = "/questions/{id}",
    params(("id" = Uuid, Path, description = "Id da questão")),
    responses((status = 200, body = QuestionDto), (status = 401, body = Problem), (status = 404, body = Problem))
)]
pub async fn get_question(
    State(state): State<AppState>,
    _account: CurrentAccount,
    Path(id): Path<Uuid>,
) -> Result<Json<QuestionDto>, Problem> {
    catalog::get_question(&state.db, id)
        .await
        .map_err(|e| storage_error(&e))?
        .map(|question| Json(question.into()))
        .ok_or_else(Problem::not_found)
}

/// O `nosniff` vem da camada global de cabeçalhos de segurança.
#[utoipa::path(
    get,
    path = "/media/{id}",
    params(("id" = Uuid, Path, description = "Id da mídia")),
    responses(
        (status = 200, description = "A imagem, em WebP ou AVIF", content_type = "image/webp"),
        (status = 401, body = Problem),
        (status = 404, body = Problem)
    )
)]
pub async fn get_media(
    State(state): State<AppState>,
    _account: CurrentAccount,
    Path(id): Path<Uuid>,
) -> Result<Response, Problem> {
    let asset = catalog::get_media(&state.db, id)
        .await
        .map_err(|e| storage_error(&e))?
        .ok_or_else(Problem::not_found)?;
    let path = MediaStore::new(&state.config.data_dir).path_of(&asset.stored_name);
    let bytes = tokio::fs::read(&path).await.map_err(|error| {
        tracing::error!(%error, media_id = %asset.id, "mídia gravada sem arquivo");
        Problem::internal()
    })?;
    let content_type =
        HeaderValue::from_str(&asset.content_type).map_err(|_| Problem::internal())?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("inline"),
            ),
        ],
        bytes,
    )
        .into_response())
}
