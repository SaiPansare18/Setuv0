// TEMPORARY: lists sponsor accounts until real sponsor profiles exist (step 6B).
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow, Serialize)]
pub struct SponsorRow {
    pub id: Uuid,
    pub email: String,
}

pub async fn list_active(pool: &PgPool) -> Result<Vec<SponsorRow>, sqlx::Error> {
    sqlx::query_as::<_, SponsorRow>(
        "SELECT id, email FROM users
         WHERE role = 'sponsor' AND status = 'active'
         ORDER BY created_at, id
         LIMIT 50",
    )
    .fetch_all(pool)
    .await
}
