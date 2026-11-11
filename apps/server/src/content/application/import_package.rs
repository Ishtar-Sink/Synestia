//! Importação do pacote: ler, validar, conferir a mídia e gravar tudo numa transação (RN-03).

use crate::content::domain::import_issue::ImportIssue;
use crate::content::domain::import_report::ImportReport;
use crate::content::domain::references::check_references;
use crate::content::infrastructure::media_inspector::inspect;
use crate::content::infrastructure::media_store::MediaStore;
use crate::content::infrastructure::package_parser::parse_package;
use crate::content::infrastructure::package_repository::{
    StoredMedia, insert_package, package_exists,
};
use crate::content::infrastructure::zip_reader::read_package;
use crate::http::state::AppState;

#[derive(Debug, thiserror::Error)]
pub enum ImportRejection {
    /// Algum arquivo do pacote tem problema; nada foi gravado (CB-03).
    #[error("pacote inválido")]
    Invalid(Vec<ImportIssue>),
    /// A mesma versão do pacote já foi importada (CB-05).
    #[error("pacote já importado")]
    Duplicate,
    #[error("banco de dados: {0}")]
    Storage(#[from] sqlx::Error),
    #[error("disco: {0}")]
    Disk(#[from] std::io::Error),
}

const UNIQUE_VIOLATION: &str = "23505";
const PACKAGE_VERSION_KEY: &str = "content_packages_package_key_version_key";

fn is_duplicate(error: &sqlx::Error) -> bool {
    error.as_database_error().is_some_and(|db| {
        db.code().as_deref() == Some(UNIQUE_VIOLATION)
            && db.constraint() == Some(PACKAGE_VERSION_KEY)
    })
}

/// Roda as etapas `read`, `validate`, `media` e `store`, nessa ordem.
///
/// # Errors
///
/// `Invalid` com todos os problemas das três primeiras etapas, `Duplicate` para a mesma versão,
/// e os erros de banco e de disco.
pub async fn import_package(
    state: &AppState,
    bytes: &[u8],
) -> Result<ImportReport, ImportRejection> {
    let files = read_package(bytes).map_err(ImportRejection::Invalid)?;
    let package = parse_package(files).map_err(ImportRejection::Invalid)?;
    let issues = check_references(&package);
    if !issues.is_empty() {
        return Err(ImportRejection::Invalid(issues));
    }

    let mut media = Vec::with_capacity(package.media.len());
    let mut issues = Vec::new();
    for file in &package.media {
        match inspect(&file.path, &file.bytes) {
            Ok(kind) => {
                let id = state.ids.new_id();
                media.push(StoredMedia {
                    id,
                    package_path: file.path.clone(),
                    stored_name: format!("{id}.{}", kind.extension),
                    content_type: kind.content_type,
                    byte_size: i32::try_from(file.bytes.len()).unwrap_or(i32::MAX),
                });
            }
            Err(issue) => issues.push(issue),
        }
    }
    if !issues.is_empty() {
        return Err(ImportRejection::Invalid(issues));
    }

    let manifest = &package.manifest;
    if package_exists(&state.db, &manifest.package_id, &manifest.version).await? {
        return Err(ImportRejection::Duplicate);
    }

    let store = MediaStore::new(&state.config.data_dir);
    let contents: Vec<(String, &[u8])> = media
        .iter()
        .zip(&package.media)
        .map(|(stored, file)| (stored.stored_name.clone(), file.bytes.as_slice()))
        .collect();
    let staged = store.stage(state.ids.new_id(), &contents).await?;

    let mut tx = state.db.begin().await?;
    let inserted = insert_package(
        &mut tx,
        &package,
        &media,
        state.ids.as_ref(),
        state.clock.now(),
    )
    .await;
    match inserted {
        Ok(_) => {}
        Err(error) if is_duplicate(&error) => return Err(ImportRejection::Duplicate),
        Err(error) => return Err(error.into()),
    }
    match tx.commit().await {
        Ok(()) => {}
        Err(error) if is_duplicate(&error) => return Err(ImportRejection::Duplicate),
        Err(error) => return Err(error.into()),
    }
    staged.commit().await?;

    Ok(ImportReport::completed(&package))
}
