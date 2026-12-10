// Integration tests: the real router and a real PostgreSQL database.
// #[sqlx::test] creates a fresh temporary database per test and applies every migration,
// so tests are isolated from each other and from your development data.
use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const ORIGIN: &str = "http://localhost:3000";
const PASSWORD: &str = "correct-horse-battery";
const EVENT: &str = "00000000-0000-0000-0000-000000000010";
const PACKAGE: &str = "00000000-0000-0000-0000-000000000020";
const MESSAGE: &str = "A message that is long enough to pass validation.";

struct Reply {
    status: StatusCode,
    // The "setuva_session=..." pair from a Set-Cookie header, ready to send back as a Cookie header.
    cookie: Option<String>,
    body: Value,
}

fn app(pool: PgPool) -> Router {
    crate::routes::router().with_state(pool)
}

// Sends one request through the router without opening a network port.
async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        builder = builder.header(header::COOKIE, c);
    }
    if let Some(o) = origin {
        builder = builder.header(header::ORIGIN, o);
    }
    let payload = match body {
        Some(v) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(payload).unwrap())
        .await
        .unwrap();

    let status = response.status();
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .map(|s| s.to_string());
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    Reply { status, cookie, body }
}

// Registers an account and signs it in. Returns (user id, session cookie).
async fn user(app: &Router, email: &str, role: &str) -> (String, String) {
    let reg = call(
        app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(ORIGIN),
        Some(json!({
            "email": email,
            "password": PASSWORD,
            "role": role,
            "age_confirmed": true,
            "terms_accepted": true
        })),
    )
    .await;
    assert_eq!(reg.status, StatusCode::CREATED);
    let id = reg.body["id"].as_str().unwrap().to_string();

    let login = call(
        app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some(ORIGIN),
        Some(json!({ "email": email, "password": PASSWORD })),
    )
    .await;
    assert_eq!(login.status, StatusCode::OK);
    (id, login.cookie.expect("login sets a cookie"))
}

async fn create_request(app: &Router, cookie: Option<&str>, origin: Option<&str>, sponsor_id: &str) -> Reply {
    call(
        app,
        Method::POST,
        "/api/v1/requests",
        cookie,
        origin,
        Some(json!({
            "event_id": EVENT,
            "package_id": PACKAGE,
            "sponsor_id": sponsor_id,
            "message": MESSAGE
        })),
    )
    .await
}

async fn act(app: &Router, cookie: &str, id: &str, action: &str, note: Option<&str>) -> Reply {
    let uri = format!("/api/v1/requests/{id}/{action}");
    let body = note.map(|n| json!({ "note": n }));
    call(app, Method::POST, &uri, Some(cookie), Some(ORIGIN), body).await
}

// ---- The organizer-initiated rule ----

#[sqlx::test]
async fn sponsor_cannot_create_request(pool: PgPool) {
    let app = app(pool);
    let (sponsor_id, cookie) = user(&app, "sponsor@example.com", "sponsor").await;

    let r = create_request(&app, Some(cookie.as_str()), Some(ORIGIN), &sponsor_id).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn logged_out_cannot_create_request(pool: PgPool) {
    let app = app(pool);
    let (sponsor_id, _) = user(&app, "sponsor@example.com", "sponsor").await;

    let r = create_request(&app, None, Some(ORIGIN), &sponsor_id).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn unknown_recipient_is_refused(pool: PgPool) {
    let app = app(pool);
    let (_, cookie) = user(&app, "organizer@example.com", "organizer").await;

    let nobody = "00000000-0000-0000-0000-0000000000ff";
    let r = create_request(&app, Some(cookie.as_str()), Some(ORIGIN), nobody).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn cannot_self_register_as_admin(pool: PgPool) {
    let app = app(pool);
    let r = call(
        &app,
        Method::POST,
        "/api/v1/auth/register",
        None,
        Some(ORIGIN),
        Some(json!({
            "email": "admin@example.com",
            "password": PASSWORD,
            "role": "admin",
            "age_confirmed": true,
            "terms_accepted": true
        })),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

// ---- CSRF origin check ----

#[sqlx::test]
async fn missing_origin_is_rejected(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, _) = user(&app, "sponsor@example.com", "sponsor").await;

    let r = create_request(&app, Some(org.as_str()), None, &sponsor_id).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn foreign_origin_is_rejected(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, _) = user(&app, "sponsor@example.com", "sponsor").await;

    let r = create_request(&app, Some(org.as_str()), Some("http://evil.example"), &sponsor_id).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
}

// ---- Roles and ownership ----

#[sqlx::test]
async fn organizer_cannot_read_inbox_or_act(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, _) = user(&app, "sponsor@example.com", "sponsor").await;

    let created = create_request(&app, Some(org.as_str()), Some(ORIGIN), &sponsor_id).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let id = created.body["id"].as_str().unwrap().to_string();

    let inbox = call(&app, Method::GET, "/api/v1/requests/received", Some(org.as_str()), None, None).await;
    assert_eq!(inbox.status, StatusCode::FORBIDDEN);

    let accept = act(&app, &org, &id, "accept", None).await;
    assert_eq!(accept.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn sponsor_cannot_act_on_another_sponsors_request(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_a, _) = user(&app, "a@example.com", "sponsor").await;
    let (_, cookie_b) = user(&app, "b@example.com", "sponsor").await;

    let created = create_request(&app, Some(org.as_str()), Some(ORIGIN), &sponsor_a).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let id = created.body["id"].as_str().unwrap().to_string();

    // Sponsor B sees nothing and cannot act: the request does not exist for them.
    let inbox = call(&app, Method::GET, "/api/v1/requests/received", Some(cookie_b.as_str()), None, None).await;
    assert_eq!(inbox.status, StatusCode::OK);
    assert_eq!(inbox.body.as_array().unwrap().len(), 0);

    let accept = act(&app, &cookie_b, &id, "accept", None).await;
    assert_eq!(accept.status, StatusCode::NOT_FOUND);
}

// ---- Sessions ----

#[sqlx::test]
async fn revoked_session_is_refused(pool: PgPool) {
    let app = app(pool);
    let (_, cookie) = user(&app, "organizer@example.com", "organizer").await;

    let before = call(&app, Method::GET, "/api/v1/auth/me", Some(cookie.as_str()), None, None).await;
    assert_eq!(before.status, StatusCode::OK);

    let out = call(&app, Method::POST, "/api/v1/auth/logout", Some(cookie.as_str()), Some(ORIGIN), None).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);

    // The old cookie must stop working even if someone kept a copy.
    let after = call(&app, Method::GET, "/api/v1/auth/me", Some(cookie.as_str()), None, None).await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn expired_session_is_refused(pool: PgPool) {
    let app = app(pool.clone());
    let (_, cookie) = user(&app, "organizer@example.com", "organizer").await;

    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 minute'")
        .execute(&pool)
        .await
        .unwrap();

    let r = call(&app, Method::GET, "/api/v1/auth/me", Some(cookie.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn suspended_account_is_refused(pool: PgPool) {
    let app = app(pool.clone());
    let (_, cookie) = user(&app, "organizer@example.com", "organizer").await;

    sqlx::query("UPDATE users SET status = 'suspended'::account_status WHERE email = $1")
        .bind("organizer@example.com")
        .execute(&pool)
        .await
        .unwrap();

    let r = call(&app, Method::GET, "/api/v1/auth/me", Some(cookie.as_str()), None, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

// ---- State machine over HTTP ----

#[sqlx::test]
async fn accepting_twice_is_a_conflict(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, spn) = user(&app, "sponsor@example.com", "sponsor").await;

    let created = create_request(&app, Some(org.as_str()), Some(ORIGIN), &sponsor_id).await;
    let id = created.body["id"].as_str().unwrap().to_string();

    assert_eq!(act(&app, &spn, &id, "accept", None).await.status, StatusCode::OK);
    assert_eq!(act(&app, &spn, &id, "accept", None).await.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn rejection_without_note_is_refused(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, spn) = user(&app, "sponsor@example.com", "sponsor").await;

    let created = create_request(&app, Some(org.as_str()), Some(ORIGIN), &sponsor_id).await;
    let id = created.body["id"].as_str().unwrap().to_string();

    let r = act(&app, &spn, &id, "reject", None).await;
    // No JSON body at all is refused by the extractor; an empty note is refused by the state machine.
    assert!(r.status.is_client_error());

    let r = act(&app, &spn, &id, "reject", Some("   ")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn conflicting_actions_cannot_both_succeed(pool: PgPool) {
    let app = app(pool);
    let (_, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, spn) = user(&app, "sponsor@example.com", "sponsor").await;

    let created = create_request(&app, Some(org.as_str()), Some(ORIGIN), &sponsor_id).await;
    let id = created.body["id"].as_str().unwrap().to_string();

    // Accept and reject at the same moment. The row lock makes the second one see the new status.
    let (a, b) = tokio::join!(
        act(&app, &spn, &id, "accept", None),
        act(&app, &spn, &id, "reject", Some("Not a fit this year."))
    );
    let mut codes = [a.status.as_u16(), b.status.as_u16()];
    codes.sort();
    assert_eq!(codes, [200, 409]);
}

// ---- The full flow ----

#[sqlx::test]
async fn organizer_to_sponsor_happy_path(pool: PgPool) {
    let app = app(pool);
    let (org_id, org) = user(&app, "organizer@example.com", "organizer").await;
    let (sponsor_id, spn) = user(&app, "sponsor@example.com", "sponsor").await;

    let created = create_request(&app, Some(org.as_str()), Some(ORIGIN), &sponsor_id).await;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.body["status"], "submitted");
    // The organizer is the logged-in user. The client cannot choose it.
    assert_eq!(created.body["organizer_id"], org_id.as_str());
    let id = created.body["id"].as_str().unwrap().to_string();

    let inbox = call(&app, Method::GET, "/api/v1/requests/received", Some(spn.as_str()), None, None).await;
    assert_eq!(inbox.status, StatusCode::OK);
    let list = inbox.body.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["history"][0]["event"], "submitted");
    assert_eq!(list[0]["history"][0]["actor"], "organizer");

    let accepted = act(&app, &spn, &id, "accept", None).await;
    assert_eq!(accepted.status, StatusCode::OK);
    assert_eq!(accepted.body["status"], "accepted");

    let inbox = call(&app, Method::GET, "/api/v1/requests/received", Some(spn.as_str()), None, None).await;
    assert_eq!(inbox.body[0]["history"].as_array().unwrap().len(), 2);
}
