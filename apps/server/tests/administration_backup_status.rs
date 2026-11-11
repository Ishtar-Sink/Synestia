mod support;

use serde_json::Value;
use support::identity::{new_client, signed_in_client};
use support::{TestApp, spawn_app};
use synestia_server::administration::application::backup_status_query::backup_status;
use synestia_server::administration::application::ports::BackupLog;
use synestia_server::administration::infrastructure::pg_backup_log::PgBackupLog;
use synestia_server::http::state::Clock;
use time::Duration;
use uuid::Uuid;

async fn get_status(client: &reqwest::Client, app: &TestApp) -> (u16, Value) {
    let response = client
        .get(format!("{}/api/v1/admin/backup-status", app.address))
        .send()
        .await
        .expect("requisição");
    let status = response.status().as_u16();
    (status, response.json().await.expect("json"))
}

async fn stale_after(app: &TestApp, age: Duration) -> bool {
    let log = PgBackupLog::new(app.db.clone());
    let finished_at = app.clock.now() - age;
    log.record(Uuid::now_v7(), "s.synbak", 10, finished_at)
        .await
        .expect("registro");
    backup_status(&log, app.clock.as_ref())
        .await
        .expect("estado")
        .is_stale
}

#[tokio::test]
async fn backup_status_requires_session() {
    let app = spawn_app().await;

    let (status, body) = get_status(&new_client(&app), &app).await;

    assert_eq!(status, 401);
    assert_eq!(body["code"], "unauthenticated");
}

#[tokio::test]
async fn backup_status_is_served_to_signed_in_account() {
    let app = spawn_app().await;
    let client = signed_in_client(&app).await;

    let (status, body) = get_status(&client, &app).await;

    assert_eq!(status, 200, "{body}");
    assert_eq!(body["last_backup_at"], Value::Null);
    assert_eq!(body["is_stale"], true);
    assert_eq!(body["stale_after_days"], 7);
}

#[tokio::test]
async fn backup_status_is_stale_eight_days_after_last_backup() {
    let app = spawn_app().await;

    assert!(stale_after(&app, Duration::days(8)).await);
}

#[tokio::test]
async fn backup_status_is_fresh_right_after_backup() {
    let app = spawn_app().await;

    assert!(!stale_after(&app, Duration::hours(1)).await);
}
