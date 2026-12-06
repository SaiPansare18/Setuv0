# Setuva Security Policy

Details live in .cursor/skills/security/SKILL.md. This is the summary.

## Authentication
- Argon2id password hashes. Server-side sessions in httpOnly, Secure, SameSite cookies. Token hash stored only.
- Rotate sessions on login. Revoke on logout, password change and suspension.
- Generic login errors. Rate limits on login and registration.

## Authorization
- Enforced on the server for every request. Deny by default.
- Role from session only. Ownership checked on every record.
- Sponsors can never create requests. Organizers can never edit sponsor packages. Admin cannot write to requests.

## Input and output
- Validate all input on the server. Parameterized SQL only.
- No internal errors, hashes or tokens in responses.

## Transport and browser
- HTTPS with HSTS in production. CORS allowlist. CSRF token plus Origin check. Security headers including CSP.

## Secrets
- Environment variables only. .env is git-ignored. .env.example has placeholders.

## Privacy
- 18+ only. Collect minimum data. Erasure anonymizes records. Legal review before launch (DPDP Act).

## Audit
- Admin and request status actions are logged in append-only tables.
