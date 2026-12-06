# Setuva Database Design

Version: 1.0 (Iteration 1B)
Status: Draft for founder and ChatGPT review
Database: PostgreSQL. Access: SQLx. Migrations: SQLx migrations in `apps/api/migrations/`.

---

## 1. Conventions

- Tables: snake_case, plural. Columns: snake_case, singular.
- Primary keys: UUID (`gen_random_uuid()`).
- Every table has `created_at` and `updated_at` (`timestamptz`, UTC).
- Money: integer paise (`bigint`) plus `currency` (`'INR'`). Never floats.
- Closed sets use PostgreSQL enums. Changing an enum is a migration.
- Emails are stored lowercase and are unique.
- Foreign keys everywhere. Default `ON DELETE RESTRICT`. Cascade only for true ownership (noted below).
- Records with legal or audit value (requests, history, audit log) are never hard-deleted. They are anonymized on erasure.

## 2. Enums

| Enum | Values |
|---|---|
| `user_role` | `organizer`, `sponsor`, `admin` |
| `account_status` | `active`, `suspended`, `erased` |
| `verification_status` | `unverified`, `pending`, `verified`, `rejected` |
| `event_status` | `draft`, `published`, `archived` |
| `package_status` | `draft`, `published`, `archived` |
| `moderation_status` | `visible`, `hidden`, `removed` |
| `request_status` | see section 5 |
| `request_event_type` | see section 6 |
| `report_status` | `open`, `reviewing`, `resolved`, `dismissed` |
| `organizer_type` | `college`, `university`, `student_committee`, `technical_organizer`, `cultural_organizer`, `independent` |
| `sponsor_type` | `brand`, `company`, `startup`, `local_business`, `regional_business` |

## 3. Entity overview

```
users 1──1 organizer_profiles 1──* events
users 1──1 sponsor_profiles   1──* packages
                                   │
organizer_profiles ──┐             │
events ──────────────┼──> sponsorship_requests <── packages
sponsor_profiles ────┘             │
                                   ├──* request_events      (immutable history)
                                   ├──* negotiation_messages
                                   └──* notifications (via user)

users ──* sessions
users ──* reports (as reporter)
users ──* audit_logs (as actor)
locations (state, city) referenced by profiles and events
```

## 4. Tables

### 4.1 `locations`
Structured location data so new regions need no restructuring.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| state | text NOT NULL | e.g. Maharashtra |
| city | text NOT NULL | e.g. Mumbai |
| is_active | boolean NOT NULL default true | enables regions gradually |
| created_at, updated_at | timestamptz | |

Constraint: `UNIQUE (state, city)`.

### 4.2 `users`

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| email | text NOT NULL | lowercase, `UNIQUE` |
| password_hash | text NOT NULL | Argon2id. Never returned by the API |
| role | user_role NOT NULL | set at registration, not changed by the user |
| status | account_status NOT NULL default 'active' | |
| age_confirmed_at | timestamptz NOT NULL | 18+ confirmation (FR-AUTH-03) |
| terms_accepted_at | timestamptz NOT NULL | consent record |
| erased_at | timestamptz NULL | set on erasure |
| created_at, updated_at | timestamptz | |

On erasure: email and name fields are replaced with anonymized values, `password_hash` is cleared and `status` becomes `erased`. The row stays so history keeps valid references.

Admin accounts are created by seed script only (FR-AUTH-06).

### 4.3 `sessions`

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| user_id | uuid FK users, ON DELETE CASCADE | ownership |
| token_hash | text NOT NULL UNIQUE | only the hash is stored |
| expires_at | timestamptz NOT NULL | |
| revoked_at | timestamptz NULL | |
| created_at | timestamptz | |

Index: `(user_id)`, `(expires_at)`.

### 4.4 `organizer_profiles`
One per organizer user.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| user_id | uuid FK users, UNIQUE | one profile per user |
| organization_name | text NOT NULL | length 2 to 150 |
| organizer_type | organizer_type NOT NULL | |
| location_id | uuid FK locations | |
| description | text NULL | length limit 2000 |
| contact_name | text NOT NULL | |
| contact_phone | text NULL | |
| website_url | text NULL | |
| verification_status | verification_status NOT NULL default 'unverified' | |
| moderation_status | moderation_status NOT NULL default 'visible' | |
| created_at, updated_at | timestamptz | |

Constraint: the linked user must have role `organizer`. Enforced in the service layer and by a trigger or composite check added in the migration.

### 4.5 `sponsor_profiles`
One per sponsor user.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| user_id | uuid FK users, UNIQUE | |
| business_name | text NOT NULL | 2 to 150 |
| sponsor_type | sponsor_type NOT NULL | |
| industry_id | uuid FK industries | |
| location_id | uuid FK locations | headquarters |
| description | text NULL | |
| target_audience | text NULL | |
| contact_name | text NOT NULL | |
| contact_phone | text NULL | |
| website_url | text NULL | |
| verification_status | verification_status NOT NULL default 'unverified' | |
| moderation_status | moderation_status NOT NULL default 'visible' | |
| created_at, updated_at | timestamptz | |

Linked user must have role `sponsor`.

### 4.6 `industries`
Lookup table, seeded.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| name | text NOT NULL UNIQUE | e.g. Food and Beverage, Education, Technology |
| created_at, updated_at | timestamptz | |

### 4.7 `sponsor_locations_of_interest`
Geographic focus of a sponsor (many to many).

| Column | Type | Notes |
|---|---|---|
| sponsor_profile_id | uuid FK sponsor_profiles ON DELETE CASCADE | |
| location_id | uuid FK locations | |

Primary key: `(sponsor_profile_id, location_id)`.

### 4.8 `event_categories`
Lookup table, seeded (e.g. Technical, Cultural, Sports, Business, Social).

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| name | text NOT NULL UNIQUE | |
| created_at, updated_at | timestamptz | |

### 4.9 `sponsor_interests`
Which event categories a sponsor is interested in (many to many).

| Column | Type | Notes |
|---|---|---|
| sponsor_profile_id | uuid FK sponsor_profiles ON DELETE CASCADE | |
| event_category_id | uuid FK event_categories | |

Primary key: `(sponsor_profile_id, event_category_id)`.

### 4.10 `events`
Owned by an organizer.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| organizer_profile_id | uuid FK organizer_profiles | owner |
| title | text NOT NULL | 3 to 200 |
| event_category_id | uuid FK event_categories | |
| description | text NOT NULL | |
| starts_at | timestamptz NOT NULL | |
| ends_at | timestamptz NOT NULL | |
| venue_name | text NULL | |
| location_id | uuid FK locations | |
| expected_attendance | integer NOT NULL | `CHECK > 0` |
| audience_description | text NULL | who attends |
| status | event_status NOT NULL default 'draft' | |
| moderation_status | moderation_status NOT NULL default 'visible' | |
| published_at | timestamptz NULL | |
| created_at, updated_at | timestamptz | |

Constraints:
- `CHECK (ends_at > starts_at)`
- `CHECK (status <> 'published' OR published_at IS NOT NULL)`

Constraint: `UNIQUE (id, organizer_profile_id)`. This lets requests use a composite foreign key proving the organizer owns the event.

Indexes: `(organizer_profile_id)`, `(status, starts_at)`, `(location_id)`, `(event_category_id)`.

### 4.11 `event_media`
Images and documents attached to events (FR-EVT-04). Storage provider is decided in the events iteration.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| event_id | uuid FK events ON DELETE CASCADE | true ownership |
| kind | text NOT NULL | `image` or `document`, via CHECK |
| storage_key | text NOT NULL | server-generated, never user-supplied |
| content_type | text NOT NULL | |
| size_bytes | bigint NOT NULL | CHECK > 0 |
| created_at, updated_at | timestamptz | |

### 4.12 `packages`
**Owned by a sponsor.** A catalog item, never a proposal.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| sponsor_profile_id | uuid FK sponsor_profiles | owner |
| name | text NOT NULL | 3 to 150 |
| tier | text NOT NULL | e.g. Title, Gold, Silver, Associate. Free text with length limit in V1 |
| description | text NULL | |
| min_amount_paise | bigint NOT NULL | CHECK >= 0 |
| max_amount_paise | bigint NOT NULL | CHECK >= min_amount_paise |
| currency | char(3) NOT NULL default 'INR' | CHECK = 'INR' in V1 |
| terms | text NULL | |
| status | package_status NOT NULL default 'draft' | |
| moderation_status | moderation_status NOT NULL default 'visible' | |
| published_at | timestamptz NULL | |
| created_at, updated_at | timestamptz | |

Constraint: `UNIQUE (id, sponsor_profile_id)`. This lets requests use a composite foreign key proving the sponsor owns the package.

Indexes: `(sponsor_profile_id)`, `(status)`.

There is deliberately no `created_by_organizer` or `initiator` column.

### 4.13 `package_deliverables`
What the sponsor offers or expects (e.g. logo placement, stall space, social mentions).

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| package_id | uuid FK packages ON DELETE CASCADE | |
| title | text NOT NULL | |
| description | text NULL | |
| sort_order | integer NOT NULL default 0 | |
| created_at, updated_at | timestamptz | |

### 4.14 `sponsorship_requests`
The core table. **Always created by an organizer.**

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| event_id | uuid FK events | |
| package_id | uuid FK packages | |
| organizer_profile_id | uuid FK organizer_profiles | the initiator, always an organizer |
| sponsor_profile_id | uuid FK sponsor_profiles | the recipient |
| status | request_status NOT NULL default 'submitted' | |
| message | text NOT NULL | personalized proposal, 20 to 4000 chars |
| proposed_amount_paise | bigint NULL | optional, CHECK >= 0 |
| currency | char(3) NOT NULL default 'INR' | |
| revision | integer NOT NULL default 1 | increments on each organizer revision |
| expires_at | timestamptz NULL | set on submit, reset on revision |
| organizer_agreed_at | timestamptz NULL | |
| sponsor_agreed_at | timestamptz NULL | |
| confirmed_at | timestamptz NULL | set when both agreed |
| closed_at | timestamptz NULL | |
| paused_from_status | request_status NULL | status before pause. NULL when not paused |
| paused_at | timestamptz NULL | when the current pause began |
| pause_reasons | text[] NOT NULL default '{}' | active reasons: event_unpublished, event_hidden, package_unavailable, organizer_suspended, sponsor_suspended |
| total_paused_seconds | integer NOT NULL default 0 | accumulated across pauses |
| row_version | integer NOT NULL default 1 | optimistic concurrency |
| created_at, updated_at | timestamptz | |

**How the organizer-initiated rule is enforced here:**
1. There is **no initiator or origin column** that could hold a sponsor. The initiator is `organizer_profile_id`, and the column name says it.
2. `organizer_profile_id` must own the event. A composite foreign key `(event_id, organizer_profile_id)` references `events (id, organizer_profile_id)`. This needs `UNIQUE (id, organizer_profile_id)` on `events`.
3. `sponsor_profile_id` must own the package. A composite foreign key `(package_id, sponsor_profile_id)` references `packages (id, sponsor_profile_id)`. This needs `UNIQUE (id, sponsor_profile_id)` on `packages`.
4. The service layer rejects any non-organizer caller before the insert. The database cannot know the caller's role, so this is the real gate, backed by tests.

Constraints:
- `CHECK (confirmed_at IS NULL OR (organizer_agreed_at IS NOT NULL AND sponsor_agreed_at IS NOT NULL))`
- `CHECK (status <> 'confirmed' OR confirmed_at IS NOT NULL)`
- `CHECK ((status = 'paused') = (paused_from_status IS NOT NULL))`
- `CHECK (status <> 'paused' OR cardinality(pause_reasons) > 0)`

**One active request per event and package** (FR-REQ-05), as a partial unique index:

```sql
CREATE UNIQUE INDEX one_active_request_per_event_package
ON sponsorship_requests (event_id, package_id)
WHERE status IN ('submitted','changes_requested','revised','negotiating','accepted','paused');
```

Other indexes: `(organizer_profile_id, status)`, `(sponsor_profile_id, status)`, `(expires_at) WHERE status IN ('submitted','revised')`.

### 4.15 `request_events`
Immutable history of everything that happens to a request (FR-REQ-09). Rows are insert-only.

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| request_id | uuid FK sponsorship_requests | |
| event_type | request_event_type NOT NULL | see section 6 |
| actor_user_id | uuid NULL FK users | NULL for system actions such as expiry |
| actor_role | text NOT NULL | `organizer`, `sponsor` or `system` |
| from_status | request_status NULL | |
| to_status | request_status NULL | |
| note | text NULL | reason given for reject or changes |
| created_at | timestamptz NOT NULL | |

No `updated_at`: rows never change. Enforce with a trigger that blocks UPDATE and DELETE.

### 4.16 `negotiation_messages`
Messages between the two parties on one request (FR-NEG-05).

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| request_id | uuid FK sponsorship_requests | |
| sender_user_id | uuid FK users | must be one of the two parties |
| body | text NOT NULL | 1 to 2000 chars |
| created_at | timestamptz NOT NULL | |

Either party may post while the request is `submitted`, `changes_requested`, `revised`, `negotiating` or `accepted`. Posting a message never changes status. Insert-only. A message never changes a package. Package modification asks are plain text here, and an agreed change applies to this request only.

### 4.17 `notifications`

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| user_id | uuid FK users ON DELETE CASCADE | recipient |
| kind | text NOT NULL | e.g. `request_received` |
| request_id | uuid NULL FK sponsorship_requests | |
| title | text NOT NULL | |
| read_at | timestamptz NULL | |
| emailed_at | timestamptz NULL | |
| created_at | timestamptz | |

Index: `(user_id, read_at, created_at DESC)`.

### 4.18 `reports`
User reports on content (FR-ADM-04).

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| reporter_user_id | uuid FK users | |
| target_type | text NOT NULL | `event`, `package`, `organizer_profile`, `sponsor_profile`, `request`; via CHECK |
| target_id | uuid NOT NULL | checked in the service layer |
| reason | text NOT NULL | |
| status | report_status NOT NULL default 'open' | |
| resolved_by_user_id | uuid NULL FK users | |
| resolution_note | text NULL | |
| created_at, updated_at | timestamptz | |

### 4.19 `verification_submissions`
What a profile submits for admin review (documents decided later).

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| user_id | uuid FK users | |
| status | verification_status NOT NULL default 'pending' | |
| notes | text NULL | submitter's information |
| reviewed_by_user_id | uuid NULL FK users | admin |
| review_note | text NULL | |
| created_at, updated_at | timestamptz | |

### 4.20 `audit_logs`
Insert-only record of admin and sensitive actions (FR-ADM-05).

| Column | Type | Notes |
|---|---|---|
| id | uuid PK | |
| actor_user_id | uuid NULL FK users | |
| action | text NOT NULL | e.g. `user.suspend`, `event.hide` |
| target_type | text NOT NULL | |
| target_id | uuid NULL | |
| metadata | jsonb NOT NULL default '{}' | never contains secrets or raw personal data |
| created_at | timestamptz NOT NULL | |

Insert-only, same trigger approach as `request_events`.

## 5. Request state machine

### Statuses (`request_status`)

| Status | Meaning |
|---|---|
| `submitted` | Organizer sent it. Waiting for the sponsor. |
| `changes_requested` | Sponsor asked the organizer to modify the request. |
| `revised` | Organizer resubmitted after changes. Waiting for the sponsor again. |
| `negotiating` | Both sides are discussing terms. |
| `accepted` | Sponsor accepted. Waiting for both to mark agreed. |
| `confirmed` | Both marked agreed. **Terminal.** The partnership is confirmed. |
| `rejected` | Sponsor rejected. **Terminal.** |
| `withdrawn` | Organizer withdrew. **Terminal.** |
| `expired` | No sponsor response within 14 days. **Terminal.** |
| `paused` | Event unpublished, or an account suspended. Frozen until resolved. |

A draft status is deliberately omitted: a request exists only once the organizer submits it. The organizer composes it in the UI and the first database write is `submitted`.

### Active statuses
`submitted`, `changes_requested`, `revised`, `negotiating`, `accepted`, `paused`. Only one active request per event and package (partial index above).

### Allowed transitions

| From | To | Actor | Condition |
|---|---|---|---|
| (new) | `submitted` | organizer | Organizer owns a published event. Package is published, belongs to the target sponsor and both profiles are active. No active request exists for the pair. |
| `submitted` | `accepted` | sponsor | |
| `submitted` | `rejected` | sponsor | Reason required |
| `submitted` | `changes_requested` | sponsor | Note required |
| `submitted` | `negotiating` | sponsor | Opens discussion without deciding |
| `submitted` | `withdrawn` | organizer | |
| `submitted` | `expired` | system | `expires_at` passed |
| `changes_requested` | `revised` | organizer | `revision` +1, `expires_at` reset |
| `changes_requested` | `withdrawn` | organizer | |
| `changes_requested` | `expired` | system | `expires_at` passed |
| `revised` | `accepted` | sponsor | |
| `revised` | `rejected` | sponsor | Reason required |
| `revised` | `changes_requested` | sponsor | Note required |
| `revised` | `negotiating` | sponsor | |
| `revised` | `withdrawn` | organizer | |
| `revised` | `expired` | system | |
| `negotiating` | `accepted` | sponsor | |
| `negotiating` | `rejected` | sponsor | Reason required |
| `negotiating` | `changes_requested` | sponsor | Note required |
| `negotiating` | `withdrawn` | organizer | |
| `accepted` | `confirmed` | system | When both `organizer_agreed_at` and `sponsor_agreed_at` are set |
| `accepted` | `withdrawn` | organizer | Before confirmation only |
| `accepted` | `negotiating` | organizer or sponsor | Reopens terms before confirmation |
| `changes_requested` | `negotiating` | organizer | Organizer wants discussion before revising |
| `revised` | `negotiating` | organizer | Organizer wants discussion |
| active status | `paused` | system | Event unpublished, or either account suspended |
| `paused` | previous status | system | Condition cleared. `expires_at` extended by the paused duration |
| `paused` | `withdrawn` | organizer | |

Everything else is illegal and returns HTTP 409.

### Agreement marks
- Marking "agreed" is an action, not a status change. It sets `organizer_agreed_at` or `sponsor_agreed_at`. It is allowed only while the status is `accepted`.
- Either side can mark first. When both are set, the service moves the request to `confirmed` in the same transaction.
- If terms are reopened (`accepted` to `negotiating`), both agreed marks are cleared.

### Expiry
- Sponsor response deadline: 14 days from `submitted` or `revised`.
- Organizer revision deadline: 14 days from `changes_requested`. If the organizer does not revise, the request expires.
- `negotiating` and `accepted` do not auto-expire in Version 1. Open question: add an inactivity expiry later.
- Paused requests never expire. On resume, `expires_at` is extended by the time spent paused, and `total_paused_seconds` is updated.
- A scheduled job moves overdue requests to `expired` and records a system event. The status check happens in the same transaction, so a request that was just answered cannot expire.

### Pause and resume
- Pause is triggered by: event unpublished or hidden, package archived or hidden, organizer suspended, sponsor suspended.
- On the first reason, the service stores `paused_from_status` and `paused_at`, sets status `paused`, and adds the reason to `pause_reasons`.
- Further overlapping reasons are only added to `pause_reasons`. Nothing else changes.
- When a condition clears, its reason is removed. Only when `pause_reasons` is empty does the request resume to `paused_from_status`.
- Withdrawal is allowed while paused and clears the pause fields.
- Each pause, reason change and resume writes a history row.

### Concurrency
Every transition runs in a transaction that locks the request row (`SELECT ... FOR UPDATE`) or checks `row_version`. Two simultaneous actions cannot both succeed.

### Allowed actors summary

| Actor | Can do |
|---|---|
| Organizer (owner) | Create, revise, withdraw, open negotiation (from changes_requested or revised), post messages, mark agreed, reopen terms |
| Sponsor (recipient) | Accept, reject, request changes, open negotiation, post messages, mark agreed, reopen terms |
| Admin | Read only. Can cause `paused` indirectly by hiding an event or suspending an account |
| System | Expire, pause, resume, confirm |

## 6. Request history event types (`request_event_type`)

`created`, `revised`, `changes_requested`, `accepted`, `rejected`, `withdrawn`, `negotiation_started`, `terms_reopened`, `organizer_agreed`, `sponsor_agreed`, `confirmed`, `paused`, `resumed`, `expired`.

Every status change writes one history row in the same transaction.

## 7. Package and event interactions

- Archiving or hiding a package: existing requests continue. New requests are blocked (the creation check requires `status = 'published'` and `moderation_status = 'visible'`).
- Unpublishing or hiding an event: active requests move to `paused`.
- Suspending a user: that user's active requests move to `paused`.
- Negotiating a package change: recorded as messages. The package row never changes because of a request.

## 8. Discovery indexes

For sponsor discovery (FR-DISC-02):
- `sponsor_profiles (industry_id)`, `(location_id)`, `(verification_status)`.
- `packages (sponsor_profile_id, status)` plus `(min_amount_paise, max_amount_paise)` for budget filters.
- Name search: trigram index (`pg_trgm`) on `business_name`, added in the discovery iteration if needed.
- Lists use keyset pagination ordered by `(created_at, id)`.

Visibility rule: a discovery query returns only rows with `moderation_status = 'visible'`, an `active` owner and (for packages and events) `status = 'published'`.

## 9. Erasure and retention (FR-LEG-02)

On erasure:
1. Set `users.status = 'erased'`, `erased_at`, replace email with a unique placeholder, clear `password_hash`, revoke sessions.
2. Replace profile names, contact fields and descriptions with anonymized values.
3. Delete notifications and event media storage files.
4. Keep `sponsorship_requests`, `request_events`, `negotiation_messages` and `audit_logs`, with personal fields anonymized (message and body text for the erased party is replaced by a placeholder).
5. Active requests involving the user are withdrawn or closed by the system first.

Retention period for anonymized records is an open legal question (see PRD). Legal review is required before launch.

## 10. Seed data (kept separate from migrations)

- `locations`: Mumbai, Navi Mumbai, Thane, Pune and other major Maharashtra cities (`is_active` true for Mumbai and Navi Mumbai only at launch).
- `industries` and `event_categories`: starter lists.
- One admin user via a seed script that reads credentials from environment variables.
- Demo data (fake organizers, sponsors, events, packages) lives in a separate dev-only seed and is never loaded in production.

## 11. Migration plan

Migrations are added in the step that needs them (see docs/DEVELOPMENT_ROADMAP.md).

| Step | Tables |
|---|---|
| 2B | Extensions, `locations`, `industries`, `event_categories` |
| 5A | `users`, `sessions` |
| 6A, 6B | `organizer_profiles`, `sponsor_profiles`, `sponsor_locations_of_interest`, `sponsor_interests` |
| 6C | `verification_submissions` |
| 7A, 7B | `events` (with `UNIQUE (id, organizer_profile_id)`), `event_media` |
| 8 | `packages` (with `UNIQUE (id, sponsor_profile_id)`), `package_deliverables` |
| 10 | `notifications` |
| 11A | `sponsorship_requests`, `request_events` |
| 13 | `negotiation_messages` |
| 14A | `reports`, `audit_logs` |

If a later step needs a change to an earlier table, it adds a new migration. Applied migrations are never edited.

## 12. Open questions

1. Final tier vocabulary for packages (free text in V1, maybe an enum later).
2. Retention period for anonymized records (legal).
3. Whether `proposed_amount_paise` must fall within the package's min and max, or may fall outside to open negotiation. Default: allowed outside, shown as a flag.
4. Verification documents required from users.