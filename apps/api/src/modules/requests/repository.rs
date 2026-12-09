use sqlx::PgPool;
use uuid::Uuid;

// One row of the requests table, as stored. Never returned to clients directly.
#[derive(sqlx::FromRow, Debug)]
pub struct RequestRow {
    pub id: Uuid,
    pub event_id: Uuid,
    pub package_id: Uuid,
    pub sponsor_id: Uuid,
    pub organizer_id: Uuid,
    pub message: String,
    pub status: String,
}

// One history row, as returned to clients.
#[derive(sqlx::FromRow, Debug, serde::Serialize)]
pub struct HistoryRow {
    pub at: chrono::DateTime<chrono::Utc>,
    pub actor: String,
    pub event: String,
    pub note: Option<String>,
}

// Insert a new request in the submitted state.
pub async fn insert(
    pool: &PgPool,
    event_id: Uuid,
    package_id: Uuid,
    sponsor_id: Uuid,
    organizer_id: Uuid,
    message: &str,
) -> Result<RequestRow, sqlx::Error> {
    sqlx::query_as::<_, RequestRow>(
        "INSERT INTO sponsorship_requests
            (event_id, package_id, sponsor_id, organizer_id, message, expires_at)
         VALUES ($1, $2, $3, $4, $5, now() + interval '14 days')
         RETURNING id, event_id, package_id, sponsor_id, organizer_id, message, status::text AS status",
    )
    .bind(event_id)
    .bind(package_id)
    .bind(sponsor_id)
    .bind(organizer_id)
    .bind(message)
    .fetch_one(pool)
    .await
}

// Requests addressed to one sponsor, newest first.
pub async fn list_for_sponsor(pool: &PgPool, sponsor_id: Uuid) -> Result<Vec<RequestRow>, sqlx::Error> {
    sqlx::query_as::<_, RequestRow>(
        "SELECT id, event_id, package_id, sponsor_id, organizer_id, message, status::text AS status
         FROM sponsorship_requests
         WHERE sponsor_id = $1
         ORDER BY created_at DESC, id
         LIMIT 50",
    )
    .bind(sponsor_id)
    .fetch_all(pool)
    .await
}

// History for a set of requests, oldest first. One query for the whole list avoids N+1.
pub async fn history_for(pool: &PgPool, request_ids: &[Uuid]) -> Result<Vec<(Uuid, HistoryRow)>, sqlx::Error> {
    #[derive(sqlx::FromRow)]
    struct Joined {
        request_id: Uuid,
        at: chrono::DateTime<chrono::Utc>,
        actor: String,
        event: String,
        note: Option<String>,
    }
    let rows = sqlx::query_as::<_, Joined>(
        "SELECT request_id, created_at AS at, actor, event, note
         FROM request_history
         WHERE request_id = ANY($1)
         ORDER BY created_at, id",
    )
    .bind(request_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|j| (j.request_id, HistoryRow { at: j.at, actor: j.actor, event: j.event, note: j.note }))
        .collect())
}

// Lock the row for the duration of a transaction, so two actions cannot both succeed.
pub async fn lock_for_update(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
) -> Result<Option<RequestRow>, sqlx::Error> {
    sqlx::query_as::<_, RequestRow>(
        "SELECT id, event_id, package_id, sponsor_id, organizer_id, message, status::text AS status
         FROM sponsorship_requests
         WHERE id = $1
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await
}

// Set a new status. The enum cast keeps the database as the final gatekeeper.
pub async fn set_status(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sponsorship_requests SET status = $2::request_status, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(status)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

// Append one history row. Rows are never updated or deleted.
pub async fn append_history(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    request_id: Uuid,
    actor: &str,
    event: &str,
    note: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO request_history (request_id, actor, event, note) VALUES ($1, $2, $3, $4)")
        .bind(request_id)
        .bind(actor)
        .bind(event)
        .bind(note)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
