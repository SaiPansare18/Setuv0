# Setuva Architecture

Version: 1.0 (Iteration 1C)
Status: Draft for founder and ChatGPT review

## 1. Shape

A modular monolith in one repository. Two apps and one database.

    Browser -> Next.js (apps/web) -> Axum API (apps/api) -> PostgreSQL
                  (HTTP + cookies)          (SQLx)

- apps/web: Next.js, TypeScript, Tailwind, shadcn/ui. 3D loads lazily on the client only.
- apps/api: Rust, Axum, Tokio, SQLx. Owns all business rules.
- No microservices, queues or Kubernetes in Version 1.

## 2. Repository

    setuva/
      apps/web
      apps/api/src/{config,database,middleware,modules/*}
      apps/api/migrations
      apps/api/tests
      docs/
      docker-compose.yml

Decision: no packages/ folder yet. Frontend types come from the API's OpenAPI file, so there is one source of truth.

## 3. Backend modules

auth, users (reference data), organizers, sponsors (includes discovery reads), events, packages, requests, negotiation, notifications, admin.

Each module has the same layers:
1. routes: parse and validate input, call a service, return JSON.
2. service: business rules, authorization, transactions, state transitions.
3. repository: SQLx queries only.
4. models: request and response types, separate from database rows.

Shared: config, app state, one error type, middleware (session, CSRF, rate limit, request ID).

## 4. Request lifecycle rules

- The state machine lives in one place: the requests service. See docs/DATABASE.md section 5.
- Every transition runs in one transaction: lock the row, check actor and current status, update, write a history row.
- Only organizers can create requests. This is checked in the service and backed by composite foreign keys.
- Expiry: a background Tokio task inside the API process runs every 5 minutes. It selects expired requests with FOR UPDATE SKIP LOCKED, moves them to expired and records a system event. Fine for one server. If we ever run several, SKIP LOCKED keeps it safe.

## 5. Authentication

- Server-side sessions. Random token in an httpOnly, Secure, SameSite=Lax cookie. Only the token hash is stored.
- Argon2id for passwords.
- CSRF: SameSite plus a token header on state-changing calls, and an Origin check.
- Sessions rotate on login and are revoked on logout, password change and suspension.
- The Next.js app is protected on the server (middleware plus server components checking /auth/me). Hiding links is never protection.

## 6. Frontend and API contract

- The Rust API generates openapi.json (utoipa).
- The web app generates a typed client from it. No hand-written API types.
- In development, Next.js proxies /api to the Rust server, so cookies stay same-origin.

## 7. Notifications and email

In-app notifications are rows in the notifications table. Email is sent from the API through a small Mailer trait, so the provider can change. Provider is chosen in Iteration 11. Until then, a console logger implements it.

## 8. Files

Event media goes to object storage behind a small Storage trait. Provider is chosen in Iteration 7. Files are private, with short-lived signed URLs. Names are server-generated.

## 9. Environments

Development, test, production. Each has its own database and secrets. Config comes from environment variables into one typed struct, and the app refuses to start if a required value is missing. .env.example holds placeholders only.

## 10. Observability

Structured logs with a request ID on every line. No passwords, tokens or personal data in logs. Health and ready endpoints.

## 11. Performance targets

API p95 under 300 ms for reads and 500 ms for writes. Mobile Lighthouse performance 85 or higher on public pages. 3D never blocks first paint.

## 12. Technical risks

| Risk | Plan |
|---|---|
| Rust is new to the founder | Plain, conventional code. Short comments on Rust concepts. Small batches |
| 3D too heavy on mobile | Budget, lazy load, static fallback chosen up front |
| State machine bugs | Single implementation, transition tests, concurrency tests |
| Sponsors given a way to start requests by accident | Negative tests are mandatory (see testing skill) |
| Marketplace cold start | Seed data for demos. Product problem, not technical |
| Legal: DPDP and retention | Legal review before launch |
| Email deliverability | Pick a proven provider, set up SPF and DKIM before launch |

## 13. Decisions log

| Decision | Choice |
|---|---|
| Sessions | httpOnly cookie sessions, not JWT |
| IDs | UUID |
| Money | Integer paise plus currency |
| Package manager | pnpm |
| Shared types | Generated from OpenAPI |
| Expiry job | In-process Tokio task, every 5 minutes |
| Email and file storage | Behind traits, provider chosen later |
