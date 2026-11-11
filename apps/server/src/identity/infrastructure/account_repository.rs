//! Queries de `accounts` e `recovery_codes`.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use sqlx::PgPool;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

pub struct AccountRow {
    pub id: Uuid,
    pub name: String,
    pub email: Option<String>,
    pub password_hash: Option<String>,
    pub time_zone: String,
    pub session_idle_minutes: i16,
    pub target_exam_name: Option<String>,
    pub target_date: Option<Date>,
    pub totp_secret_enc: Option<Vec<u8>>,
    pub totp_pending_secret_enc: Option<Vec<u8>>,
    pub totp_confirmed_at: Option<OffsetDateTime>,
    pub totp_last_step: Option<i64>,
    pub created_at: OffsetDateTime,
}

pub struct NewAccount<'a> {
    pub id: Uuid,
    pub name: &'a str,
    pub email: &'a str,
    pub password_hash: &'a str,
    pub time_zone: &'a str,
    pub now: OffsetDateTime,
}

/// A conta ativa da instância, se existir.
pub async fn find_active(db: &PgPool) -> Result<Option<AccountRow>, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        "select id, name, email, password_hash, time_zone, session_idle_minutes,
                target_exam_name, target_date, totp_secret_enc, totp_pending_secret_enc,
                totp_confirmed_at, totp_last_step, created_at
         from accounts where deleted_at is null"
    )
    .fetch_optional(db)
    .await
}

pub async fn find_active_by_email(
    db: &PgPool,
    email: &str,
) -> Result<Option<AccountRow>, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        "select id, name, email, password_hash, time_zone, session_idle_minutes,
                target_exam_name, target_date, totp_secret_enc, totp_pending_secret_enc,
                totp_confirmed_at, totp_last_step, created_at
         from accounts where deleted_at is null and email = $1",
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn find_active_by_id(db: &PgPool, id: Uuid) -> Result<Option<AccountRow>, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        "select id, name, email, password_hash, time_zone, session_idle_minutes,
                target_exam_name, target_date, totp_secret_enc, totp_pending_secret_enc,
                totp_confirmed_at, totp_last_step, created_at
         from accounts where deleted_at is null and id = $1",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn insert(db: &PgPool, account: &NewAccount<'_>) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "insert into accounts (id, name, email, password_hash, time_zone, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $6)",
        account.id,
        account.name,
        account.email,
        account.password_hash,
        account.time_zone,
        account.now
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn set_pending_secret(db: &PgPool, id: Uuid, sealed: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update accounts set totp_pending_secret_enc = $2 where id = $1",
        id,
        sealed
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Promove o segredo pendente a definitivo e guarda o passo usado, contra reutilização.
pub async fn confirm_pending_secret(
    db: &PgPool,
    id: Uuid,
    step: i64,
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update accounts set totp_secret_enc = totp_pending_secret_enc,
                totp_pending_secret_enc = null, totp_confirmed_at = $3, totp_last_step = $2
         where id = $1",
        id,
        step,
        now
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn set_last_step(db: &PgPool, id: Uuid, step: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update accounts set totp_last_step = $2 where id = $1",
        id,
        step
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn set_target_date(
    db: &PgPool,
    id: Uuid,
    target: Option<(&str, Date)>,
) -> Result<(), sqlx::Error> {
    let (name, date) = target.map_or((None, None), |(n, d)| (Some(n), Some(d)));
    sqlx::query!(
        "update accounts set target_exam_name = $2, target_date = $3 where id = $1",
        id,
        name,
        date
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn set_session_idle_minutes(
    db: &PgPool,
    id: Uuid,
    minutes: i16,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update accounts set session_idle_minutes = $2 where id = $1",
        id,
        minutes
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Apaga os dados pessoais, as sessões e os códigos; a linha fica, anonimizada (RN-16).
pub async fn anonymize(db: &PgPool, id: Uuid, now: OffsetDateTime) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query!("delete from sessions where account_id = $1", id)
        .execute(&mut *tx)
        .await?;
    sqlx::query!("delete from recovery_codes where account_id = $1", id)
        .execute(&mut *tx)
        .await?;
    sqlx::query!(
        "update accounts set name = 'conta excluída', email = null, password_hash = null,
                totp_secret_enc = null, totp_pending_secret_enc = null, totp_confirmed_at = null,
                totp_last_step = null, target_exam_name = null, target_date = null,
                deleted_at = $2
         where id = $1",
        id,
        now
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}
