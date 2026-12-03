# Setuva Product Requirements Document (PRD)

Version: 1.0 (Iteration 1A)
Status: Draft for founder and ChatGPT review

---

## 1. Vision

Setuva is a sponsorship discovery and partnership marketplace. It connects event organizers with sponsors (brands, companies, startups, local businesses) through structured, trackable partnerships.

The name comes from *Setu*, meaning bridge. The product is the bridge between event opportunities and the businesses that want to back them.

Positioning: Discover the right partners. Build meaningful partnerships. Measure real impact.

## 2. Goals

1. Let organizers find relevant sponsors and send structured, personalized requests.
2. Let sponsors publish what they offer and manage incoming requests in one place.
3. Make every request's status and history visible to both sides.
4. Build trust through verification and moderation.
5. Launch in Mumbai, Navi Mumbai and wider Maharashtra, with an architecture that can expand to other regions.

## 3. Version 1 scope

### In scope
- Authentication and role-based access
- Organizer and sponsor profiles
- Event creation, editing and publishing
- Sponsor discovery, search and filtering
- Sponsor-owned sponsorship packages (tiers, pricing, deliverables)
- Organizer-initiated sponsorship requests
- Sponsor responses: accept, reject, request modifications
- Negotiation and status tracking
- In-app status plus email for key events
- Admin dashboard, verification and moderation

### Deferred (not built in Version 1)
- AI-powered sponsor matching
- Integrated payment gateway
- Advanced ROI analytics
- Automated event operations
- Native mobile application

The architecture stays extensible for these, but nothing is built early.

## 4. Roles

### 4.1 Organizer
Colleges, universities, festival committees, technical and cultural event teams, independent organizers.

Can:
- Create and manage an organizer profile
- Create, edit and publish events
- Browse and search sponsors and their published packages
- Select a sponsor and a sponsor-owned package
- Create, submit, revise and withdraw sponsorship requests
- Negotiate on their own requests, including asking for package modifications
- Mark a partnership as agreed

Cannot:
- Create, edit or publish sponsor packages
- Act on requests belonging to other organizers

### 4.2 Sponsor
Brands, companies, startups, local and regional businesses.

Can:
- Create and manage a sponsor profile (industry, interests, audience, geography)
- Create, publish, edit and unpublish their own sponsorship packages
- Browse published events (view only)
- Receive requests, review event details and proposals
- Accept, reject or request modifications
- Negotiate on requests addressed to them
- Mark a partnership as agreed

Cannot:
- Create a sponsorship request or proposal of any kind
- See "propose", "apply" or "request" actions on events

### 4.3 Admin
Can:
- Verify and suspend users and organizations
- Hide or remove profiles, events and packages that break the rules
- Review reports and disputes
- View platform activity

Cannot:
- Edit, create or negotiate sponsorship requests
- Impersonate users

## 5. Core product rule (non-negotiable)

**Sponsorship requests originate only from organizers. Sponsors cannot independently create proposals.**

A published sponsor package is a catalog item. It is not a proposal. Only an organizer can turn a package into a request.

### Workflow
1. Organizer creates and publishes an event.
2. Organizer discovers sponsors.
3. Organizer explores a sponsor's published packages.
4. Organizer selects a sponsor and a package.
5. Organizer creates and submits a personalized request.
6. Sponsor receives and reviews it.
7. Sponsor accepts, rejects or requests modifications.
8. Both sides negotiate and track the request.
9. When both mark "agreed", the partnership is confirmed.

### How the rule is enforced
| Layer | Enforcement |
|---|---|
| UI | No request-creation controls anywhere in sponsor views. |
| API | No sponsor-facing endpoint that creates a request. |
| Backend | Authorization rejects any request creation by a non-organizer, regardless of the UI. This is the real enforcement. |
| Database | Every request references an organizer-owned event and a sponsor-owned package. The initiator is always an organizer. |
| Tests | Automated tests prove that sponsors cannot create requests and that organizers cannot edit sponsor packages. |

## 6. Ownership rules

| Object | Owner | Who can edit | Who can view |
|---|---|---|---|
| Organizer profile | Organizer | Organizer | Sponsors, admin |
| Sponsor profile | Sponsor | Sponsor | Organizers, admin |
| Event | Organizer | Owning organizer | Published: everyone signed in. Draft: owner and admin |
| Package | Sponsor | Owning sponsor | Published: organizers. Draft: owner and admin |
| Request | Created by organizer | Organizer revises their own; sponsor responds | The two parties and admin (read-only) |

Negotiation never changes a published package. If a sponsor agrees to a modification, it applies to that request only.

## 7. Functional requirements

### Authentication and access (AUTH)
- FR-AUTH-01: Users register as Organizer or Sponsor with email and password.
- FR-AUTH-02: Users log in and out using secure cookie-based sessions.
- FR-AUTH-03: Users must be 18 or older and confirm this at registration.
- FR-AUTH-04: Every API route enforces role-based authorization.
- FR-AUTH-05: Users can change their password and delete their account.
- FR-AUTH-06: Admin accounts are created by seeding, not public registration.

### Profiles (PROF)
- FR-PROF-01: Organizers maintain an organization profile (name, type, location, description, contact).
- FR-PROF-02: Sponsors maintain a business profile (name, industry, location, description, interests, target audience, geographic focus).
- FR-PROF-03: Each profile shows a verification status: unverified, pending or verified.
- FR-PROF-04: Each role has its own dashboard.

### Events (EVT)
- FR-EVT-01: Organizers create events with title, category, dates, location, description, expected audience and reach.
- FR-EVT-02: Events have states: draft, published, archived.
- FR-EVT-03: Organizers edit and unpublish their own events.
- FR-EVT-04: Organizers attach images and documents to events.
- FR-EVT-05: Published events can be browsed by sponsors (view only).

### Packages (PKG)
- FR-PKG-01: Sponsors create packages with name, tier, price or budget range (INR), deliverables and terms.
- FR-PKG-02: Packages have states: draft, published, archived.
- FR-PKG-03: Only the owning sponsor can edit, publish or archive a package.
- FR-PKG-04: Organizers can view published packages but cannot edit them.
- FR-PKG-05: Archiving a package does not affect existing requests that reference it.

### Discovery (DISC)
- FR-DISC-01: Organizers browse a sponsor directory.
- FR-DISC-02: Organizers search and filter by industry, location, budget range, audience and interests.
- FR-DISC-03: Sponsor detail pages show profile, verification status and published packages.
- FR-DISC-04: Sponsors can browse published events, with no request controls.

### Requests (REQ)
- FR-REQ-01: Only organizers can create a request.
- FR-REQ-02: A request references one organizer-owned published event and one sponsor-owned published package.
- FR-REQ-03: A request includes a personalized message and any proposed notes or adjustments.
- FR-REQ-04: A request moves through defined statuses (detailed in the Iteration 1B state machine).
- FR-REQ-05: Only one active request is allowed per event and package pair.
- FR-REQ-06: Organizers can withdraw an active request.
- FR-REQ-07: A request expires after 14 days with no sponsor response. An organizer revision resets the clock.
- FR-REQ-08: After rejection, withdrawal or expiry, an organizer may send a new request for the same event and package.
- FR-REQ-09: Both parties see the full request history.

### Responses and negotiation (NEG)
- FR-NEG-01: Sponsors accept, reject or request modifications on incoming requests.
- FR-NEG-02: Rejection and modification requests include a reason or note.
- FR-NEG-03: Organizers revise and resubmit after a modification request.
- FR-NEG-04: Organizers may request package modifications through negotiation on their own request. This never alters the published package.
- FR-NEG-05: Negotiation messages are stored as part of the request history.
- FR-NEG-06: A partnership is confirmed when both sides mark "agreed".

### Notifications (NOTIF)
- FR-NOTIF-01: Status changes appear in-app.
- FR-NOTIF-02: Email is sent for key events: request received, sponsor response, modification requested, partnership confirmed, request expiring or expired.

### Administration (ADM)
- FR-ADM-01: Admin dashboard with platform activity overview.
- FR-ADM-02: Admin verifies or suspends users and organizations.
- FR-ADM-03: Admin hides or removes events, packages and profiles.
- FR-ADM-04: Users can report content. Admin reviews reports and disputes.
- FR-ADM-05: Admin actions are written to an audit log.
- FR-ADM-06: Admin has no write access to requests or negotiations.

### Privacy and legal (LEG)
- FR-LEG-01: Terms of service and privacy policy pages.
- FR-LEG-02: Users can request erasure. Personal data is deleted and partnership records are kept in anonymized form.

## 8. Non-functional requirements

### Security
- Passwords hashed with a modern algorithm (Argon2).
- httpOnly, secure, same-site session cookies. CSRF protection.
- Validation on all backend inputs.
- Rate limiting on authentication and write endpoints.
- No secrets in the repository.
- Audit log for admin and status-changing actions.

### Performance
- API p95 latency under 300 ms for reads and 500 ms for writes.
- Public website mobile Lighthouse performance target of 85 or higher.
- 3D loads lazily and never blocks first paint.

### Accessibility
- WCAG 2.1 AA target.
- Full keyboard navigation and visible focus.
- Reduced-motion support everywhere.
- The site is fully usable without 3D or WebGL.

### Privacy (India DPDP Act)
- Collect only necessary personal data.
- Clear consent and privacy notice at registration.
- Erasure support as described in FR-LEG-02.
- Legal review required before launch.

### Scalability
- Modular monolith. No microservices in Version 1.
- Locations modelled as structured data (state, city) so new regions need no restructuring.
- Code is i18n-ready. Launch is English only. Hindi and Marathi come later.

### Reliability
- Database migrations are versioned and repeatable.
- Daily database backups in production.

## 9. User journeys

### 9.1 Organizer
1. Registers as an organizer and confirms they are 18 or older.
2. Completes their organization profile.
3. Creates an event and publishes it.
4. Browses sponsors and filters by industry, location and budget.
5. Opens a sponsor and views its published packages.
6. Selects a package and writes a personalized request.
7. Submits and tracks it on the dashboard.
8. Receives the sponsor's response by in-app notice and email.
9. If modifications are requested, revises and resubmits.
10. Negotiates until both sides agree.
11. Marks "agreed". The partnership is confirmed.

### 9.2 Sponsor
1. Registers as a sponsor and confirms they are 18 or older.
2. Completes their business profile with interests and audience.
3. Creates and publishes sponsorship packages.
4. Receives a request by in-app notice and email.
5. Reviews the event details and the organizer's proposal.
6. Accepts, rejects or requests modifications.
7. Negotiates if needed.
8. Marks "agreed". The partnership is confirmed.

A sponsor may also browse published events. Browsing never leads to a way to start a proposal.

### 9.3 Admin
1. Logs in with a seeded admin account.
2. Reviews pending verifications and approves or rejects them.
3. Reviews reported content and disputes.
4. Hides content or suspends an account where needed.
5. Reviews the audit log.

### 9.4 Edge cases
| Case | Behaviour |
|---|---|
| Sponsor rejects | Request closes. Organizer sees the reason and may send a new request later. |
| Modifications requested | Organizer revises and resubmits. Expiry clock resets. |
| Organizer withdraws | Request closes. A new request may be sent later. |
| No response in 14 days | Request expires. Both sides are notified. A new request may be sent. |
| Duplicate request | Blocked while an active request exists for the same event and package. |
| Package archived mid-request | Existing request continues. No new requests can use that package. |
| Event unpublished mid-request | Active requests are paused. Both parties are notified. Details are settled in the Iteration 1B state machine. |
| Account suspended | Active requests are frozen. Admin reviews. |
| Account erased | Personal data deleted. Partnership record anonymized. |

## 10. Confirmed partnership

A partnership is confirmed when **both** the organizer and the sponsor mark the request as "agreed". Setuva does not process payment in Version 1. Payment and delivery are handled offline between the parties.

## 11. Launch geography

- Initial: Mumbai, Navi Mumbai.
- Then: wider Maharashtra.
- Currency: INR.
- Location is stored as structured fields so expansion needs no restructuring.

## 12. Decisions log

| # | Decision |
|---|---|
| 1 | Sponsors own, create, publish and manage packages. Organizers select them. |
| 2 | A published package is a catalog item, not a proposal. |
| 3 | Requests expire after 14 days without a sponsor response. An organizer revision resets the clock. |
| 4 | A new request is allowed after rejection, withdrawal or expiry. One active request per event and package. |
| 5 | Admin can verify, suspend and hide content. Admin cannot edit, create or negotiate requests. |
| 6 | On erasure, personal data is deleted and anonymized partnership records are kept. Legal check before launch. |
| 7 | 18 and older only. |
| 8 | In-app status plus email for key events. |
| 9 | English only at launch. Code is i18n-ready. |
| 10 | API p95: 300 ms reads, 500 ms writes. |

## 13. Assumptions, risks and open questions

### Assumptions
- Organizers and sponsors are verified manually by admin at first.
- Pricing is shown in INR and is indicative. It is not a binding offer.
- Email volume at launch is small.

### Risks
- 3D performance on low-end mobile devices.
- Low sponsor supply at launch (a marketplace cold-start problem).
- Legal requirements for data retention after erasure.
- Misuse or spam from fake accounts.

### Open questions (not blocking Iteration 1B)
1. Exact legal retention period for anonymized records.
2. Email provider and file storage provider.
3. Are negotiation messages limited in count or length?
4. Does an unpublished event pause or cancel active requests? (To be settled in the Iteration 1B state machine.)
5. Which verification documents will admins require?