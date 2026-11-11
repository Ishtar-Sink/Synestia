mod support;

use serde_json::{Value, json};
use support::spawn_app;

#[tokio::test]
async fn healthz_reports_database_ok() {
    let app = spawn_app().await;
    let response = app
        .client
        .get(format!("{}/healthz", app.address))
        .send()
        .await
        .expect("GET /healthz");
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await.expect("JSON");
    assert_eq!(body, json!({"status": "ok", "database": "ok"}));
}

#[tokio::test]
async fn init_migration_creates_set_updated_at() {
    let app = spawn_app().await;
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pg_proc WHERE proname = 'set_updated_at'")
            .fetch_one(&app.db)
            .await
            .expect("consulta");
    assert_eq!(count, 1);
}
