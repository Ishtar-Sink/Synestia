mod support;

use std::path::Path;
use std::process::{Command, Output};

use support::{TestApp, spawn_app};
use synestia_server::administration::infrastructure::instance_lock;
use uuid::Uuid;

fn key_file(app: &TestApp) -> std::path::PathBuf {
    app.data_dir.path().join("test-encryption.key")
}

/// Roda o binário com o banco, a pasta de dados e a chave do app de teste.
fn run(app: &TestApp, key: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_synestia-server"))
        .args(args)
        .env("SYNESTIA_DATABASE_URL", &app.database_url)
        .env("SYNESTIA_DATA_DIR", app.data_dir.path())
        .env("SYNESTIA_ENCRYPTION_KEY_FILE", key)
        .output()
        .expect("binário")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

async fn insert_rows(app: &TestApp) {
    for (n, name) in ["a.synbak", "b.synbak", "c.synbak"].iter().enumerate() {
        sqlx::query(
            "insert into administration_backups (id, file_name, size_bytes, finished_at)
             values ($1, $2, $3, now())",
        )
        .bind(Uuid::now_v7())
        .bind(name)
        .bind(i64::try_from(n).expect("índice") + 1)
        .execute(&app.db)
        .await
        .expect("linha");
    }
}

async fn rows(app: &TestApp) -> Vec<(Uuid, String, i64)> {
    sqlx::query_as("select id, file_name, size_bytes from administration_backups order by id")
        .fetch_all(&app.db)
        .await
        .expect("linhas")
}

#[tokio::test]
async fn backup_and_restore_bring_back_rows_and_files() {
    let app = spawn_app().await;
    insert_rows(&app).await;
    let media = app.data_dir.path().join("media");
    std::fs::create_dir_all(media.join("sub")).expect("pastas");
    std::fs::write(media.join("a.webp"), b"imagem").expect("a.webp");
    std::fs::write(media.join("sub/b.txt"), b"texto").expect("b.txt");
    let before = rows(&app).await;
    let out = tempfile::tempdir().expect("pasta do backup");
    let file = out.path().join("s.synbak");
    let file = file.to_str().expect("caminho");

    let backup = run(&app, &key_file(&app), &["backup", "--out", file]);
    assert!(backup.status.success(), "{}", stderr(&backup));
    sqlx::query("delete from administration_backups")
        .execute(&app.db)
        .await
        .expect("apaga");
    std::fs::remove_dir_all(&media).expect("apaga a mídia");
    let restore = run(&app, &key_file(&app), &["restore", "--from", file]);

    assert!(restore.status.success(), "{}", stderr(&restore));
    assert_eq!(rows(&app).await, before);
    assert_eq!(
        std::fs::read(media.join("a.webp")).expect("a.webp"),
        b"imagem"
    );
    assert_eq!(
        std::fs::read(media.join("sub/b.txt")).expect("b.txt"),
        b"texto"
    );
}

#[tokio::test]
async fn backup_reads_the_identity_key_file() {
    let app = spawn_app().await;
    let out = tempfile::tempdir().expect("pasta");
    let file = out.path().join("s.synbak");

    let backup = run(
        &app,
        &key_file(&app),
        &["backup", "--out", file.to_str().expect("caminho")],
    );

    assert_eq!(backup.status.code(), Some(0), "{}", stderr(&backup));
    assert!(
        std::fs::read(&file)
            .expect("arquivo")
            .starts_with(b"SYNBAK01")
    );
}

#[tokio::test]
async fn backup_command_records_last_backup() {
    let app = spawn_app().await;
    let out = tempfile::tempdir().expect("pasta");
    let file = out.path().join("s.synbak");

    let backup = run(
        &app,
        &key_file(&app),
        &["backup", "--out", file.to_str().expect("caminho")],
    );

    assert!(backup.status.success(), "{}", stderr(&backup));
    let names: Vec<String> = rows(&app).await.into_iter().map(|r| r.1).collect();
    assert_eq!(names, vec!["s.synbak".to_owned()]);
}

#[tokio::test]
async fn restore_refuses_while_instance_is_running() {
    let app = spawn_app().await;
    let out = tempfile::tempdir().expect("pasta");
    let file = out.path().join("s.synbak");
    let file = file.to_str().expect("caminho");
    assert!(
        run(&app, &key_file(&app), &["backup", "--out", file])
            .status
            .success()
    );
    let _running = instance_lock::acquire(&app.db).await.expect("trava");

    let restore = run(&app, &key_file(&app), &["restore", "--from", file]);

    assert_eq!(restore.status.code(), Some(1));
    assert!(
        stderr(&restore).contains("em execução"),
        "{}",
        stderr(&restore)
    );
}

#[tokio::test]
async fn restore_refuses_wrong_key_without_touching_database() {
    let app = spawn_app().await;
    insert_rows(&app).await;
    let out = tempfile::tempdir().expect("pasta");
    let file = out.path().join("s.synbak");
    let file = file.to_str().expect("caminho");
    assert!(
        run(&app, &key_file(&app), &["backup", "--out", file])
            .status
            .success()
    );
    let before = rows(&app).await;
    let other_key = out.path().join("outra.key");
    std::fs::write(&other_key, "ff".repeat(32)).expect("outra chave");

    let restore = run(&app, &other_key, &["restore", "--from", file]);

    assert_eq!(restore.status.code(), Some(1));
    assert!(
        stderr(&restore).contains("chave errada"),
        "{}",
        stderr(&restore)
    );
    assert_eq!(rows(&app).await, before);
}
