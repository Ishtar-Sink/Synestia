//! Apoio aos testes: conta criada, 2FA confirmado e cliente autenticado.

use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderValue, ORIGIN};
use serde_json::{Value, json};
use totp_rs::{Algorithm, Secret, TOTP};

use super::TestApp;

pub const EMAIL: &str = "estudante@synestia.test";
pub const PASSWORD: &str = "senha-de-16-chars";

pub struct Enrolled {
    pub client: Client,
    pub secret: String,
    pub recovery_codes: Vec<String>,
}

/// Cliente HTTP igual ao do `spawn_app()`: cookies e `Origin`, por causa do CSRF.
pub fn new_client(app: &TestApp) -> Client {
    let mut headers = HeaderMap::new();
    headers.insert(ORIGIN, HeaderValue::from_str(&app.address).expect("origem"));
    Client::builder()
        .cookie_store(true)
        .default_headers(headers)
        .build()
        .expect("cliente HTTP")
}

/// Código TOTP válido no horário do relógio fixo do app.
pub fn totp_code(secret: &str, app: &TestApp) -> String {
    let bytes = Secret::Encoded(secret.to_owned())
        .to_bytes()
        .expect("base32");
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        bytes,
        Some("Synestia".to_owned()),
        EMAIL.to_owned(),
    )
    .expect("totp");
    let now = u64::try_from(app.clock_unix()).expect("data positiva");
    totp.generate(now)
}

pub async fn post_json(
    client: &Client,
    app: &TestApp,
    path: &str,
    body: &Value,
) -> reqwest::Response {
    client
        .post(format!("{}{path}", app.address))
        .json(body)
        .send()
        .await
        .expect("requisição")
}

pub fn login_body(totp: Option<&str>) -> Value {
    json!({ "email": EMAIL, "password": PASSWORD, "totp": totp })
}

/// Primeiro acesso e 2FA confirmado, com o segredo e os códigos de recuperação.
pub async fn enroll_account(app: &TestApp) -> Enrolled {
    let client = new_client(app);
    let setup = json!({
        "name": "Estudante",
        "email": EMAIL,
        "password": PASSWORD,
        "time_zone": "America/Sao_Paulo",
    });
    let created = post_json(&client, app, "/api/v1/setup", &setup).await;
    assert_eq!(created.status(), 201, "primeiro acesso");
    let started: Value = post_json(
        &client,
        app,
        "/api/v1/account/totp",
        &json!({ "step": "start" }),
    )
    .await
    .json()
    .await
    .expect("json");
    let secret = started["secret"].as_str().expect("segredo").to_owned();
    let code = totp_code(&secret, app);
    let confirmed = post_json(
        &client,
        app,
        "/api/v1/account/totp",
        &json!({ "step": "confirm", "code": code }),
    )
    .await;
    assert_eq!(confirmed.status(), 200, "confirmação do TOTP");
    let body: Value = confirmed.json().await.expect("json");
    let recovery_codes = body["recovery_codes"]
        .as_array()
        .expect("códigos")
        .iter()
        .map(|c| c.as_str().expect("texto").to_owned())
        .collect();
    Enrolled {
        client,
        secret,
        recovery_codes,
    }
}

/// Cliente autenticado, com o 2FA confirmado, para os testes dos outros contextos.
pub async fn signed_in_client(app: &TestApp) -> Client {
    enroll_account(app).await.client
}
