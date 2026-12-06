---
name: rust-backend
description: Rust backend engineering for Setuva using Axum, Tokio and SQLx with an OpenAPI contract. Use when creating or changing API endpoints, handlers, services, repositories, middleware, error handling, configuration, logging, OpenAPI documentation, or enforcing the organizer-initiated sponsorship request lifecycle on the server. Pair with database-engineering for schema and security for auth.
---

# Rust Backend

The owner of API structure and business-rule enforcement. Schema and migrations belong to `database-engineering`; authentication, authorization policy and hardening belong to `security`; test requirements belong to `testing-qa`.

The user is new to Rust. Keep code simple and conventional. Prefer clarity over cleverness. Add short comments explaining non-obvious Rust concepts (ownership, `Result`, async) where they first appear.

## Architecture

Modular monolith with feature modules (auth, users, organizers, sponsors, events, packages, requests, negotiation, notifications, admin; discovery lives inside sponsors and events). Each module follows the same layers:

- **Routes/handlers**: parse and validate input, call a service, map the result to an HTTP response. No business logic and no SQL.
- **Services**: business rules, authorization checks, transactions, state transitions.
- **Repositories**: SQLx queries only. No business rules.
- **Models**: separate request/response DTOs from database row types. Never return raw database rows or internal fields (password hashes, internal IDs, tokens) from the API.

Shared infrastructure (config, app state, error type, middleware, telemetry) lives in a common module. Application state is built once at startup and shared via Axum state.

## Dependencies

Use well-established crates only: axum, tokio, tower and tower-http, sqlx, serde, thiserror, tracing and tracing-subscriber, utoipa for OpenAPI, validator or equivalent, argon2 (see `security`). Check maintenance status before adding anything else. No exotic macros, generic-heavy abstractions or clever trait hierarchies.

## API design

- REST, JSON, versioned under a common prefix (for example `/api/v1`).
- Resource-oriented URLs, correct HTTP methods and status codes (201 create, 204 empty success, 400/422 validation, 401, 403, 404, 409 conflict).
- Pagination, filtering and sorting on every list endpoint, with enforced maximum page size.
- Consistent error body: stable machine-readable code, human message, optional field errors, and a request identifier. Never leak internals, SQL errors or stack traces.
- **OpenAPI is the contract.** Annotate every endpoint and schema, and keep the generated spec current. The frontend client is generated from it. A change to behaviour without a spec update is incomplete.

## Errors

- One application error enum that implements Axum's response conversion and maps to the consistent error body.
- Use `Result` everywhere; propagate with `?`. No `unwrap` or `expect` in request paths. No panics for expected failures.
- Log the detailed internal cause; return a safe message to the client.

## Validation

Validate all input on the server: types, length limits, formats, enums, ranges, ownership and existence of referenced records. Reject unknown or oversized payloads. Normalize input (trim, case) deliberately. Never rely on the client.

## Request lifecycle and the organizer-initiated rule

This is enforced on the server, not just in the UI.

- **Only an authenticated organizer** can create a sponsorship request, and only for an event and package they own, addressed to an existing sponsor.
- There is **no endpoint** that lets a sponsor create a request or proposal. Do not add one, even "for later".
- A sponsor can only act on requests addressed to them: view, accept, reject, request modification, and participate in negotiation as defined by the iteration prompt.
- Model request status as an explicit state machine with a closed set of allowed transitions, each tied to the actor allowed to perform it. Implement transitions in one place (the service), reject illegal transitions with 409, and perform them in a transaction with a concurrency check so two simultaneous actions cannot both succeed.
- Exact statuses and transitions come from the iteration prompt. Do not invent statuses or product behaviour; ask when unspecified.

## Configuration and startup

- Load configuration from environment variables into a typed config struct; fail fast with a clear message if required values are missing. Provide `.env.example` with placeholders only.
- Separate environments (development, test, production). Different secrets and database per environment.
- Graceful shutdown. Health and readiness endpoints that do not expose internals.

## Observability

- Structured logging with `tracing`. Include a request ID on every log line.
- Never log passwords, tokens, session identifiers, full emails or other personal data.
- Log security-relevant events (login failure, forbidden access, state transitions) at appropriate levels.

## Performance

- Never block the async runtime with CPU-heavy or blocking work; move it off the runtime.
- Use connection pooling with sane limits and timeouts. Avoid N+1 queries. Apply request body size and request timeout limits.

## Quality checks (run before reporting done)

Format, Clippy with warnings denied, build, tests, and the SQLx offline metadata check if the project uses it. Fix every warning you introduced.

## Definition of done (backend)

Handlers are thin, validation and authorization are server-side, errors use the common type, OpenAPI is updated, tests cover success and failure paths (see `testing-qa`), and no endpoint violates the organizer-initiated rule.
