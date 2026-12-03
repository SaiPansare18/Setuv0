---
name: testing-qa
description: Testing and quality assurance standards for Setuva using Vitest, Playwright and Rust tests. Use when writing or running tests, deciding what tests a change needs, verifying acceptance criteria, checking accessibility and responsive behaviour, reviewing a completed iteration, or preparing the final implementation report. Make sure to use it before declaring any task done.
---

# Testing and QA

Owns how work is verified. Rules for what to build live in the other skills; this skill defines how to prove it works.

## Principle

Do not report success without evidence. A change is done only when its behaviour is demonstrated by tests or direct verification, and anything unverified is stated plainly. A good-looking interface is not proof of working functionality.

## Test strategy

- **Many unit tests, fewer integration tests, few end-to-end tests.** Put each test at the lowest level that can catch the bug.
- Test behaviour and outcomes, not implementation details.
- Tests are deterministic, independent and fast. No reliance on test order, wall-clock time or external services.
- Every bug fix includes a regression test that fails before the fix.

## Backend (Rust)

- Unit tests for services, validation and state transitions.
- Integration tests against a real PostgreSQL test database (not mocks) using SQLx test support, with migrations applied automatically and isolated data per test.
- API-level tests for each endpoint: success, validation failure, unauthenticated, forbidden, not found, conflict.
- Required quality commands before done: format check, Clippy with warnings denied, build, test, and SQLx metadata check if used.
- Verify the generated OpenAPI spec reflects the implemented behaviour.

## Frontend (Vitest)

- Unit tests for utilities, schema validation and hooks.
- Component tests for forms and interactive components: rendering, loading, empty and error states, validation messages, user events.
- Mock the network at the API boundary only. Use accessible queries (role, label) so tests also guard accessibility.
- Required before done: type check, lint, unit tests, production build.

## End-to-end (Playwright)

- Cover critical user journeys, not every screen: signup and login per role, organizer creating an event and package, discovering a sponsor, sending a request, sponsor responding, negotiation, partnership tracking (as each exists).
- Use stable selectors (roles, labels, test IDs). No arbitrary sleeps; wait on conditions.
- Run against a seeded test environment with a clean state per run.
- Run key flows at mobile, tablet and desktop viewports.
- Capture traces and screenshots on failure.

## Mandatory negative tests for the product rules

These must exist and pass:
1. A sponsor cannot create a sponsorship request or proposal (API rejects it; UI offers no such control).
2. An organizer cannot send a request for an event or package they do not own.
3. A sponsor cannot view or act on a request addressed to a different sponsor.
4. An organizer cannot view or alter another organizer's events or requests.
5. Illegal request state transitions are rejected, including actions by the wrong actor.
6. Unauthenticated access to protected endpoints and routes is rejected.
7. Concurrent conflicting actions on one request cannot both succeed.

## Accessibility and responsive checks

- Automated accessibility scan on key pages (for example axe via Playwright), plus manual keyboard-only pass on new interactive features.
- Confirm visible focus, labels, contrast, and reduced-motion behaviour.
- Confirm no horizontal scroll and usable layouts at 360, 768, 1024 and 1440 px.
- For 3D pages: confirm the fallback works with WebGL disabled and with reduced motion, and note performance observations.

## Test data

- Use factories or fixtures with clearly fake data. Never use real personal data.
- Keep test credentials and secrets in test configuration only.

## Reviewing a completed iteration

Compare the work against the iteration prompt and classify each requirement as:
- **Completed**: implemented and verified.
- **Partially completed**: working but missing parts, stated explicitly.
- **Not implemented**.
- **Defective**: implemented but wrong or failing.
- **Requires further verification**: could not be confirmed.

Pay particular attention to real functionality, API integration, database persistence, authorization, responsive behaviour, security and performance. Do not approve incomplete work because it looks good.

## Final report must include

Commands run and their actual results, tests added or changed, requirements by classification above, known gaps, flaky or skipped tests with reasons, and manual checks performed.

## Definition of done (testing)

All required commands pass, new behaviour has tests at the right level, mandatory negative tests exist, accessibility and responsive checks are done, and the report honestly lists everything unverified.
