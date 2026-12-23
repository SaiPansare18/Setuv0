# security.md: Threat model and required controls

## What we are protecting

* Personal data of organisers, sponsors, staff, and participants.
* Signed agreements and their integrity.
* Event metrics that sponsors rely on for trust.
* Access to the super admin area, which can see across the platform.
* The platform's own secrets: database credentials, the signing key for QR tokens, and future payment and email keys.

## Who might attack, and how

* A curious participant who tries to view another person's registration or pass by changing an address.
* A sponsor who tries to see participant names or emails through the aggregate view or an export.
* An organiser who edits a signed agreement, or deletes a metric that hurts them.
* A staff scanner who records attendance for people who did not attend, or keeps scanning after revocation.
* A person with a copied QR code who tries to check in a team they are not part of.
* Anyone with a leaked link to a verification document or a receipt.
* A compromised founder account, which could read across the platform.
* Automated abuse of sign-in, scanning, request creation, or the lookup flow.

## Required controls

### Access

* Row-level security on every table, with default deny.
* Server-side checks on every route and every action, against the caller's role and event.
* Scanners see only what scanning requires: names and checkboxes, never emails or rosters.
* Super admin access to personal data goes through a logged lookup that requires a reason and records who viewed what.
* Two-person approval for sensitive super admin actions is planned for later. Design the schema so it can be added.

### Authentication

* Google sign-in only. No passwords are stored.
* Short-lived sessions. Secure, HTTP-only cookies. Sign out on all devices is available.
* Super admin sessions expire sooner, and require a second factor such as a passkey or authenticator, once that is set up.
* Staff sessions end when the scanner is closed on a shared device.

### QR tokens

* Each registration has one token per check-in session, signed by the server with a secret that never leaves the server.
* Tokens include the registration identifier and a validity window.
* The scanner verifies the signature offline with a public verification key.
* A token from an expired window, from another registration, or with a changed payload is rejected.
* Each scan is recorded once per member per session, identified by a unique scan identifier.

### Data integrity

* Attendance, servings, offers, comments, and audit entries are append-only. Corrections are new entries that point to the old one.
* Metric snapshots are calculated from member rows, never stored as an independent total.
* Signed agreements store a hash of the exact document and the template version.

### Storage and transport

* HTTPS everywhere. Strict transport security enabled.
* Verification documents in a private storage bucket, accessed only through short-lived signed links.
* Encryption at rest for the database and backups, provided by the hosting platform. Confirm this in the project settings.
* Scanner offline queues are encrypted on the device and cleared after a successful sync.

### Logging and monitoring

* A single logging helper that masks emails, phone numbers, tokens, and document contents.
* No raw request bodies in logs.
* Error reports contain no personal data.
* Alerts for repeated failed sign-ins, unusual lookup volume, and deletion job failures.

### Input and abuse

* Validate every input on the server: form fields, scan tokens, amounts, and file types and sizes.
* Rate limits on sign-in, scanning, request creation, and lookups.
* Security headers: content security policy, no framing, and no mixed content.

### Dependencies and releases

* Regular dependency audit. Remove unused packages.
* No secrets in the repository. Use environment configuration and a secrets manager.
* Each release is tested against the row-level security test suite.

### Pre-launch

* Penetration test by an independent tester before the first college goes live.
* OWASP Top 10 review against the running application.
* A vulnerability reporting route is published, with a response time commitment.
* Backup restore test completed in a separate project.
* Incident response runbook written and rehearsed once.

### Requirements from the start

* The CSP must not allow 'unsafe-inline' in script-src (use a per-request nonce).
* Use the current Next.js convention for request interception (proxy, not the deprecated middleware).
* connect-src must list the exact Supabase project URL, with no wildcard.
* The build must pass without a real .env file.
* The type check (tsc --noEmit) must pass, not only the build.

### Incident handling

1. Contain: revoke the affected sessions, tokens, or keys.
2. Assess: identify what personal data was involved and how many people.
3. Notify: follow `docs/regulations.md` for breach reporting to the Data Protection Board and affected people.
4. Fix and verify: add a test that would have caught it.
5. Record: keep a dated incident record with no personal data in it.