use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::{repository, state};

// DEMO ONLY. The acting role comes from the x-demo-actor header until auth (step 5A) exists.
fn demo_actor(headers: &HeaderMap) -> Option<state::Actor> {
    match headers.get("x-demo-actor")?.to_str().ok()? {
        "organizer" => Some(state::Actor::Organizer),
        "sponsor" => Some(state::Actor::Sponsor),
        _ => None,
    }
}

fn demo_id(headers: &HeaderMap, name: &str) -> Option<Uuid> {
    headers.get(name)?.to_str().ok()?.parse().ok()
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

// POST /api/v1/requests (organizer only)
pub async fn create(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Json(body): Json<CreateRequest>,
) -> Result<(StatusCode, Json<RequestOut>), StatusCode> {
    match demo_actor(&headers) {
        Some(state::Actor::Organizer) => {}
        Some(_) => return Err(StatusCode::FORBIDDEN),
        None => return Err(StatusCode::UNAUTHORIZED),
    }
    let organizer_id = demo_id(&headers, "x-demo-organizer-id").ok_or(StatusCode::UNAUTHORIZED)?;

    let len = body.message.trim().chars().count();
    if !(20..=4000).contains(&len) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }

    let row = repository::insert(
        &pool,
        body.event_id,
        body.package_id,
        body.sponsor_id,
        organizer_id,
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

// GET /api/v1/requests/received (sponsor only). Each request includes its history.
pub async fn received(
    State(pool): State<PgPool>,
    headers: HeaderMap,
) -> Result<Json<Vec<RequestOut>>, StatusCode> {
    match demo_actor(&headers) {
        Some(state::Actor::Sponsor) => {}
        Some(_) => return Err(StatusCode::FORBIDDEN),
        None => return Err(StatusCode::UNAUTHORIZED),
    }
    let sponsor_id = demo_id(&headers, "x-demo-sponsor-id").ok_or(StatusCode::UNAUTHORIZED)?;

    let rows = repository::list_for_sponsor(&pool, sponsor_id)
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

async fn sponsor_action(
    pool: &PgPool,
    headers: &HeaderMap,
    id: Uuid,
    to: state::Status,
    event: &str,
    note: Option<String>,
) -> Result<Json<RequestOut>, StatusCode> {
    match demo_actor(headers) {
        Some(state::Actor::Sponsor) => {}
        Some(_) => return Err(StatusCode::FORBIDDEN),
        None => return Err(StatusCode::UNAUTHORIZED),
    }
    let sponsor_id = demo_id(headers, "x-demo-sponsor-id").ok_or(StatusCode::UNAUTHORIZED)?;

    let mut tx = pool.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let row = repository::lock_for_update(&mut tx, id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if row.sponsor_id != sponsor_id {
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
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<RequestOut>, StatusCode> {
    sponsor_action(&pool, &headers, id, state::Status::Accepted, "accepted", None).await
}

// POST /api/v1/requests/{id}/reject
pub async fn reject(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<ActionBody>,
) -> Result<Json<RequestOut>, StatusCode> {
    sponsor_action(&pool, &headers, id, state::Status::Rejected, "rejected", body.note).await
}

// POST /api/v1/requests/{id}/request-changes
pub async fn request_changes(
    State(pool): State<PgPool>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<ActionBody>,
) -> Result<Json<RequestOut>, StatusCode> {
    sponsor_action(&pool, &headers, id, state::Status::ChangesRequested, "changes_requested", body.note).await
}
