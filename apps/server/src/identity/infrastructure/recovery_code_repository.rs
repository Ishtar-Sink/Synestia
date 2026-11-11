//! Queries de `recovery_codes`: os códigos de uso único do 2FA, guardados só como hash.

#![allow(clippy::missing_errors_doc, reason = "todas devolvem o erro do sqlx")]

use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

/// Troca os códigos de recuperação da conta pelos novos, numa transação.
pub async fn replace(
    db: &PgPool,
    account_id: Uuid,
    codes: &[(Uuid, Vec<u8>)],
    now: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query!(
        "delete from recovery_codes where account_id = $1",
        account_id
    )
    .execute(&mut *tx)
    .await?;
    for (id, hash) in codes {
        sqlx::query!(
            "insert into recovery_codes (id, account_id, code_hash, created_at, updated_at)
             values ($1, $2, $3, $4, $4)",
            id,
            account_id,
            hash,
            now
        )
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

/// Consome um código de recuperação não usado; `true` quando ele valia.
pub async fn use_code(
    db: &PgPool,
    account_id: Uuid,
    hash: &[u8],
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "update recovery_codes set used_at = $3
         where account_id = $1 and code_hash = $2 and used_at is null",
        account_id,
        hash,
        now
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}
