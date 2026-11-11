mod support;

use serde_json::Value;
use support::spawn_app;

#[tokio::test]
async fn unsafe_request_without_origin_is_rejected() {
    let app = spawn_app().await;
    let response = reqwest::Client::new()
        .post(format!("{}/api/v1/nada", app.address))
        .send()
        .await
        .expect("POST");
    assert_eq!(response.status(), 403);
    let body: Value = response.json().await.expect("JSON");
    assert_eq!(body["code"], "csrf_rejected");
}

#[tokio::test]
async fn unsafe_request_from_foreign_origin_is_rejected() {
    let app = spawn_app().await;
    let response = reqwest::Client::new()
        .post(format!("{}/api/v1/nada", app.address))
        .header("Origin", "https://evil.example")
        .send()
        .await
        .expect("POST");
    assert_eq!(response.status(), 403);
}

#[tokio::test]
async fn unsafe_request_from_same_origin_passes() {
    let app = spawn_app().await;
    let response = app
        .client
        .post(format!("{}/api/v1/nada", app.address))
        .send()
        .await
        .expect("POST");
    assert_eq!(response.status(), 404);
    let body: Value = response.json().await.expect("JSON");
    assert_eq!(body["code"], "not_found");
}

#[tokio::test]
async fn safe_request_without_origin_is_allowed() {
    let app = spawn_app().await;
    let response = reqwest::Client::new()
        .get(format!("{}/api/v1/nada", app.address))
        .send()
        .await
        .expect("GET");
    assert_eq!(response.status(), 404);
}
