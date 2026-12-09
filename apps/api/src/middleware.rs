use axum::http::{HeaderValue, Method, header};
use tower_http::cors::CorsLayer;

// Allowlist of origins. Only the local web app is allowed in development.
pub fn cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().expect("valid origin"))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([
            header::CONTENT_TYPE,
            header::HeaderName::from_static("x-demo-actor"),
            header::HeaderName::from_static("x-demo-organizer-id"),
            header::HeaderName::from_static("x-demo-sponsor-id"),
        ])
}
