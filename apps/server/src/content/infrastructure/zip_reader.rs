//! Leitura segura do `.zip` em memória, com limites e caminhos conferidos; nada vai para o disco.

use std::io::{Cursor, Read};

use crate::content::domain::import_issue::{ImportIssue, IssueCode};

pub const MAX_ARCHIVE_BYTES: usize = 50 * 1024 * 1024;
pub const MAX_UNCOMPRESSED_BYTES: u64 = 200 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 5_000;
pub const MAX_ENTRY_BYTES: u64 = 20 * 1024 * 1024;

/// Pastas de itens em YAML; a mídia fica em `media/`.
#[rustfmt::skip]
pub const ITEM_FOLDERS: [&str; 6] = ["themes", "lessons", "questions", "cards", "essays", "mock-exams"];

#[derive(Debug, Clone)]
pub struct RawFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

fn issue(path: &str, code: IssueCode, detail: impl Into<String>) -> ImportIssue {
    ImportIssue::new(path, "", code, detail)
}

fn is_unsafe(path: &str) -> bool {
    path.starts_with('/')
        || path.contains('\\')
        || path.split('/').any(|segment| segment == "..")
        || path.as_bytes().get(1) == Some(&b':')
}

fn is_known(path: &str) -> bool {
    let Some((folder, name)) = path.split_once('/') else {
        return path == "manifest.json";
    };
    let yaml_stem = name
        .strip_suffix(".yaml")
        .is_some_and(|stem| !stem.is_empty());
    !name.is_empty()
        && !name.contains('/')
        && (folder == "media" || (ITEM_FOLDERS.contains(&folder) && yaml_stem))
}

/// O problema do caminho da entrada, se houver.
fn path_issue(path: &str, is_dir: bool) -> Option<ImportIssue> {
    if is_unsafe(path) {
        let detail = "caminho absoluto, com `..` ou com barra invertida";
        return Some(issue(path, IssueCode::UnsafePath, detail));
    }
    let unknown = !is_dir && !is_known(path);
    unknown.then(|| {
        issue(
            path,
            IssueCode::UnknownFile,
            "arquivo fora das pastas do pacote",
        )
    })
}

/// Lê uma entrada já conferida; o tamanho declarado pode mentir, então a leitura para no limite.
fn read_entry(entry: &mut impl Read, path: &str) -> Result<Vec<u8>, ImportIssue> {
    let mut content = Vec::new();
    entry
        .take(MAX_ENTRY_BYTES + 1)
        .read_to_end(&mut content)
        .map_err(|error| issue(path, IssueCode::ZipUnreadable, error.to_string()))?;
    if content.len() as u64 > MAX_ENTRY_BYTES {
        let detail = "o arquivo passa de 20 MiB";
        return Err(issue(path, IssueCode::ZipLimitsExceeded, detail));
    }
    Ok(content)
}

/// Lê todas as entradas, ou devolve todos os problemas encontrados.
///
/// # Errors
///
/// Os problemas do arquivo: ilegível, acima dos limites, caminho perigoso ou desconhecido.
pub fn read_package(bytes: &[u8]) -> Result<Vec<RawFile>, Vec<ImportIssue>> {
    use IssueCode::{ZipLimitsExceeded as Limits, ZipUnreadable as Unreadable};
    if bytes.len() > MAX_ARCHIVE_BYTES {
        return Err(vec![issue("", Limits, "o arquivo passa de 50 MiB")]);
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| vec![issue("", Unreadable, error.to_string())])?;
    if archive.len() > MAX_ENTRIES {
        return Err(vec![issue("", Limits, "o pacote passa de 5.000 arquivos")]);
    }
    let (mut files, mut issues, mut total) = (Vec::new(), Vec::new(), 0_u64);
    for index in 0..archive.len() {
        let mut entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(error) => {
                issues.push(issue("", Unreadable, error.to_string()));
                continue;
            }
        };
        let path = entry.name().to_owned();
        if let Some(found) = path_issue(&path, entry.is_dir()) {
            issues.push(found);
        } else if !entry.is_dir() {
            match read_entry(&mut entry, &path) {
                Ok(bytes) => {
                    total += bytes.len() as u64;
                    files.push(RawFile { path, bytes });
                }
                Err(found) => issues.push(found),
            }
        }
        if total > MAX_UNCOMPRESSED_BYTES {
            return Err(vec![issue(
                "",
                Limits,
                "o pacote descompactado passa de 200 MiB",
            )]);
        }
    }
    if issues.is_empty() {
        Ok(files)
    } else {
        Err(issues)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::write::SimpleFileOptions;

    use super::*;

    fn zip_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in entries {
            let options = SimpleFileOptions::default();
            writer.start_file(*name, options).expect("entrada");
            writer.write_all(content).expect("conteúdo");
        }
        writer.finish().expect("zip").into_inner()
    }

    fn found(issues: &[ImportIssue]) -> Vec<(&str, IssueCode)> {
        issues.iter().map(|i| (i.path.as_str(), i.code)).collect()
    }

    #[test]
    fn rejects_path_traversal() {
        let bytes = zip_with(&[
            ("manifest.json", b"{}"),
            ("../fora.yaml", b"x: 1"),
            ("lessons/../../etc.yaml", b"x: 1"),
        ]);

        let issues = read_package(&bytes).expect_err("caminho perigoso");

        assert_eq!(
            found(&issues),
            vec![
                ("../fora.yaml", IssueCode::UnsafePath),
                ("lessons/../../etc.yaml", IssueCode::UnsafePath),
            ]
        );
    }

    #[test]
    fn rejects_file_outside_package_folders() {
        let bytes = zip_with(&[("manifest.json", b"{}"), ("scripts/run.sh", b"echo")]);

        let issues = read_package(&bytes).expect_err("arquivo desconhecido");

        assert_eq!(
            found(&issues),
            vec![("scripts/run.sh", IssueCode::UnknownFile)]
        );
    }

    #[test]
    fn rejects_bytes_that_are_not_a_zip() {
        let issues = read_package(b"isto nao e um zip").expect_err("ilegível");

        assert_eq!(found(&issues), vec![("", IssueCode::ZipUnreadable)]);
    }

    #[test]
    fn reads_known_files() {
        let bytes = zip_with(&[
            ("manifest.json", b"{}"),
            ("questions/q-1.yaml", b"id: q-1"),
            ("media/a.webp", b"RIFF"),
        ]);

        let files = read_package(&bytes).expect("pacote");

        assert_eq!(files.len(), 3);
        assert_eq!(files[1].bytes, b"id: q-1");
    }
}
