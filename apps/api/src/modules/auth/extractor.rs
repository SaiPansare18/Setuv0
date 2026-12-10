// Gives handlers the real logged-in user. The role comes from the database, never from the client.
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts, StatusCode},
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{session, sessions};

#[derive(sqlx::FromRow, Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub role: String,
}

impl FromRequestParts<PgPool> for AuthUser {
    // No cookie, unknown token, expired or revoked session: all the same 401.
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, Self::Rejection> {
        let token_hash = {
            let header_value = parts
                .headers
                .get(header::COOKIE)
                .and_then(|v| v.to_str().ok())
                .ok_or(StatusCode::UNAUTHORIZED)?;
            let token = session::token_from_cookie_header(header_value).ok_or(StatusCode::UNAUTHORIZED)?;
            session::hash_token(token)
        };

        match sessions::find_active(pool, &token_hash).await {
            Ok(Some(user)) => Ok(user),
            Ok(None) => Err(StatusCode::UNAUTHORIZED),
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}
