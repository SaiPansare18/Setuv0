use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::{repository, state};
use crate::modules::auth::{extractor::AuthUser, repository as auth_repository};

// The role comes from the session in the database. Anyone else is rejected with 403.
fn require_role(user: &AuthUser, role: &str) -> Result<(), StatusCode> {
    if user.role == role {
        Ok(())
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

#[derive(Deserialize)]
pub struct CreateRequest {
    pub event_id: Uuid,
    pub package_id: Uuid,
    pub sponsor_id: Uuid,
    pub message: String,
}

#[derive(Deserialize)]
pub struct ActionBody {
    pub note: Option<String>,
}

#[derive(Serialize)]
pub struct RequestOut {
    pub id: Uuid,
    pub event_id: Uuid,
    pub package_id: Uuid,
    pub sponsor_id: Uuid,
    pub organizer_id: Uuid,
    pub message: String,
    pub status: String,
    pub history: Vec<repository::HistoryRow>,
}

impl RequestOut {
    fn plain(r: repository::RequestRow) -> Self {
        Self {
            id: r.id,
            event_id: r.event_id,
            package_id: r.package_id,
            sponsor_id: r.sponsor_id,
            organizer_id: r.organizer_id,
            message: r.message,
            status: r.status,
            history: Vec::new(),
        }
    }
}

// POST /api/v1/requests (organizers only). This is the organizer-initiated rule, enforced on the server.
pub async fn create(
    State(pool): State<PgPool>,
    user: AuthUser,
    Json(body): Json<CreateRequest>,
) -> Result<(StatusCode, Json<RequestOut>), StatusCode> {
    require_role(&user, "organizer")?;

    let len = body.message.trim().chars().count();
    if !(20..=4000).contains(&len) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    // The recipient must be a real, active sponsor account.
    let sponsor_ok = auth_repository::is_active_sponsor(&pool, body.sponsor_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if !sponsor_ok {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    // The organizer is always the logged-in user. The client cannot choose it.
    let row = repository::insert(
        &pool,
        body.event_id,
        body.package_id,
        body.sponsor_id,
        user.id,
        body.message.trim(),
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut tx = pool.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    repository::append_history(&mut tx, row.id, "organizer", "submitted", None)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tx.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(RequestOut::plain(row))))
}

// GET /api/v1/requests/received (sponsors only). Each request includes its history.
pub async fn received(
    State(pool): State<PgPool>,
    user: AuthUser,
) -> Result<Json<Vec<RequestOut>>, StatusCode> {
    require_role(&user, "sponsor")?;

    let rows = repository::list_for_sponsor(&pool, user.id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let history = repository::history_for(&pool, &ids)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let out = rows
        .into_iter()
        .map(|r| {
            let events: Vec<repository::HistoryRow> = history
                .iter()
                .filter(|(rid, _)| *rid == r.id)
                .map(|(_, h)| repository::HistoryRow {
                    at: h.at,
                    actor: h.actor.clone(),
                    event: h.event.clone(),
                    note: h.note.clone(),
                })
                .collect();
            let mut o = RequestOut::plain(r);
            o.history = events;
            o
        })
        .collect();

    Ok(Json(out))
}

// Shared path for accept, reject and request-changes. Locks the row, checks the rule, writes history.
async fn sponsor_action(
    pool: &PgPool,
    user: &AuthUser,
    id: Uuid,
    to: state::Status,
    event: &str,
    note: Option<String>,
) -> Result<Json<RequestOut>, StatusCode> {
    require_role(user, "sponsor")?;

    let mut tx = pool.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let row = repository::lock_for_update(&mut tx, id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // A sponsor may only act on requests addressed to them. Otherwise it does not exist for them.
    if row.sponsor_id != user.id {
        return Err(StatusCode::NOT_FOUND);
    }

    let from = match row.status.as_str() {
        "submitted" => state::Status::Submitted,
        "changes_requested" => state::Status::ChangesRequested,
        "revised" => state::Status::Revised,
        "accepted" => state::Status::Accepted,
        "rejected" => state::Status::Rejected,
        "confirmed" => state::Status::Confirmed,
        _ => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    state::check_transition(from, to, state::Actor::Sponsor, note.as_deref()).map_err(|e| match e {
        state::TransitionError::Illegal => StatusCode::CONFLICT,
        state::TransitionError::WrongActor => StatusCode::FORBIDDEN,
        state::TransitionError::NoteRequired => StatusCode::UNPROCESSABLE_ENTITY,
    })?;

    let new_status = match to {
        state::Status::Accepted => "accepted",
        state::Status::Rejected => "rejected",
        state::Status::ChangesRequested => "changes_requested",
        _ => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    repository::set_status(&mut tx, id, new_status)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    repository::append_history(&mut tx, id, "sponsor", event, note.as_deref())
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    tx.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut updated = row;
    updated.status = new_status.to_string();
    Ok(Json(RequestOut::plain(updated)))
}

// POST /api/v1/requests/{id}/accept
pub async fn accept(
    State(pool): State<PgPool>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<RequestOut>, StatusCode> {
    sponsor_action(&pool, &user, id, state::Status::Accepted, "accepted", None).await
}

// POST /api/v1/requests/{id}/reject
pub async fn reject(
    State(pool): State<PgPool>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<ActionBody>,
) -> Result<Json<RequestOut>, StatusCode> {
    sponsor_action(&pool, &user, id, state::Status::Rejected, "rejected", body.note).await
}

// POST /api/v1/requests/{id}/request-changes
pub async fn request_changes(
    State(pool): State<PgPool>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<ActionBody>,
) -> Result<Json<RequestOut>, StatusCode> {
    sponsor_action(&pool, &user, id, state::Status::ChangesRequested, "changes_requested", body.note).await
}
