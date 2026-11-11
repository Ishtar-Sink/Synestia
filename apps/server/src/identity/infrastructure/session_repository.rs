//! Queries de `sessions`.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use sqlx::PgPool;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

pub struct NewSession<'a> {
    pub id: Uuid,
    pub account_id: Uuid,
    pub token_hash: &'a [u8],
    pub user_agent: Option<&'a str>,
    pub totp_verified: bool,
    pub now: OffsetDateTime,
}

/// Sessão aberta com o que o extrator de conta precisa da dona dela.
pub struct ActiveSession {
    pub id: Uuid,
    pub account_id: Uuid,
    pub totp_verified: bool,
    pub last_seen_at: OffsetDateTime,
    pub session_idle_minutes: i16,
    pub time_zone: String,
    pub target_date: Option<Date>,
}

pub struct SessionSummary {
    pub id: Uuid,
    pub user_agent: Option<String>,
    pub created_at: OffsetDateTime,
    pub last_seen_at: OffsetDateTime,
    pub session_idle_minutes: i16,
}

pub async fn insert(db: &PgPool, session: &NewSession<'_>) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "insert into sessions (id, account_id, token_hash, user_agent, totp_verified,
                               last_seen_at, created_at, updated_at)
         values ($1, $2, $3, $4, $5, $6, $6, $6)",
        session.id,
        session.account_id,
        session.token_hash,
        session.user_agent,
        session.totp_verified,
        session.now
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_active_by_token_hash(
    db: &PgPool,
    token_hash: &[u8],
) -> Result<Option<ActiveSession>, sqlx::Error> {
    sqlx::query_as!(
        ActiveSession,
        "select s.id, s.account_id, s.totp_verified, s.last_seen_at,
                a.session_idle_minutes, a.time_zone, a.target_date
         from sessions s join accounts a on a.id = s.account_id
         where s.token_hash = $1 and s.revoked_at is null and a.deleted_at is null",
        token_hash
    )
    .fetch_optional(db)
    .await
}

pub async fn touch(db: &PgPool, id: Uuid, now: OffsetDateTime) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update sessions set last_seen_at = $2 where id = $1",
        id,
        now
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn mark_totp_verified(db: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("update sessions set totp_verified = true where id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn revoke(db: &PgPool, id: Uuid, now: OffsetDateTime) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update sessions set revoked_at = $2 where id = $1 and revoked_at is null",
        id,
        now
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Revoga só se a sessão é da conta; `false` quando não existe ou é de outra.
pub async fn revoke_of_account(
    db: &PgPool,
    id: Uuid,
    account_id: Uuid,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "update sessions set revoked_at = $3
         where id = $1 and account_id = $2 and revoked_at is null",
        id,
        account_id,
        now
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn list_open(db: &PgPool, account_id: Uuid) -> Result<Vec<SessionSummary>, sqlx::Error> {
    sqlx::query_as!(
        SessionSummary,
        "select s.id, s.user_agent, s.created_at, s.last_seen_at, a.session_idle_minutes
         from sessions s join accounts a on a.id = s.account_id
         where s.account_id = $1 and s.revoked_at is null
         order by s.created_at desc, s.id desc",
        account_id
    )
    .fetch_all(db)
    .await
}
