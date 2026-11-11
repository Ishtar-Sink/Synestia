mod support;

use reqwest::Response;
use support::{spawn_app, spawn_app_with};

fn assert_security_headers(response: &Response) {
    let headers = response.headers();
    let csp = headers
        .get("content-security-policy")
        .expect("CSP presente")
        .to_str()
        .expect("CSP em texto");
    assert!(csp.contains("default-src 'self'"), "{csp}");
    assert!(!csp.contains("unsafe-inline"), "{csp}");
    assert!(csp.contains("frame-ancestors 'none'"), "{csp}");
    assert_eq!(headers["referrer-policy"], "no-referrer");
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert!(headers.get("strict-transport-security").is_none());
}

#[tokio::test]
async fn root_has_security_headers() {
    let app = spawn_app().await;
    let response = app.client.get(&app.address).send().await.expect("GET /");
    assert_security_headers(&response);
}

#[tokio::test]
async fn api_has_security_headers() {
    let app = spawn_app().await;
    let response = app
        .client
        .get(format!("{}/api/v1/nada", app.address))
        .send()
        .await
        .expect("GET /api/v1/nada");
    assert_security_headers(&response);
}

#[tokio::test]
async fn hsts_is_sent_only_with_https_public_url() {
    let app = spawn_app_with(|c| c.public_url = "https://synestia.local".into()).await;
    let response = app.client.get(&app.address).send().await.expect("GET /");
    assert_eq!(
        response.headers()["strict-transport-security"],
        "max-age=31536000"
    );
}
