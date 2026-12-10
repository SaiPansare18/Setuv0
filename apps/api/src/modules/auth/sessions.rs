// All SQL for sessions. No business rules.
use sqlx::PgPool;
use uuid::Uuid;

use super::{extractor::AuthUser, session::SESSION_DAYS};

// Store a new session. Only the token hash is saved.
pub async fn create(pool: &PgPool, user_id: Uuid, token_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sessions (user_id, token_hash, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(SESSION_DAYS)
    .execute(pool)
    .await?;
    Ok(())
}

// The user for a live session: not revoked, not expired, and the account still active.
pub async fn find_active(pool: &PgPool, token_hash: &str) -> Result<Option<AuthUser>, sqlx::Error> {
    sqlx::query_as::<_, AuthUser>(
        "SELECT u.id, u.email, u.role::text AS role
         FROM sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = $1
           AND s.revoked_at IS NULL
           AND s.expires_at > now()
           AND u.status = 'active'",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
}

// Logout. The row stays for audit, but the session can no longer be used.
pub async fn revoke(pool: &PgPool, token_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sessions SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}
