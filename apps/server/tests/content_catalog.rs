mod content_fixtures;
mod support;

use content_fixtures::{sample_files, sample_package_zip, sample_yaml, upload_form};
use reqwest::Client;
use serde_json::Value;
use support::identity::signed_in_client;
use support::{TestApp, spawn_app};
use uuid::Uuid;

async fn imported_app() -> (TestApp, Client) {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;
    let response = client
        .post(format!("{}/api/v1/content-packages", app.address))
        .multipart(upload_form(sample_package_zip()))
        .send()
        .await
        .expect("importação");
    assert_eq!(response.status().as_u16(), 201);
    (app, client)
}

async fn get_json(client: &Client, app: &TestApp, path: &str) -> Value {
    let response = client
        .get(format!("{}{path}", app.address))
        .send()
        .await
        .expect("requisição");
    assert_eq!(response.status().as_u16(), 200, "{path}");
    response.json().await.expect("json")
}

async fn id_of(app: &TestApp, table: &str, key: &str) -> Uuid {
    sqlx::query_scalar(&format!("select id from {table} where item_key = $1"))
        .bind(key)
        .fetch_one(&app.db)
        .await
        .expect("item importado")
}

fn manifest() -> Value {
    serde_json::from_slice(&sample_files()["manifest.json"]).expect("manifesto")
}

/// Fonte, ano, licença e procedência do YAML, com fonte e licença do manifesto quando faltam.
fn expected_origin(yaml: &Value) -> (Value, Value, Value, Value) {
    let manifest = manifest();
    (
        yaml.get("source")
            .cloned()
            .unwrap_or(manifest["source"].clone()),
        yaml.get("year").cloned().unwrap_or(Value::Null),
        yaml.get("license")
            .cloned()
            .unwrap_or(manifest["license"].clone()),
        yaml["provenance"].clone(),
    )
}

fn origin_of(body: &Value) -> (Value, Value, Value, Value) {
    (
        body["source"].clone(),
        body["year"].clone(),
        body["license"].clone(),
        body["provenance"].clone(),
    )
}

fn keys(folder: &str) -> Vec<String> {
    sample_files()
        .keys()
        .filter_map(|path| path.strip_prefix(&format!("{folder}/")))
        .filter_map(|name| name.strip_suffix(".yaml"))
        .map(str::to_owned)
        .collect()
}

#[tokio::test]
async fn imported_items_keep_source_year_license_and_provenance() {
    let (app, client) = imported_app().await;

    for key in keys("questions") {
        let id = id_of(&app, "questions", &key).await;
        let body = get_json(&client, &app, &format!("/api/v1/questions/{id}")).await;
        let yaml = sample_yaml(&format!("questions/{key}.yaml"));
        assert_eq!(origin_of(&body), expected_origin(&yaml), "questão {key}");
    }
    for key in keys("lessons") {
        let id = id_of(&app, "lessons", &key).await;
        let body = get_json(&client, &app, &format!("/api/v1/lessons/{id}")).await;
        let yaml = sample_yaml(&format!("lessons/{key}.yaml"));
        assert_eq!(origin_of(&body), expected_origin(&yaml), "lição {key}");
    }
}

#[tokio::test]
async fn question_endpoint_hides_answer_and_flags_ai_unreviewed() {
    let (app, client) = imported_app().await;

    for key in keys("questions") {
        let id = id_of(&app, "questions", &key).await;
        let body = get_json(&client, &app, &format!("/api/v1/questions/{id}")).await;
        assert!(
            body.get("answer").is_none(),
            "questão {key} expõe o gabarito"
        );
        let unreviewed =
            sample_yaml(&format!("questions/{key}.yaml"))["provenance"] == "ai_unreviewed";
        assert_eq!(body["ai_unreviewed"], unreviewed, "questão {key}");
    }
    let id = id_of(&app, "questions", "divisao-002").await;
    let body = get_json(&client, &app, &format!("/api/v1/questions/{id}")).await;
    assert_eq!(body["ai_unreviewed"], true);
    assert_eq!(body["options"].as_array().map(Vec::len), Some(5));
}

#[tokio::test]
async fn lesson_endpoint_returns_typed_blocks() {
    let (app, client) = imported_app().await;
    let id = id_of(&app, "lessons", "divisao-na-chave").await;

    let body = get_json(&client, &app, &format!("/api/v1/lessons/{id}")).await;

    let yaml = sample_yaml("lessons/divisao-na-chave.yaml");
    let types = |blocks: &Value| -> Vec<Value> {
        blocks
            .as_array()
            .expect("blocos")
            .iter()
            .map(|b| b["type"].clone())
            .collect()
    };
    assert_eq!(types(&body["blocks"]), types(&yaml["blocks"]));
    assert_eq!(
        body["block_count"],
        yaml["blocks"].as_array().map(Vec::len).expect("blocos")
    );
    let media_id: Uuid = sqlx::query_scalar("select id from media_assets where package_path = $1")
        .bind("media/tabuada-do-2.webp")
        .fetch_one(&app.db)
        .await
        .expect("mídia");
    let media = body["blocks"]
        .as_array()
        .expect("blocos")
        .iter()
        .find(|b| b["type"] == "media")
        .expect("bloco de mídia");
    assert_eq!(media["src"], format!("/api/v1/media/{media_id}"));
}

#[tokio::test]
async fn media_is_served_with_nosniff() {
    let (app, client) = imported_app().await;
    let id: Uuid = sqlx::query_scalar("select id from media_assets where package_path = $1")
        .bind("media/tabuada-do-2.webp")
        .fetch_one(&app.db)
        .await
        .expect("mídia");

    let response = client
        .get(format!("{}/api/v1/media/{id}", app.address))
        .send()
        .await
        .expect("requisição");

    assert_eq!(response.status().as_u16(), 200);
    let headers = response.headers().clone();
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(headers["content-type"], "image/webp");
    assert_eq!(headers["content-disposition"], "inline");
    let bytes = response.bytes().await.expect("corpo");
    assert_eq!(
        bytes.as_ref(),
        sample_files()["media/tabuada-do-2.webp"].as_slice()
    );
}

#[tokio::test]
async fn unknown_lesson_is_not_found() {
    let (app, client) = imported_app().await;

    let response = client
        .get(format!("{}/api/v1/lessons/{}", app.address, Uuid::nil()))
        .send()
        .await
        .expect("requisição");

    assert_eq!(response.status().as_u16(), 404);
}
