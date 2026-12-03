---
name: security
description: Security engineering for Setuva. Use when working on authentication, sessions, password handling, roles and authorization, ownership checks, input validation, CORS, CSRF, security headers, rate limiting, file uploads, secrets and environment variables, logging of sensitive data, dependency auditing, or any feature that handles user data or access control.
---

# Security

Owns identity, access control and hardening for the whole stack. Treat security as a requirement of every feature, not a final pass.

## Threat posture

Assume all client input is hostile, the client can be modified, and credentials will eventually be probed. The backend must be safe even if the frontend is bypassed.

## Authentication

- Hash passwords with Argon2id using current recommended parameters and a unique salt. Never store or log plaintext passwords. Never invent your own cryptography.
- Use server-side sessions (or short-lived tokens with rotation) delivered in `HttpOnly`, `Secure`, `SameSite` cookies. Never store session tokens in localStorage or sessionStorage.
- Session identifiers are random, long and unguessable; rotate on login and privilege change; expire on logout and inactivity; support revocation.
- Login, signup and password reset must not reveal whether an account exists. Use generic messages and consistent timing.
- Password reset and email verification tokens are single-use, short-lived, random and stored hashed.
- Enforce sensible password rules (length over complexity) and check for common passwords where feasible.
- Rate limit and lock out repeated failed attempts per account and per IP.

## Authorization

Authorization is enforced on the server, on every request, at the service layer.

- **Role checks** (organizer or sponsor) come from the authenticated session, never from client-supplied fields.
- **Ownership checks** on every resource: an organizer can only manage their own events, packages and outgoing requests; a sponsor can only see and act on requests addressed to them and manage their own profile and partnerships.
- Deny by default. Unknown role or missing check means rejected.
- Prevent insecure direct object reference: never trust an ID alone. Verify the caller's relationship to the record.
- Return 404 rather than 403 where revealing existence would leak information.
- **Organizer-initiated rule:** the server must reject any attempt by a sponsor to create a sponsorship request or proposal. Cover this with explicit negative tests.
- Illegal request state transitions and actions by the wrong actor are rejected and logged.

## Input and output safety

- Validate and bound all input on the server (type, length, format, range, enum). Reject oversized bodies.
- SQL: parameterized queries only (see `database-engineering`).
- XSS: rely on React escaping; never render untrusted HTML. If rich text is ever required, sanitize with an allowlist on the server and client.
- Do not reflect internal errors, stack traces, SQL messages or other system details to clients.
- Do not expose sensitive fields (hashes, tokens, internal flags) in any response.
- Avoid open redirects: validate redirect targets against an allowlist.

## Browser and transport protections

- HTTPS everywhere in production with HSTS.
- CORS: explicit allowlist of origins, methods and headers. No wildcard with credentials.
- CSRF protection for cookie-authenticated state-changing requests (SameSite plus a token or origin check).
- Security headers: Content-Security-Policy (tuned for the Next.js and 3D setup), X-Content-Type-Options, frame protection, Referrer-Policy, Permissions-Policy.
- Verify any CSP exceptions needed for WebGL or workers are the narrowest possible.

## Abuse protection

- Rate limiting on authentication, request creation, messaging and any expensive or public endpoint.
- Limits on payload size, pagination size, and number of requests or messages a user can create in a period.
- Guard against enumeration of users, sponsors and events through discovery and search endpoints.

## File uploads (when introduced)

- Allowlist file types by content inspection, not extension alone. Enforce size limits.
- Generate server-side filenames; never use user-supplied paths. Store outside the web root or in object storage with private access and short-lived signed URLs.
- Process images safely (strip metadata, re-encode). Scan if feasible. Serve with correct content type and download headers.

## Secrets and configuration

- Secrets live only in environment variables or a secrets manager; never in code, git history, logs, client bundles or `NEXT_PUBLIC_` variables.
- `.env` files are ignored by git; `.env.example` has placeholders only.
- Separate secrets per environment. Rotate on exposure. Use least-privilege credentials for the database and any third-party service.

## Privacy and logging

- Collect only needed personal data. Do not log passwords, tokens, session IDs or full personal data.
- Keep an audit trail of sensitive actions (login, role-relevant changes, request state transitions) without storing secrets.
- Document data retention and deletion behaviour when personal data is stored.

## Dependencies and supply chain

- Audit regularly (cargo audit or deny, npm audit). Review new dependencies for maintenance, licenses and necessity.
- Commit lockfiles. Pin and update deliberately. Treat copied component-library code as third-party code to review.

## Review checklist (apply to every feature)

1. Who can call this, and where is that enforced on the server?
2. Does it verify ownership of every record it touches?
3. Is all input validated and bounded?
4. What does it leak in success and error responses?
5. Can it be abused at scale (rate limits)?
6. Does it log anything sensitive?
7. Does it keep the sponsorship flow organizer-initiated?
8. Are negative tests present for the failure cases above?

## Definition of done (security)

Authentication and authorization verified on the server, negative tests passing, no secrets in code or client bundles, headers and CORS configured, and any unresolved risk stated plainly in the report.
