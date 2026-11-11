//! Mídia em disco: grava numa área provisória e só move para `media/` depois do commit.

use std::io;
use std::path::{Path, PathBuf};

use uuid::Uuid;

/// `<SYNESTIA_DATA_DIR>/media`.
#[derive(Debug, Clone)]
pub struct MediaStore {
    root: PathBuf,
}

impl MediaStore {
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            root: data_dir.join("media"),
        }
    }

    #[must_use]
    pub fn path_of(&self, stored_name: &str) -> PathBuf {
        self.root.join(stored_name)
    }

    /// Grava os arquivos em `media/.staging-<id>.partial/`; o sufixo deixa a área fora do backup.
    ///
    /// # Errors
    ///
    /// Erro de disco; a área provisória é apagada antes de devolver o erro.
    pub async fn stage(
        &self,
        import_id: Uuid,
        files: &[(String, &[u8])],
    ) -> io::Result<StagedMedia> {
        let staged = StagedMedia {
            root: self.root.clone(),
            staging: self.root.join(format!(".staging-{import_id}.partial")),
            names: files.iter().map(|(name, _)| name.clone()).collect(),
            finished: false,
        };
        tokio::fs::create_dir_all(&staged.staging).await?;
        for (name, bytes) in files {
            tokio::fs::write(staged.staging.join(name), bytes).await?;
        }
        Ok(staged)
    }
}

/// Mídia na área provisória; sem `commit`, a área é apagada ao sair de escopo.
#[derive(Debug)]
pub struct StagedMedia {
    root: PathBuf,
    staging: PathBuf,
    names: Vec<String>,
    finished: bool,
}

impl StagedMedia {
    /// Move cada arquivo para `media/` e apaga a área provisória.
    ///
    /// # Errors
    ///
    /// Erro de disco ao mover.
    pub async fn commit(mut self) -> io::Result<()> {
        for name in &self.names {
            tokio::fs::rename(self.staging.join(name), self.root.join(name)).await?;
        }
        self.finished = true;
        tokio::fs::remove_dir_all(&self.staging).await
    }
}

impl Drop for StagedMedia {
    fn drop(&mut self) {
        if !self.finished {
            let _ = std::fs::remove_dir_all(&self.staging);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn dropped_staging_leaves_no_file() {
        let dir = tempfile::tempdir().expect("pasta");
        let store = MediaStore::new(dir.path());

        let staged = store
            .stage(Uuid::nil(), &[("a.webp".to_owned(), b"x".as_slice())])
            .await
            .expect("grava");
        drop(staged);

        let left: Vec<_> = std::fs::read_dir(dir.path().join("media"))
            .expect("pasta media")
            .collect();
        assert!(left.is_empty());
    }

    #[tokio::test]
    async fn committed_media_moves_out_of_staging() {
        let dir = tempfile::tempdir().expect("pasta");
        let store = MediaStore::new(dir.path());

        let staged = store
            .stage(Uuid::nil(), &[("a.webp".to_owned(), b"x".as_slice())])
            .await
            .expect("grava");
        staged.commit().await.expect("move");

        assert_eq!(std::fs::read(store.path_of("a.webp")).expect("lê"), b"x");
        assert_eq!(
            std::fs::read_dir(dir.path().join("media"))
                .expect("pasta")
                .count(),
            1
        );
    }
}
