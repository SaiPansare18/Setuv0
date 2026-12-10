use axum::{
    extract::Request,
    http::{header, HeaderValue, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tower_http::cors::CorsLayer;

// The only web origin allowed to call this API. Move to configuration before deployment.
pub const WEB_ORIGIN: &str = "http://localhost:3000";

// CORS: one exact origin, credentials allowed so the session cookie is sent. No wildcard.
pub fn cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(HeaderValue::from_static(WEB_ORIGIN))
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE])
}

pub fn origin_allowed(origin: Option<&str>) -> bool {
    origin == Some(WEB_ORIGIN)
}

// CSRF defence for cookie sessions: every state-changing request must come from our web origin.
// Browsers always send Origin on cross-site POSTs, and a page on another site cannot forge it.
pub async fn require_origin(req: Request, next: Next) -> Response {
    let safe = matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if !safe {
        let origin = req.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok());
        if !origin_allowed(origin) {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_origin_is_allowed() {
        assert!(origin_allowed(Some("http://localhost:3000")));
    }

    #[test]
    fn other_or_missing_origin_is_rejected() {
        assert!(!origin_allowed(Some("http://evil.example")));
        assert!(!origin_allowed(None));
    }
}
