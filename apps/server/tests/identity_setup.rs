mod support;

use serde_json::{Value, json};
use support::identity::{EMAIL, enroll_account, login_body, new_client, post_json, totp_code};
use support::spawn_app;
use time::Duration;

fn setup_body() -> Value {
    json!({
        "name": "Estudante",
        "email": EMAIL,
        "password": "senha-de-16-chars",
        "time_zone": "America/Sao_Paulo",
    })
}

async fn get_json(client: &reqwest::Client, url: String) -> (u16, Value) {
    let response = client.get(url).send().await.expect("requisição");
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

#[tokio::test]
async fn setup_creates_admin_account_when_instance_is_empty() {
    let app = spawn_app().await;
    let (_, status) = get_json(&app.client, format!("{}/api/v1/setup", app.address)).await;
    assert_eq!(status["needed"], true);

    let response = post_json(&app.client, &app, "/api/v1/setup", &setup_body()).await;
    assert_eq!(response.status(), 201);
    let cookie = response
        .headers()
        .get("set-cookie")
        .expect("cookie")
        .to_str()
        .expect("texto")
        .to_owned();
    assert!(cookie.starts_with("synestia_session="));
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
}

#[tokio::test]
async fn setup_rejects_second_account_with_setup_already_done() {
    let app = spawn_app().await;
    post_json(&app.client, &app, "/api/v1/setup", &setup_body()).await;
    let other = new_client(&app);
    let second = post_json(&other, &app, "/api/v1/setup", &setup_body()).await;
    assert_eq!(second.status(), 409);
    let problem: Value = second.json().await.expect("json");
    assert_eq!(problem["code"], "setup_already_done");
    let (_, status) = get_json(&other, format!("{}/api/v1/setup", app.address)).await;
    assert_eq!(status["needed"], false);
}

#[tokio::test]
async fn study_routes_require_confirmed_totp() {
    let app = spawn_app().await;
    post_json(&app.client, &app, "/api/v1/setup", &setup_body()).await;
    let url = format!("{}/api/v1/account", app.address);
    let (status, problem) = get_json(&app.client, url.clone()).await;
    assert_eq!(
        (status, problem["code"].as_str()),
        (403, Some("totp_required"))
    );

    let started: Value = post_json(
        &app.client,
        &app,
        "/api/v1/account/totp",
        &json!({ "step": "start" }),
    )
    .await
    .json()
    .await
    .expect("json");
    assert!(
        started["otpauth_uri"]
            .as_str()
            .expect("uri")
            .starts_with("otpauth://totp/")
    );
    let code = totp_code(started["secret"].as_str().expect("segredo"), &app);
    let body = json!({ "step": "confirm", "code": code });
    let confirmed = post_json(&app.client, &app, "/api/v1/account/totp", &body).await;
    assert_eq!(confirmed.status(), 200);
    let (status, profile) = get_json(&app.client, url).await;
    assert_eq!(status, 200);
    assert_eq!(profile["email"], EMAIL);
}

#[tokio::test]
async fn totp_confirmation_rejects_wrong_code() {
    let app = spawn_app().await;
    post_json(&app.client, &app, "/api/v1/setup", &setup_body()).await;
    post_json(
        &app.client,
        &app,
        "/api/v1/account/totp",
        &json!({ "step": "start" }),
    )
    .await;
    let body = json!({ "step": "confirm", "code": "000000" });
    let response = post_json(&app.client, &app, "/api/v1/account/totp", &body).await;
    assert_eq!(response.status(), 422);
    let problem: Value = response.json().await.expect("json");
    assert_eq!(problem["code"], "totp_invalid");
}

#[tokio::test]
async fn login_requires_password_and_totp() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    app.clock.advance(Duration::seconds(30));
    let client = new_client(&app);
    let without = post_json(&client, &app, "/api/v1/sessions", &login_body(None)).await;
    assert_eq!(without.status(), 401);
    let wrong = post_json(
        &client,
        &app,
        "/api/v1/sessions",
        &login_body(Some("000000")),
    )
    .await;
    assert_eq!(wrong.status(), 401);
    let code = totp_code(&enrolled.secret, &app);
    let ok = post_json(&client, &app, "/api/v1/sessions", &login_body(Some(&code))).await;
    assert_eq!(ok.status(), 201);
}

#[tokio::test]
async fn totp_code_cannot_be_reused() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    app.clock.advance(Duration::seconds(30));
    let code = totp_code(&enrolled.secret, &app);
    let first = post_json(
        &new_client(&app),
        &app,
        "/api/v1/sessions",
        &login_body(Some(&code)),
    )
    .await;
    assert_eq!(first.status(), 201);
    let again = post_json(
        &new_client(&app),
        &app,
        "/api/v1/sessions",
        &login_body(Some(&code)),
    )
    .await;
    assert_eq!(again.status(), 401);
}

#[tokio::test]
async fn recovery_code_signs_in_once() {
    let app = spawn_app().await;
    let enrolled = enroll_account(&app).await;
    let recovery = &enrolled.recovery_codes[0];
    assert_eq!(enrolled.recovery_codes.len(), 8);
    let first = post_json(
        &new_client(&app),
        &app,
        "/api/v1/sessions",
        &login_body(Some(recovery)),
    )
    .await;
    assert_eq!(first.status(), 201);
    let again = post_json(
        &new_client(&app),
        &app,
        "/api/v1/sessions",
        &login_body(Some(recovery)),
    )
    .await;
    assert_eq!(again.status(), 401);
}
