//! Os arquivos de `SYNESTIA_DATA_DIR` no `tar`, sem `backups/`, sem `*.partial` e sem a chave.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

const BACKUPS: &str = "backups";
const PREFIX: &str = "files";

pub struct DataDirFiles {
    pub root: PathBuf,
    /// O arquivo da chave de criptografia, quando fica dentro de `root`: nunca vai no backup.
    pub exclude: Option<PathBuf>,
}

impl DataDirFiles {
    fn skipped(&self, path: &Path) -> bool {
        let partial = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().ends_with(".partial"));
        let backups = path
            .strip_prefix(&self.root)
            .is_ok_and(|rel| rel == Path::new(BACKUPS));
        partial || backups || self.exclude.as_deref() == Some(path)
    }

    /// Acrescenta cada arquivo em `files/<caminho relativo>`; a pasta ausente não tem nada.
    ///
    /// # Errors
    ///
    /// Erro ao ler a pasta ou ao gravar no `tar`.
    pub fn append_to<W: Write>(&self, tar: &mut tar::Builder<W>) -> io::Result<()> {
        if !self.root.exists() {
            return Ok(());
        }
        self.append_dir(tar, &self.root)
    }

    fn append_dir<W: Write>(&self, tar: &mut tar::Builder<W>, dir: &Path) -> io::Result<()> {
        let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
        entries.sort_by_key(fs::DirEntry::path);
        for entry in entries {
            let path = entry.path();
            if self.skipped(&path) {
                continue;
            }
            if entry.file_type()?.is_dir() {
                self.append_dir(tar, &path)?;
            } else {
                let relative = path.strip_prefix(&self.root).map_err(io::Error::other)?;
                tar.append_path_with_name(&path, Path::new(PREFIX).join(relative))?;
            }
        }
        Ok(())
    }

    /// Apaga o conteúdo de `root`, menos `backups/` e a chave, e extrai `files/` do arquivo.
    ///
    /// # Errors
    ///
    /// Erro de disco, ou `InvalidData` num caminho absoluto ou com `..`.
    pub fn restore<R: Read>(&self, archive: &mut tar::Archive<R>) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            let keep = path == self.root.join(BACKUPS) || self.exclude.as_deref() == Some(&path);
            if keep {
                continue;
            }
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
        for entry in archive.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            let Ok(relative) = path.strip_prefix(PREFIX) else {
                continue;
            };
            // Como o `unpack_in`, recusa caminho absoluto e `..`.
            if !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "caminho inseguro",
                ));
            }
            let target = self.root.join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            entry.unpack(&target)?;
        }
        Ok(())
    }
}
