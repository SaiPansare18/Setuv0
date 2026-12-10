// Thin handlers: validate, call the repository, map results to HTTP.
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use super::{extractor::AuthUser, password, repository, session, sessions, validation};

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
// On success a new session is created and its token is sent only as an HttpOnly cookie.
pub async fn login(
    State(pool): State<PgPool>,
    Json(body): Json<LoginBody>,
) -> Result<([(header::HeaderName, String); 1], Json<UserOut>), StatusCode> {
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
        Some(u) if matches && u.status == "active" => {
            let token = session::new_token();
            sessions::create(&pool, u.id, &session::hash_token(&token))
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok((
                [(header::SET_COOKIE, session::set_cookie_value(&token))],
                Json(UserOut { id: u.id, email: u.email, role: u.role }),
            ))
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

// POST /api/v1/auth/logout
// Revokes the session if there is one, then clears the cookie. Always safe to call.
pub async fn logout(
    State(pool): State<PgPool>,
    headers: HeaderMap,
) -> Result<([(header::HeaderName, String); 1], StatusCode), StatusCode> {
    let token = headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(session::token_from_cookie_header);

    if let Some(token) = token {
        sessions::revoke(&pool, &session::hash_token(token))
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    Ok((
        [(header::SET_COOKIE, session::clear_cookie_value())],
        StatusCode::NO_CONTENT,
    ))
}

// GET /api/v1/auth/me
// The extractor already rejected anyone without a valid session.
pub async fn me(user: AuthUser) -> Json<UserOut> {
    Json(UserOut { id: user.id, email: user.email, role: user.role })
}
