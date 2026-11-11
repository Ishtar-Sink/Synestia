mod content_fixtures;
mod support;

use content_fixtures::{sample_counts, sample_package_zip, sample_package_zip_with, upload_form};
use reqwest::Client;
use serde_json::Value;
use support::identity::{new_client, signed_in_client};
use support::{TestApp, spawn_app};

async fn upload(client: &Client, app: &TestApp, bytes: Vec<u8>) -> (u16, Value) {
    let response = client
        .post(format!("{}/api/v1/content-packages", app.address))
        .multipart(upload_form(bytes))
        .send()
        .await
        .expect("requisição");
    let status = response.status().as_u16();
    (status, response.json().await.expect("json"))
}

async fn count(app: &TestApp, table: &str) -> i64 {
    sqlx::query_scalar(&format!("select count(*) from {table}"))
        .fetch_one(&app.db)
        .await
        .expect("contagem")
}

#[rustfmt::skip]
const TABLES: [&str; 10] = [
    "content_packages", "themes", "topics", "lessons", "questions", "cards", "essay_prompts",
    "mock_exams", "mock_exam_questions", "media_assets",
];

async fn all_counts(app: &TestApp) -> Vec<i64> {
    let mut counts = Vec::new();
    for table in TABLES {
        counts.push(count(app, table).await);
    }
    counts
}

async fn assert_nothing_stored(app: &TestApp) {
    for table in ["content_packages", "questions", "lessons", "media_assets"] {
        assert_eq!(count(app, table).await, 0, "{table} deveria estar vazia");
    }
    let media = app.data_dir.path().join("media");
    let files = std::fs::read_dir(&media).map_or(0, Iterator::count);
    assert_eq!(files, 0, "nenhum arquivo em {}", media.display());
}

fn errors(body: &Value) -> Vec<(String, String, String)> {
    body["errors"]
        .as_array()
        .expect("lista de erros")
        .iter()
        .map(|e| {
            let field = |name: &str| e[name].as_str().unwrap_or_default().to_owned();
            (field("path"), field("pointer"), field("code"))
        })
        .collect()
}

fn without_answer(files: &mut std::collections::BTreeMap<String, Vec<u8>>, path: &str) {
    let yaml = String::from_utf8(files[path].clone()).expect("utf-8");
    let edited: Vec<&str> = yaml
        .lines()
        .filter(|line| !line.starts_with("answer:"))
        .collect();
    let edited = edited.join("\n");
    files.insert(path.to_owned(), edited.into_bytes());
}

#[tokio::test]
async fn valid_package_is_imported_with_report() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;

    let (status, body) = upload(&client, &app, sample_package_zip()).await;

    assert_eq!(status, 201, "{body}");
    assert_eq!(body["package_key"], "synestia-exemplo");
    assert_eq!(body["version"], "1.0.0");
    let stages: Vec<_> = body["stages"]
        .as_array()
        .expect("etapas")
        .iter()
        .map(|s| (s["stage"].clone(), s["status"].clone()))
        .collect();
    assert_eq!(
        stages,
        ["read", "validate", "media", "store"].map(|s| (Value::from(s), Value::from("done")))
    );
    assert_eq!(body["counts"], sample_counts());
    assert_eq!(count(&app, "questions").await, 2);
}

#[tokio::test]
async fn package_without_answer_is_rejected_and_nothing_is_stored() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;
    let bytes =
        sample_package_zip_with(|files| without_answer(files, "questions/divisao-001.yaml"));

    let (status, body) = upload(&client, &app, bytes).await;

    assert_eq!(status, 422, "{body}");
    assert_eq!(body["code"], "package_invalid");
    assert!(
        errors(&body).contains(&(
            "questions/divisao-001.yaml".to_owned(),
            "/answer".to_owned(),
            "schema_violation".to_owned()
        )),
        "{body}"
    );
    assert_nothing_stored(&app).await;
}

#[tokio::test]
async fn single_invalid_item_among_many_rejects_whole_package() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;
    let bytes =
        sample_package_zip_with(|files| without_answer(files, "questions/divisao-002.yaml"));

    let (status, body) = upload(&client, &app, bytes).await;

    assert_eq!(status, 422, "{body}");
    let paths: Vec<_> = errors(&body).into_iter().map(|(path, ..)| path).collect();
    assert_eq!(paths, vec!["questions/divisao-002.yaml".to_owned()]);
    assert_nothing_stored(&app).await;
}

#[tokio::test]
async fn fake_png_media_is_rejected() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;
    let bytes = sample_package_zip_with(|files| {
        let mut elf = b"\x7fELF\x02\x01\x01\x00".to_vec();
        elf.extend_from_slice(&[0; 56]);
        files.insert("media/grafico.png".to_owned(), elf);
    });

    let (status, body) = upload(&client, &app, bytes).await;

    assert_eq!(status, 422, "{body}");
    assert_eq!(
        errors(&body),
        vec![(
            "media/grafico.png".to_owned(),
            String::new(),
            "media_type_mismatch".to_owned()
        )]
    );
    assert_nothing_stored(&app).await;
}

#[tokio::test]
async fn reimporting_same_version_is_rejected_as_duplicate() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;
    let (first, _) = upload(&client, &app, sample_package_zip()).await;
    assert_eq!(first, 201);
    let before = all_counts(&app).await;

    let (status, body) = upload(&client, &app, sample_package_zip()).await;

    assert_eq!(status, 409, "{body}");
    assert_eq!(body["code"], "package_duplicate");
    assert_eq!(all_counts(&app).await, before);
}

#[tokio::test]
async fn path_traversal_entry_is_rejected() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;
    let bytes = sample_package_zip_with(|files| {
        files.insert("../fora.yaml".to_owned(), b"id: fora".to_vec());
    });

    let (status, body) = upload(&client, &app, bytes).await;

    assert_eq!(status, 422, "{body}");
    assert_eq!(
        errors(&body),
        vec![(
            "../fora.yaml".to_owned(),
            String::new(),
            "unsafe_path".to_owned()
        )]
    );
    assert_nothing_stored(&app).await;
}

#[tokio::test]
async fn import_requires_authentication() {
    let app = spawn_app().await;
    let client = new_client(&app);

    let (status, body) = upload(&client, &app, sample_package_zip()).await;

    assert_eq!(status, 401, "{body}");
    assert_nothing_stored(&app).await;
}
