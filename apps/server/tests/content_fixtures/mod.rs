//! O pacote de exemplo (`fixtures/sample-package/`) compactado em memória, com variações.

// cada binário de teste usa só parte do apoio
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};
use zip::write::SimpleFileOptions;

pub fn sample_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample-package")
}

/// Os arquivos do pacote de exemplo, por caminho relativo.
pub fn sample_files() -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("pasta do pacote") {
            let path = entry.expect("entrada").path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .expect("dentro do pacote")
                    .to_string_lossy()
                    .replace('\\', "/");
                files.insert(relative, std::fs::read(&path).expect("arquivo"));
            }
        }
    }
    let root = sample_dir();
    let mut files = BTreeMap::new();
    walk(&root, &root, &mut files);
    files
}

pub fn zip_files(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in files {
        writer
            .start_file(name.as_str(), SimpleFileOptions::default())
            .expect("entrada");
        writer.write_all(content).expect("conteúdo");
    }
    writer.finish().expect("zip").into_inner()
}

pub fn sample_package_zip() -> Vec<u8> {
    zip_files(&sample_files())
}

/// O pacote de exemplo com arquivos trocados, removidos ou acrescentados antes de compactar.
pub fn sample_package_zip_with(edit: impl FnOnce(&mut BTreeMap<String, Vec<u8>>)) -> Vec<u8> {
    let mut files = sample_files();
    edit(&mut files);
    zip_files(&files)
}

/// As contagens esperadas no relatório, a partir das pastas do pacote de exemplo.
pub fn sample_counts() -> Value {
    let files = sample_files();
    let count = |folder: &str| {
        files
            .keys()
            .filter(|path| path.starts_with(&format!("{folder}/")))
            .count()
    };
    let topics: usize = files
        .iter()
        .filter(|(path, _)| path.starts_with("themes/"))
        .map(|(_, bytes)| {
            let theme: Value = serde_yaml_ng::from_slice(bytes).expect("tema");
            theme["topics"].as_array().map_or(0, Vec::len)
        })
        .sum();
    json!({
        "themes": count("themes"),
        "topics": topics,
        "lessons": count("lessons"),
        "questions": count("questions"),
        "cards": count("cards"),
        "essays": count("essays"),
        "mock_exams": count("mock-exams"),
        "media": count("media"),
    })
}

/// O YAML de um arquivo do pacote de exemplo, como `serde_json::Value`.
pub fn sample_yaml(path: &str) -> Value {
    serde_yaml_ng::from_slice(&sample_files()[path]).expect("yaml")
}

pub fn upload_form(bytes: Vec<u8>) -> Form {
    Form::new().part(
        "package",
        Part::bytes(bytes)
            .file_name("pacote.zip")
            .mime_str("application/zip")
            .expect("mime"),
    )
}
