// GET /api/v1/sponsors (organizers only). Temporary, replaced by discovery in step 9.
use axum::{extract::State, http::StatusCode, Json};
use sqlx::PgPool;

use super::repository::{self, SponsorRow};
use crate::modules::auth::extractor::AuthUser;

pub async fn list(
    State(pool): State<PgPool>,
    user: AuthUser,
) -> Result<Json<Vec<SponsorRow>>, StatusCode> {
    // Only organizers choose sponsors. Everyone else is refused.
    if user.role != "organizer" {
        return Err(StatusCode::FORBIDDEN);
    }
    let rows = repository::list_active(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(rows))
}
