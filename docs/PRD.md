# Setuva — Product requirements (Version 1)

Docs only. This PRD states what Version 1 is. It does not add product surface beyond the project rule plus this iteration. Ideas that are not decided sit under [Open questions](#11-assumptions-open-questions-and-risks).

**Conflict to resolve before implementation.** The project rule (§2) and the `rust-backend`, `security`, and `testing-qa` skills say the organizer owns the sponsorship package. This iteration says the sponsor owns and publishes packages, and the organizer selects one. Requests stay organizer-initiated either way. This document follows the iteration. The rule and skills are not changed here.

## 1. Vision, positioning, and the bridge

Setuva is a sponsorship discovery and partnership marketplace. It connects **event organizers** (colleges, festival committees, technical and cultural organizers, independent organizers) with **sponsors** (brands, companies, startups, local and regional businesses).

The bridge is the product, not only a visual metaphor. Each side has a bank:

- The sponsor publishes what they offer.
- The organizer chooses an offer and walks across by sending the request.
- The sponsor answers. A partnership exists only when both sides mark agreed.

Version 1 is a focused web product for one region. It is not an events platform, a payments product, or an AI matcher.

Public pages explain this one direction of travel. They do not show a sponsor starting a deal. See the project rule, sections 10 and 11: the public site is marketing only, with placeholder links for organizer and sponsor entry.

## 2. Goals and Version 1 scope

### Goals

- An organizer in the launch geography can find a sponsor, select one of that sponsor's published packages, and send a request for their own event.
- A sponsor can publish packages, read events, and respond only to requests addressed to them.
- A partnership is confirmed only when both sides mark agreed. Money moves outside Setuva.
- The product refuses every path that would let a sponsor start a sponsorship.

### In scope

- Accounts for organizer, sponsor, and admin.
- Profiles, organizer events, sponsor-owned packages, discovery, requests, the response cycle, and confirmed partnerships.
- A public marketing site with no product workflow.

### Explicitly deferred

| Deferred | Meaning in Version 1 |
|---|---|
| AI matching | No recommendations, scores, or automated pairing. Discovery is search and filters only. |
| Payments | No checkout, invoices, payouts, or payment status. Parties settle offline after they agree. |
| Advanced ROI analytics | No return models, attribution, or performance dashboards. |
| Automated event operations | No ticketing, schedules, check-in, vendors, or event-day tools. |
| Native mobile app | Responsive web only. No app store client. |

Also out of scope, because the project rule forbids them: sponsor-initiated requests, sponsor-posted proposals, and any "sponsor invites organizer" flow. A published package is not a proposal. It does not create a request.

## 3. User roles

Role is stored on the server and read from the session. The client cannot choose or switch it. One account has one role.

### Organizer

**Can**

- Create and edit their own profile and events.
- Search sponsors and read those sponsors' published packages.
- Send a sponsorship request for their own event, against one published package.
- Withdraw their open request, revise it after changes are requested, and mark agreed.
- Read their own requests and confirmed partnerships.

**Cannot**

- Send a request for someone else's event.
- Act on another organizer's requests.
- Mark agreed on behalf of the sponsor.
- Take or record payment.

### Sponsor

**Can**

- Create and edit their own company profile and preferences.
- Create, edit, publish, and unpublish their own sponsorship packages.
- Browse events in the launch geography (read only).
- Read requests addressed to them.
- Reject, request changes, or mark agreed on those requests.
- Read their own confirmed partnerships.

**Cannot**

- Create a sponsorship request or proposal.
- Attach themselves to an event.
- Start from a package, an event, or a "contact organizer" action.
- Read or act on another sponsor's requests.
- Mark agreed on behalf of the organizer.
- Take or record payment.

### Admin

Admin is not a party to any sponsorship. Powers beyond the list below are not specified. See open questions.

**Can**

- Sign in with the admin role.
- Read accounts, events, packages, requests, and partnerships in order to oversee the marketplace.

**Cannot**

- Create events, packages, requests, or proposals.
- Mark agreed, reject, withdraw, or request changes for a party.
- Change a user's role by acting as that user.
- Take or record payment.
- Use admin tools on the public marketing site.

## 4. Core rule: organizer-initiated requests

The organizer discovers a sponsor and sends the request. The sponsor receives it, then rejects, requests changes, or marks agreed.

Sponsors may browse events. Browsing does not create a proposal. There is no sponsor-posted proposal, no sponsor-started request, and no invite-the-organizer action.

### How it is enforced

| Layer | Enforcement |
|---|---|
| UI | A sponsor never sees a control to create a request or proposal. Event browsing has no "propose", "apply", or "invite organizer" action. Sending a request is on the organizer's own event, after they select a published package. The public site has no request workflow at all. |
| API | Only an authenticated organizer can create a request, and only for an event they own, a package that is published, and the sponsor who owns that package. There is no create-request or create-proposal route for a sponsor. A sponsor route that attempted it is rejected. The service, not the handler, checks the actor and the transition. Illegal transitions return 409. Where revealing that a record exists would leak information, return 404. |
| Database | The request row stores the organizer who created it, that organizer's event, the sponsor, and the sponsor's package. The creating account is an organizer. There is no origin column, enum value, or table for a sponsor-initiated proposal. A sponsor cannot be the creator. Package ownership and event ownership are checked by foreign keys. Status is a closed set. |
| Tests | Negative tests must fail the build if a sponsor can create a request or proposal (API rejected, and the UI has no such control). Also: a sponsor cannot read or act on another sponsor's request; an organizer cannot use another organizer's event or request; the wrong actor cannot run a transition; unauthenticated calls to protected routes fail; two concurrent conflicting actions on one request cannot both succeed. |

## 5. Ownership of packages and events

| Record | Owner | Who publishes | Who selects |
|---|---|---|---|
| Event | Organizer | Organizer, by creating it | Sponsor may only read it |
| Sponsorship package | Sponsor | Sponsor | Organizer, when sending a request |
| Sponsorship request | Created by the organizer | — | Addressed to the package's sponsor |
| Partnership | Both parties, once confirmed | — | Neither party assigns the other |

An organizer cannot edit a sponsor's package. A sponsor cannot edit an organizer's event. Unpublishing a package stops new selections. It does not rewrite requests already sent.

**Assumption (see §11):** a request stores the package terms as they were when the organizer sent it, so a later edit to the package does not change an open request.

This ownership split conflicts with the current project rule and skills, which still say the organizer owns the package. Do not implement packages until that conflict is explicitly resolved.

## 6. Functional requirements

### Accounts

| ID | Requirement |
|---|---|
| FR-AUTH-01 | A person can register as an organizer or as a sponsor. They cannot register as an admin through the public form. |
| FR-AUTH-02 | The account is unusable for product actions until the email is verified. Verification tokens are single-use, short-lived, random, and stored hashed. |
| FR-AUTH-03 | A verified user can log in with email and password. Login and signup do not reveal whether an email exists. |
| FR-AUTH-04 | The user can log out. Logout ends the server session. |
| FR-AUTH-05 | The user can reset a forgotten password. Reset tokens are single-use, short-lived, random, and stored hashed. |
| FR-AUTH-06 | Sessions are server-side. The role comes from the session, never from a client field. |
| FR-AUTH-07 | An admin account exists only when provisioned out of band, not via signup. |

### Profiles

| ID | Requirement |
|---|---|
| FR-PROF-01 | An organizer can create and edit their own profile (name, organization, contact, geography). |
| FR-PROF-02 | A sponsor can create and edit their own company profile and preferences: industry, audience, geography, and budget. |
| FR-PROF-03 | A user cannot read or edit another account's private profile fields. Discovery shows only the fields needed to choose a counterpart. |

### Events

| ID | Requirement |
|---|---|
| FR-EVT-01 | An organizer can create an event they own: name, description, place, and date. The place is inside the launch geography (§10). |
| FR-EVT-02 | An organizer can edit their own event. They cannot edit or delete another organizer's event. |
| FR-EVT-03 | A sponsor can read events in the launch geography. The read view has no request or proposal action. |

### Sponsorship packages

| ID | Requirement |
|---|---|
| FR-PKG-01 | A sponsor can create a package they own: name, what is included, and price as an integer in minor units plus currency (INR for Version 1). |
| FR-PKG-02 | A sponsor can publish and unpublish their own package. Organizers can select only published packages. |
| FR-PKG-03 | A sponsor cannot send that package to an organizer. Publishing does not create a request. |
| FR-PKG-04 | A sponsor cannot edit or unpublish another sponsor's package. An organizer cannot edit a package. |

### Discovery

| ID | Requirement |
|---|---|
| FR-DISC-01 | An organizer can search sponsors by industry, audience, geography, and budget. Results are a filtered list, not a ranked recommendation. |
| FR-DISC-02 | An organizer can open a sponsor and see that sponsor's published packages. |
| FR-DISC-03 | A sponsor can browse events in the launch geography. Results are a filtered list, not a match. |
| FR-DISC-04 | The product does not suggest, score, or auto-pair organizers and sponsors. |

### Requests

Closed status set: `open`, `changes_requested`, `rejected`, `withdrawn`, `expired`, `confirmed`.

Agreement marks are two flags (organizer, sponsor). Both clear when the sponsor requests changes. A mark is allowed only while the request is `open`.

| ID | Requirement |
|---|---|
| FR-REQ-01 | An organizer can create a request for their own event, one published package, and the sponsor who owns that package. Status becomes `open`. |
| FR-REQ-02 | A sponsor, an admin, or an anonymous caller cannot create a request or proposal. |
| FR-REQ-03 | The sponsor addressed by the request can read it. Other sponsors cannot. |
| FR-REQ-04 | That sponsor can reject an `open` or `changes_requested` request. Status becomes `rejected` (terminal). |
| FR-REQ-05 | That sponsor can request changes on an `open` request. Status becomes `changes_requested`, and both agreement marks clear. |
| FR-REQ-06 | The organizer can revise a `changes_requested` request. Status returns to `open`. |
| FR-REQ-07 | The organizer can withdraw an `open` or `changes_requested` request. Status becomes `withdrawn` (terminal). |
| FR-REQ-08 | While `open`, either party can mark agreed. When the second party marks agreed, status becomes `confirmed`. |
| FR-REQ-09 | A request that is still `open` or `changes_requested` when its expiry time passes becomes `expired` (terminal). No further response is accepted. The expiry duration is an open question; the transition is not. |
| FR-REQ-10 | Any other transition, or the right transition by the wrong actor, is rejected and logged. |
| FR-REQ-11 | Each request keeps an immutable history of who did what and when. History is not overwritten when status changes. |

### Partnership

| ID | Requirement |
|---|---|
| FR-PART-01 | A confirmed partnership exists only when the request reaches `confirmed` because both sides marked agreed on the same open terms. |
| FR-PART-02 | Both parties can read their confirmed partnerships. Confirmation does not collect money or start a payment. |
| FR-PART-03 | Version 1 stores no payment, invoice, or "paid" state. The product tells both parties that settlement is offline. |

### Admin

| ID | Requirement |
|---|---|
| FR-ADM-01 | An admin can read accounts, events, packages, requests, and partnerships. |
| FR-ADM-02 | An admin cannot create or transition those records as a party. |

### Public site

| ID | Requirement |
|---|---|
| FR-PUB-01 | The public site explains the organizer-initiated bridge. It does not promise AI matching, payments, ROI analytics, or a mobile app. |
| FR-PUB-02 | It has no authentication, dashboards, events, or request workflows. Organizer and sponsor entry points are links to placeholder routes only. |
| FR-PUB-03 | Public copy uses no lorem ipsum, fake statistics, or fake testimonials. |

## 7. Non-functional requirements

### Security

| ID | Requirement |
|---|---|
| NFR-SEC-01 | Passwords are hashed with Argon2id and a unique salt. Plaintext passwords are never stored or logged. |
| NFR-SEC-02 | Session cookies are `HttpOnly`, `Secure`, and `SameSite`. Session ids are long and random, rotate on login and privilege change, and can be revoked. |
| NFR-SEC-03 | Authorization runs on the server for every protected action: role, then ownership. Deny by default. |
| NFR-SEC-04 | All input is validated and bounded on the server. Queries are parameterized. |
| NFR-SEC-05 | Login, signup, and password reset are rate-limited per account and per IP. |
| NFR-SEC-06 | Errors returned to clients do not include stack traces, SQL, or internal ids beyond the request id. |
| NFR-SEC-07 | Secrets live in the environment, not in the repo, logs, or public client variables. |

### Performance

| ID | Requirement |
|---|---|
| NFR-PERF-01 | List endpoints for sponsors, events, packages, and requests are paginated and ordered. Responses are bounded. |
| NFR-PERF-02 | The public page meets the `3d-web-design` budget when 3D is added: 60 fps desktop, 30 fps or better on mobile, canvas not in the initial bundle, and the page works with no 3D. |
| NFR-PERF-03 | Numeric API latency targets are not set. Do not invent them in implementation. |

### Accessibility

| ID | Requirement |
|---|---|
| NFR-A11Y-01 | Product and public UI meet WCAG 2.2 AA for contrast, keyboard use, visible focus, and names and labels. |
| NFR-A11Y-02 | `prefers-reduced-motion` is honored. No task requires motion or a 3D canvas. |
| NFR-A11Y-03 | Layouts are checked at 375, 768, 1280, and 1920 px on design review, and remain usable on a phone. |

### Privacy (India's DPDP Act)

Setuva is the data fiduciary. Users are data principals. This is a product requirement, not a legal opinion.

| ID | Requirement |
|---|---|
| NFR-PRIV-01 | Collect only personal data needed to run accounts, discovery, requests, and partnerships. State the purpose at collection. |
| NFR-PRIV-02 | Do not use that data for AI matching, advertising sale, or analytics products. Those uses are out of scope. |
| NFR-PRIV-03 | A user can request access to, correction of, and erasure of their personal data, and can reach a grievance contact. |
| NFR-PRIV-04 | Passwords, session tokens, and reset tokens are not logged. Audit logs record sensitive actions without storing secrets or full personal data. |
| NFR-PRIV-05 | Retention and deletion periods are documented before production. The periods themselves are an open question. |
| NFR-PRIV-06 | Version 1 is operated for users in the launch geography. Cross-border transfer of personal data is not an approved feature. |

The Act treats under-18s as children. Whether college organizers under 18 may register is an open question. Do not build a parental-consent flow unless that question is answered yes.

### Scale to more regions

| ID | Requirement |
|---|---|
| NFR-SCALE-01 | Geography is stored data (city, state), not a branch in the code. Adding a region later must not require a new service. |
| NFR-SCALE-02 | Version 1 discovery, event creation, and sponsor browse only return the launch geography in §10. |
| NFR-SCALE-03 | Stay a modular monolith: one Next.js app, one Rust API, one PostgreSQL database. |

## 8. User journeys

### Organizer — send a request and reach agreement

1. Register as an organizer and verify email.
2. Complete the organizer profile, with geography inside the launch area.
3. Create an event they own in that area.
4. Search sponsors by industry, audience, geography, and budget.
5. Open a sponsor and read their published packages. No package is pre-selected by the system.
6. Choose one published package and send a request tied to their event. The request is `open`.
7. Wait. The sponsor rejects, requests changes, or marks agreed.
8. If changes are requested, revise the request or withdraw it.
9. Mark agreed while the request is `open`.
10. When the sponsor has also marked agreed, both see a confirmed partnership and the note that payment is offline.

### Sponsor — publish a package and answer a request

1. Register as a sponsor and verify email.
2. Complete the company profile and preferences.
3. Create a package and publish it. This does not contact any organizer.
4. Browse events if they want context. Leave without a way to propose.
5. Open a request addressed to them.
6. Reject it, request changes, or mark agreed.
7. If they requested changes, wait for a revised `open` request, then reject, request changes again, or mark agreed.
8. When both have marked agreed, see the same confirmed partnership. Settle payment offline.

### Admin — oversee without becoming a party

1. Sign in with a provisioned admin account.
2. Read accounts, events, packages, requests, and partnerships.
3. Stop. There is no action that sends, answers, or confirms a sponsorship.

### Edge cases

**Rejection.** The sponsor rejects an `open` or `changes_requested` request. Status is `rejected`. The organizer cannot resend on that row. The organizer may send a new request only if a later iteration allows a second request for the same event, package, and sponsor. That repeat rule is an open question. The sponsor sees no path to turn the rejection into their own proposal.

**Changes requested.** The sponsor sends the request back. Both agreement marks clear. The organizer revises, and the request is `open` again, or the organizer withdraws. The sponsor does not edit the organizer's event and does not issue a counter-proposal as a new request.

**Withdrawal.** The organizer withdraws while the request is `open` or `changes_requested`. Status is `withdrawn`. The sponsor can read the outcome and cannot accept, reject, or mark agreed afterward. Withdrawal after `confirmed` is not a Version 1 feature.

**Expired request.** The expiry time passes while the request is still `open` or `changes_requested`. Status is `expired`. Marks no longer count, and neither party can respond. A confirmed partnership is not created from an expired request. What the duration is, and whether a revision resets the clock, are open questions.

## 9. Confirmed partnership

A partnership is confirmed when all of the following are true:

1. The request was created by the organizer.
2. The request is `open` (not changes-requested, rejected, withdrawn, or expired).
3. The organizer has marked agreed.
4. The sponsor has marked agreed.
5. Both marks refer to the same terms (marks were cleared by the latest change request, if any).

One side marking agreed does nothing except record that mark. The sponsor's mark is not an acceptance that confirms the partnership alone. The organizer's mark is not a confirmation alone.

Payment is handled offline in Version 1. Setuva does not hold funds, issue invoices, or track whether anyone was paid.

## 10. Initial geography

Version 1 launches only in:

- Mumbai
- Navi Mumbai
- Maharashtra

Events must be located there. Sponsor discovery and event browsing in Version 1 return records in that set only. The data model still stores geography as data so later regions are possible without a new system (NFR-SCALE-01).

## 11. Assumptions, open questions, and risks

### Assumptions

- One person, one account, one role. The same human does not act as organizer and sponsor.
- Version 1 copy and UI are in English.
- Package price is informational. It is not a charge.
- A request freezes the package terms at send time.
- Admin accounts are created by operators, not by signup.
- "Accept" in the project rule means the sponsor's mark-agreed action, not a one-sided confirmation.

### Open questions

1. **Package ownership conflict.** Confirm that sponsors own packages, and then update the project rule (§2) and the `rust-backend`, `security`, `database-engineering`, and `testing-qa` skills. Until that confirmation, do not implement packages. The skills currently say an organizer sends a request only for a package they own, and that an organizer must not send a request for a package they do not own.
2. **Does "sponsor-posted offers" in project rule §1 forbid published packages?** This PRD treats a package as a catalog item, not a proposal. If that reading is rejected, package publishing must be removed from scope.
3. **Request expiry.** How long is the window? Does a revision reset it? Which clock is used?
4. **Repeat requests.** After rejection, withdrawal, or expiry, may the organizer send another request for the same event, package, and sponsor?
5. **Admin powers.** Is read-only oversight enough? Suspension, removal of an event or package, and grievance handling are not specified.
6. **Retention.** How long are accounts, requests, and partnership records kept after erasure is requested? Which partnership records must be retained?
7. **Under-18 organizers.** May they register? If yes, the DPDP Act's child-consent rules apply and are not designed here.
8. **Email beyond verification and reset.** Are request updates sent by email, or is in-app status enough?
9. **Languages.** Is English-only acceptable for Mumbai, Navi Mumbai, and Maharashtra in Version 1?
10. **Numeric performance targets.** None are set (NFR-PERF-03).

### Risks

- Implementing sponsor-owned packages before the rule and skills are updated will produce an API that contradicts its own tests.
- A "browse events" button that sits next to a propose action would break the organizer-initiated rule even if the API refused the call.
- Calling a single sponsor "Accept" a confirmed partnership would skip the organizer's agreement mark.
- Storing live package rows only by reference would let a sponsor change terms after the organizer has marked agreed.
- Collecting extra profile fields "for later AI matching" would breach purpose limitation and the deferred-scope list.
