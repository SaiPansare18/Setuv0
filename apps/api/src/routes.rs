use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

use crate::middleware::cors;
use crate::modules::{auth, health, requests::handlers};

// All versioned API routes. Health sits at the root, outside /api/v1.
pub fn router() -> Router<PgPool> {
    let v1 = Router::new()
        .route("/auth/register", post(auth::handlers::register))
        .route("/auth/login", post(auth::handlers::login))
        .route("/requests", post(handlers::create))
        .route("/requests/received", get(handlers::received))
        .route("/requests/{id}/accept", post(handlers::accept))
        .route("/requests/{id}/reject", post(handlers::reject))
        .route("/requests/{id}/request-changes", post(handlers::request_changes));

    Router::new()
        .merge(health::routes())
        .nest("/api/v1", v1)
        .layer(cors())
}
