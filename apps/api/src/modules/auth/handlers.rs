// Thin handlers: validate, call the repository, map results to HTTP.
// Sessions and cookies arrive in 5A-2. Login here only checks credentials.
use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::{password, repository, validation};

#[derive(Deserialize)]
pub struct RegisterBody {
    pub email: String,
    pub password: String,
    pub role: String,
    pub age_confirmed: bool,
    pub terms_accepted: bool,
}

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

// Never includes the password hash.
#[derive(Serialize)]
pub struct UserOut {
    pub id: Uuid,
    pub email: String,
    pub role: String,
}

// POST /api/v1/auth/register
pub async fn register(
    State(pool): State<PgPool>,
    Json(body): Json<RegisterBody>,
) -> Result<(StatusCode, Json<UserOut>), StatusCode> {
    let email = validation::normalize_email(&body.email);
    if !validation::valid_email(&email) || !validation::valid_password(&body.password) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    // 18+ and terms are mandatory (FR-AUTH-03).
    if !body.age_confirmed || !body.terms_accepted {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    // Only these two roles can self-register. Admins are created by a seed script.
    let role = match body.role.as_str() {
        "organizer" => "organizer",
        "sponsor" => "sponsor",
        _ => return Err(StatusCode::UNPROCESSABLE_ENTITY),
    };

    // Hashing is CPU heavy, so it runs off the async runtime.
    let plain = body.password;
    let hash = tokio::task::spawn_blocking(move || password::hash(&plain))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match repository::insert_user(&pool, &email, &hash, role).await {
        Ok(id) => Ok((
            StatusCode::CREATED,
            Json(UserOut { id, email, role: role.to_string() }),
        )),
        Err(e) if repository::is_duplicate(&e) => Err(StatusCode::CONFLICT),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// POST /api/v1/auth/login
// Every failure is the same 401, so the response never reveals whether an account exists.
pub async fn login(
    State(pool): State<PgPool>,
    Json(body): Json<LoginBody>,
) -> Result<Json<UserOut>, StatusCode> {
    if body.password.len() > 1024 {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let email = validation::normalize_email(&body.email);

    let user = repository::find_by_email(&pool, &email)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Verify against a dummy hash when the account is missing, so timing stays similar.
    let stored = match &user {
        Some(u) => u.password_hash.clone(),
        None => password::dummy_hash().to_string(),
    };
    let plain = body.password;
    let matches = tokio::task::spawn_blocking(move || password::verify(&plain, &stored))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match user {
        Some(u) if matches && u.status == "active" => Ok(Json(UserOut {
            id: u.id,
            email: u.email,
            role: u.role,
        })),
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}
