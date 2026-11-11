mod support;

use support::spawn_app;

#[tokio::test]
async fn existing_asset_is_served() {
    let app = spawn_app().await;
    let body = app
        .client
        .get(format!("{}/assets/app.js", app.address))
        .send()
        .await
        .expect("GET")
        .text()
        .await
        .expect("texto");
    assert_eq!(body, "console.log(1)");
}

#[tokio::test]
async fn spa_route_falls_back_to_index() {
    let app = spawn_app().await;
    let response = app
        .client
        .get(format!("{}/hoje", app.address))
        .send()
        .await
        .expect("GET");
    assert_eq!(response.status(), 200);
    assert!(
        response
            .text()
            .await
            .expect("texto")
            .contains("synestia-test")
    );
}

#[tokio::test]
async fn api_route_never_falls_back_to_index() {
    let app = spawn_app().await;
    let body = app
        .client
        .get(format!("{}/api/v1/nada", app.address))
        .send()
        .await
        .expect("GET")
        .text()
        .await
        .expect("texto");
    assert!(!body.contains("synestia-test"));
}
