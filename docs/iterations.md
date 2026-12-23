# iterations.md: Build plan

Work one iteration at a time. Each iteration ends with the report format from `docs/skills.md`.

## Nine-iteration plan structure

This project follows a nine-iteration plan (Iterations 0–8). Iterations 0–2 have been started; Iterations 3–8 are pending. The plan is documented in `setuvo-claude-code-prompts.md` and this file tracks progress against it.

---

## Iteration 0: Foundation

**Goal:** project scaffold, authentication, and base roles.

- Next.js App Router scaffold with TypeScript and Tailwind, design tokens in one place.
- Google sign-in only. No passwords.
- Role assignment: participant (automatic), organiser, sponsor, staff, super admin (founder only). Role changes are approved by the founder.
- Supabase schema with row-level security, default deny.
- `.env.example` with server-only and client (public) keys marked.

**Status:** ✅ Complete for code. Known gaps from `security.md` remain (deletion job, logging helper, security headers not yet implemented).

---

## Iteration 1: Events and registration

**Goal:** event lifecycle, registrations, passes, and retention.

- Event lifecycle: draft, published, active, completed, archived.
- Registration forms per published version; individual or team of up to six members.
- Organiser approval of registrations; passes and QR codes for approved registrations.
- Retention clock starts at completion (45 days).

**Status:** ✅ Complete but unverified. Migrations and RLS policies have not been run against a real Supabase database.

---

## Iteration 2: Event tools

**Goal:** scanners, attendance, food, and staff assignment.

- Scanners (attendance, food) with offline queue and unique scan identifiers.
- Food servings, per-person limits, inventory units.
- Staff assignment per event; staff sessions end when the scanner closes.

**Status:** ✅ Implementation done but uncommitted and out of sequence. Staff and scanner code belongs to Iteration 5 in the nine-iteration plan; this work should be moved or noted as superseded.

---

## Iteration 3: Marketplace and deals

**Goal:** organiser-sponsor interactions, offers, and digital agreements.

- Organiser requests sponsor; sponsor proposes; offers and counter-offers with comments.
- Accepted offer changes agreed terms; digital agreements with template versions and document hashes.
- Sponsor transparency view: aggregates only.
- Metrics: Registered, Attended, Food received, plus optional Submissions and Winners.

**Status:** ⏳ Not started.

---

## Iteration 4: Super admin area

**Goal:** request queue, role approvals, and platform health.

- Request queue, role approvals and revocations.
- Platform health.
- Logged lookups that require a reason and record who viewed what.
- Two-person approval for sensitive super admin actions (design first).

**Status:** ⏳ Not started.

---

## Iteration 5: Hardening and launch

**Goal:** security, logging, and launch readiness.

- Logging helper with masking; alerts for failed sign-ins, lookup volume, deletion job failures.
- Deletion job (daily, personal class only, counts only).
- Security headers, rate limits, input validation.
- Penetration test and OWASP Top 10 review before first college goes live.

**Status:** ⏳ Not started.

---

## Iteration 6: Transparency log

**Goal:** live aggregate metrics display for sponsors.

- Sponsor-facing transparency log showing aggregate event metrics.
- Metrics display: registrations, attendance, food received.
- No participant names or emails reach sponsor view.
- Real-time updates where possible.

**Status:** ⏳ Not started.

---

## Iteration 7: Judging and competition

**Goal:** judging features, submissions, and winners.

- Submission collection and management for judged events.
- Voting and rating mechanism.
- Winner selection and announcement.
- Judges' view and conflict-of-interest controls.

**Status:** ⏳ Not started.

---

## Iteration 8: Launch preparation

**Goal:** final checks and go-live readiness.

- Final integration testing across all iterations.
- Go-live checklist and deployment validation.
- User acceptance testing with pilot college.
- Monitoring and alerting setup for production.

**Status:** ⏳ Not started.

---

## Superseded plan note

The original five-iteration plan (Iterations 0–4, with Hardening as Iteration 5) has been superseded by the nine-iteration plan. Work completed under the old plan remains valid, but Iteration 2's scanner/staff implementation is acknowledged to belong to Iteration 5's scope. Progress markers from the previous plan are preserved above.