//! Queries de `auth_throttles`: o contador de falhas e o bloqueio por escopo e chave.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub enum ThrottleScope {
    Setup,
    Login,
    Totp,
}

impl ThrottleScope {
    fn as_str(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Login => "login",
            Self::Totp => "totp",
        }
    }
}

pub async fn locked_until(
    db: &PgPool,
    scope: ThrottleScope,
    key_hash: &[u8],
) -> Result<Option<OffsetDateTime>, sqlx::Error> {
    let row = sqlx::query!(
        "select locked_until from auth_throttles where scope = $1 and key_hash = $2",
        scope.as_str(),
        key_hash
    )
    .fetch_optional(db)
    .await?;
    Ok(row.and_then(|r| r.locked_until))
}

/// Soma uma falha e devolve o total acumulado.
pub async fn register_failure(
    db: &PgPool,
    id: Uuid,
    scope: ThrottleScope,
    key_hash: &[u8],
    now: OffsetDateTime,
) -> Result<u32, sqlx::Error> {
    let row = sqlx::query!(
        "insert into auth_throttles (id, scope, key_hash, failures, created_at, updated_at)
         values ($1, $2, $3, 1, $4, $4)
         on conflict (scope, key_hash)
         do update set failures = auth_throttles.failures + 1
         returning failures",
        id,
        scope.as_str(),
        key_hash,
        now
    )
    .fetch_one(db)
    .await?;
    Ok(u32::try_from(row.failures).unwrap_or(u32::MAX))
}

pub async fn set_locked_until(
    db: &PgPool,
    scope: ThrottleScope,
    key_hash: &[u8],
    until: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update auth_throttles set locked_until = $3 where scope = $1 and key_hash = $2",
        scope.as_str(),
        key_hash,
        until
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn reset(db: &PgPool, scope: ThrottleScope, key_hash: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "delete from auth_throttles where scope = $1 and key_hash = $2",
        scope.as_str(),
        key_hash
    )
    .execute(db)
    .await?;
    Ok(())
}
