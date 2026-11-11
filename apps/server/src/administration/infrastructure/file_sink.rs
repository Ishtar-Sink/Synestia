//! Grava o backup em `<arquivo>.partial` e só troca pelo nome final no fim (CB-18).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::administration::application::ports::BackupFileSink;

pub struct FileSink;

#[must_use]
pub fn partial_path(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".partial");
    PathBuf::from(name)
}

impl BackupFileSink for FileSink {
    fn create_partial(&self, out: &Path) -> io::Result<Box<dyn Write + Send>> {
        // `create_new` não sobrescreve o `.partial` de outro backup em andamento.
        Ok(Box::new(File::create_new(partial_path(out))?))
    }

    fn commit(&self, out: &Path) -> io::Result<u64> {
        let partial = partial_path(out);
        let file = File::open(&partial)?;
        file.sync_all()?;
        let size = file.metadata()?.len();
        fs::rename(&partial, out)?;
        Ok(size)
    }

    fn discard(&self, out: &Path) {
        if let Err(error) = fs::remove_file(partial_path(out))
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!(%error, "não foi possível apagar o backup provisório");
        }
    }
}
