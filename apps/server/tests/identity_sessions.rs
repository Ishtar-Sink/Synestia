mod support;

use serde_json::{Value, json};
use support::identity::{
    EMAIL, PASSWORD, enroll_account, login_body, new_client, post_json, totp_code,
};
use support::{TestApp, spawn_app};
use time::Duration;

async fn status_of(client: &reqwest::Client, app: &TestApp, path: &str) -> (u16, Value) {
    let response = client
        .get(format!("{}{path}", app.address))
        .send()
        .await
        .expect("requisição");
    (
        response.status().as_u16(),
        response.json().await.unwrap_or(Value::Null),
    )
}

fn wrong_login() -> Value {
    json!({ "email": EMAIL, "password": "senha-errada-123", "totp": null })
}

/// Entra de novo, andando o relógio 30 s para o código TOTP ser de um passo novo.
async fn login_again(app: &TestApp, secret: &str) -> (reqwest::Client, Value) {
    app.clock.advance(Duration::seconds(30));
    let client = new_client(app);
    let code = totp_code(secret, app);
    let response = post_json(&client, app, "/api/v1/sessions", &login_body(Some(&code))).await;
    assert_eq!(response.status(), 201);
    (client, response.json().await.expect("json"))
}

#[tokio::test]
async fn login_lockout_grows_with_each_failure() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    let client = new_client(&app);
    for attempt in 1_u32..=10 {
        let response = post_json(&client, &app, "/api/v1/sessions", &wrong_login()).await;
        if attempt < 3 {
            assert_eq!(response.status(), 401, "tentativa {attempt}");
            continue;
        }
        assert_eq!(response.status(), 429, "tentativa {attempt}");
        let retry: i64 = response.headers()["retry-after"]
            .to_str()
            .expect("texto")
            .parse()
            .expect("segundos");
        assert_eq!(retry, 1_i64 << (attempt - 3), "tentativa {attempt}");
        app.clock.advance(Duration::seconds(retry));
    }
    let (_, created) = login_again(&app, &enrolled.secret).await;
    assert_eq!(created["totp_verified"], true);
}

#[tokio::test]
async fn login_failure_message_is_the_same_for_unknown_email() {
    let app = spawn_app().await;
    enroll_account(&app).await;
    let client = new_client(&app);
    let unknown = json!({ "email": "ninguem@synestia.test", "password": PASSWORD, "totp": null });
    let first = post_json(&client, &app, "/api/v1/sessions", &unknown).await;
    let second = post_json(&client, &app, "/api/v1/sessions", &wrong_login()).await;
    assert_eq!(first.status(), second.status());
    assert_eq!(
        first.text().await.expect("corpo"),
        second.text().await.expect("corpo")
    );
}

#[tokio::test]
async fn setup_attempts_are_rate_limited() {
    let app = spawn_app().await;
    enroll_account(&app).await;
    let client = new_client(&app);
    let body = json!({
        "name": "Outra", "email": "outra@synestia.test",
        "password": PASSWORD, "time_zone": "America/Sao_Paulo",
    });
    let mut statuses = Vec::new();
    for _ in 0..4 {
        statuses.push(
            post_json(&client, &app, "/api/v1/setup", &body)
                .await
                .status()
                .as_u16(),
        );
    }
    assert_eq!(statuses, [409, 409, 429, 429]);
}

#[tokio::test]
async fn revoked_session_loses_access() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    let (first, _) = login_again(&app, &enrolled.secret).await;
    let (second, created) = login_again(&app, &enrolled.secret).await;
    let id = created["session_id"].as_str().expect("id");
    let revoked = first
        .delete(format!("{}/api/v1/sessions/{id}", app.address))
        .send()
        .await
        .expect("requisição");
    assert_eq!(revoked.status(), 204);
    let (status, problem) = status_of(&second, &app, "/api/v1/account").await;
    assert_eq!(
        (status, problem["code"].as_str()),
        (401, Some("unauthenticated"))
    );
    let (status, _) = status_of(&first, &app, "/api/v1/account").await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn sessions_list_marks_current_session() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    let (second, created) = login_again(&app, &enrolled.secret).await;
    let (status, list) = status_of(&second, &app, "/api/v1/sessions").await;
    assert_eq!(status, 200);
    let sessions = list.as_array().expect("lista");
    assert_eq!(sessions.len(), 2);
    let current: Vec<_> = sessions.iter().filter(|s| s["current"] == true).collect();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0]["id"], created["session_id"]);
}

#[tokio::test]
async fn idle_session_expires_after_five_minutes() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    app.clock.advance(Duration::minutes(5));
    let (status, problem) = status_of(&enrolled.client, &app, "/api/v1/account").await;
    assert_eq!(
        (status, problem["code"].as_str()),
        (401, Some("unauthenticated"))
    );
}

#[tokio::test]
async fn activity_extends_idle_deadline() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    for _ in 0..3 {
        app.clock.advance(Duration::minutes(4));
        let (status, _) = status_of(&enrolled.client, &app, "/api/v1/account").await;
        assert_eq!(status, 200);
    }
}
