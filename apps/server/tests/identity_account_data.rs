mod support;

use std::io::Read;

use serde_json::{Value, json};
use support::identity::{PASSWORD, enroll_account, totp_code};
use support::{TestApp, spawn_app};
use time::Duration;

async fn put_json(client: &reqwest::Client, app: &TestApp, path: &str, body: &Value) -> u16 {
    client
        .put(format!("{}{path}", app.address))
        .json(body)
        .send()
        .await
        .expect("requisição")
        .status()
        .as_u16()
}

async fn profile(client: &reqwest::Client, app: &TestApp) -> Value {
    client
        .get(format!("{}/api/v1/account", app.address))
        .send()
        .await
        .expect("requisição")
        .json()
        .await
        .expect("json")
}

async fn create_study_probe(app: &TestApp) {
    sqlx::query("create table study_probe (account_id uuid not null, note text not null)")
        .execute(&app.db)
        .await
        .expect("tabela");
    sqlx::query("insert into study_probe select id, 'anotação' from accounts")
        .execute(&app.db)
        .await
        .expect("linha");
}

#[tokio::test]
async fn target_date_can_be_set_changed_and_removed() {
    let app = spawn_app().await;
    let client = enroll_account(&app).await.client;
    let path = "/api/v1/account/target-date";
    let first = json!({ "exam_name": "Vestibular IFRS", "date": "2026-12-06" });
    assert_eq!(put_json(&client, &app, path, &first).await, 204);
    let stored = profile(&client, &app).await;
    assert_eq!(stored["target_exam_name"], "Vestibular IFRS");
    assert_eq!(stored["target_date"], "2026-12-06");

    let second = json!({ "exam_name": "Simulado", "date": "2026-12-20" });
    assert_eq!(put_json(&client, &app, path, &second).await, 204);
    assert_eq!(profile(&client, &app).await["target_date"], "2026-12-20");

    let removed = client
        .delete(format!("{}{path}", app.address))
        .send()
        .await
        .expect("requisição");
    assert_eq!(removed.status(), 204);
    let cleared = profile(&client, &app).await;
    assert!(cleared["target_date"].is_null() && cleared["target_exam_name"].is_null());
}

#[tokio::test]
async fn session_timeout_accepts_known_values() {
    let app = spawn_app().await;
    let client = enroll_account(&app).await.client;
    let path = "/api/v1/account/session-timeout";
    assert_eq!(
        put_json(&client, &app, path, &json!({ "minutes": 15 })).await,
        204
    );
    assert_eq!(profile(&client, &app).await["session_idle_minutes"], 15);
    assert_eq!(
        put_json(&client, &app, path, &json!({ "minutes": 7 })).await,
        422
    );
}

#[tokio::test]
async fn export_json_contains_account_and_study_sections() {
    let app = spawn_app().await;
    let client = enroll_account(&app).await.client;
    create_study_probe(&app).await;
    let response = client
        .get(format!("{}/api/v1/account/export?format=json", app.address))
        .send()
        .await
        .expect("requisição");
    assert!(
        response.headers()["content-disposition"]
            .to_str()
            .expect("texto")
            .contains("attachment; filename=\"synestia-dados.json\"")
    );
    let text = response.text().await.expect("corpo");
    assert!(!text.contains("password_hash") && !text.contains("totp_secret"));
    let body: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(body["account"]["email"], "estudante@synestia.test");
    assert_eq!(body["sections"]["study_probe"][0]["note"], "anotação");
}

#[tokio::test]
async fn export_csv_is_zip_with_one_file_per_section() {
    let app = spawn_app().await;
    let client = enroll_account(&app).await.client;
    create_study_probe(&app).await;
    let bytes = client
        .get(format!("{}/api/v1/account/export?format=csv", app.address))
        .send()
        .await
        .expect("requisição")
        .bytes()
        .await
        .expect("corpo");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip");
    let mut names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    names.sort();
    assert_eq!(names, ["account.csv", "study_probe.csv"]);
    let mut probe = String::new();
    archive
        .by_name("study_probe.csv")
        .expect("arquivo")
        .read_to_string(&mut probe)
        .expect("texto");
    assert!(probe.starts_with("account_id,note") && probe.contains("anotação"));
}

#[tokio::test]
async fn delete_account_anonymizes_and_keeps_study_rows() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    create_study_probe(&app).await;
    app.clock.advance(Duration::seconds(30));
    let code = totp_code(&enrolled.secret, &app);
    let response = enrolled
        .client
        .delete(format!("{}/api/v1/account", app.address))
        .json(&json!({ "password": PASSWORD, "totp": code }))
        .send()
        .await
        .expect("requisição");
    assert_eq!(response.status(), 204);

    let row: (bool, Option<String>, Option<String>) =
        sqlx::query_as("select deleted_at is not null, email, password_hash from accounts")
            .fetch_one(&app.db)
            .await
            .expect("conta");
    assert_eq!(row, (true, None, None));
    let kept: i64 = sqlx::query_scalar(
        "select count(*) from study_probe p join accounts a on a.id = p.account_id",
    )
    .fetch_one(&app.db)
    .await
    .expect("contagem");
    assert_eq!(kept, 1);
    assert_eq!(
        enrolled
            .client
            .get(format!("{}/api/v1/account", app.address))
            .send()
            .await
            .expect("req")
            .status(),
        401
    );
    let setup: Value = enrolled
        .client
        .get(format!("{}/api/v1/setup", app.address))
        .send()
        .await
        .expect("req")
        .json()
        .await
        .expect("json");
    assert_eq!(setup["needed"], true);
}

#[tokio::test]
async fn delete_account_requires_password_and_totp() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    app.clock.advance(Duration::seconds(30));
    let code = totp_code(&enrolled.secret, &app);
    let attempts = [
        json!({ "password": "senha-errada-123", "totp": code }),
        json!({ "password": PASSWORD, "totp": null }),
    ];
    for body in attempts {
        let response = enrolled
            .client
            .delete(format!("{}/api/v1/account", app.address))
            .json(&body)
            .send()
            .await
            .expect("requisição");
        assert_eq!(response.status(), 401);
    }
    assert_eq!(
        profile(&enrolled.client, &app).await["email"],
        "estudante@synestia.test"
    );
}
