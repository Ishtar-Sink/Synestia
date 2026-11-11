// cada binário de teste usa só parte do apoio
#![allow(dead_code)]

pub mod identity;

use std::net::SocketAddr;
use std::sync::Arc;

use reqwest::header::{HeaderMap, HeaderValue, ORIGIN};
use sqlx::PgPool;
use synestia_server::config::Config;
use synestia_server::http::router::build_router;
use synestia_server::http::state::{AppState, FixedClock, SequentialIds};
use tempfile::TempDir;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use testcontainers_modules::testcontainers::{ContainerAsync, ImageExt};
use time::macros::datetime;

pub struct TestApp {
    pub address: String,
    pub client: reqwest::Client,
    pub db: PgPool,
    pub database_url: String,
    pub clock: Arc<FixedClock>,
    pub ids: Arc<SequentialIds>,
    pub config: Arc<Config>,
    pub data_dir: TempDir,
    pub web_dir: TempDir,
    _container: ContainerAsync<Postgres>,
}

impl TestApp {
    pub fn clock_unix(&self) -> i64 {
        use synestia_server::http::state::Clock;
        self.clock.now().unix_timestamp()
    }
}

pub async fn spawn_app() -> TestApp {
    spawn_app_with(|_| {}).await
}

pub async fn spawn_app_with(customize: impl FnOnce(&mut Config)) -> TestApp {
    let container = Postgres::default()
        .with_tag("17-alpine")
        .start()
        .await
        .expect("PostgreSQL de teste sobe");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("porta do PostgreSQL");
    let database_url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");

    let data_dir = tempfile::tempdir().expect("pasta de dados");
    let web_dir = tempfile::tempdir().expect("pasta do frontend");
    std::fs::write(
        web_dir.path().join("index.html"),
        "<!doctype html><title>synestia-test</title>",
    )
    .expect("index.html");
    std::fs::create_dir_all(web_dir.path().join("assets")).expect("pasta assets");
    std::fs::write(web_dir.path().join("assets/app.js"), "console.log(1)").expect("app.js");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("porta livre");
    let address = format!("http://{}", listener.local_addr().expect("endereço local"));

    let mut config = Config::from_lookup(|name| match name {
        "SYNESTIA_DATABASE_URL" => Some(database_url.clone()),
        _ => None,
    })
    .expect("config de teste");
    config.public_url.clone_from(&address);
    config.data_dir = data_dir.path().to_path_buf();
    config.web_dir = web_dir.path().to_path_buf();
    let key_file = data_dir.path().join("test-encryption.key");
    std::fs::write(
        &key_file,
        "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff",
    )
    .expect("chave de teste");
    config.encryption_key_file = key_file;
    customize(&mut config);
    let config = Arc::new(config);

    let db = synestia_server::connect(&config)
        .await
        .expect("conexão com o banco de teste");
    synestia_server::MIGRATOR
        .run(&db)
        .await
        .expect("migrações aplicadas");

    let clock = Arc::new(FixedClock::new(datetime!(2026-11-10 12:00 UTC)));
    let ids = Arc::new(SequentialIds::new(1_762_776_000_000));
    let state = AppState {
        db: db.clone(),
        clock: clock.clone(),
        ids: ids.clone(),
        config: config.clone(),
    };
    let router = build_router(state);
    tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .expect("servidor de teste");
    });

    let mut headers = HeaderMap::new();
    headers.insert(ORIGIN, HeaderValue::from_str(&address).expect("origem"));
    let client = reqwest::Client::builder()
        .cookie_store(true)
        .default_headers(headers)
        .build()
        .expect("cliente HTTP");

    TestApp {
        address,
        client,
        db,
        database_url,
        clock,
        ids,
        config,
        data_dir,
        web_dir,
        _container: container,
    }
}
