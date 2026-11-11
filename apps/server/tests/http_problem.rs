mod support;

use serde_json::Value;
use support::spawn_app;

#[tokio::test]
async fn unknown_api_route_returns_problem_json() {
    let app = spawn_app().await;
    let response = app
        .client
        .get(format!("{}/api/v1/nada", app.address))
        .send()
        .await
        .expect("GET");
    assert_eq!(response.status(), 404);
    assert_eq!(
        response.headers()["content-type"],
        "application/problem+json"
    );
    let body: Value = response.json().await.expect("JSON");
    assert_eq!(body["status"], 404);
    assert_eq!(body["code"], "not_found");
}
