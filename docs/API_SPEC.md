# Setuva API Specification (outline)

Version: 1.0 (Iteration 1C)
Status: Draft. The OpenAPI file generated from the Rust code becomes the real contract. This is the plan it follows.

## 1. Conventions

- Base path: `/api/v1`. JSON only.
- Auth: httpOnly session cookie. State-changing requests also need a CSRF token header.
- Roles: public, organizer, sponsor, admin. Role comes from the session, never from the request body.
- Deny by default. Ownership is checked on every record. Use 404 instead of 403 when existence would leak.
- Status codes: 200, 201, 204, 400/422 validation, 401, 403, 404, 409 conflict or illegal transition, 429 rate limit.
- Lists: keyset pagination (`?limit=20&cursor=...`), max limit 50, stable ordering.
- Money: integer paise plus `currency`.
- Error body example:

    { "code": "request_illegal_transition",
      "message": "Human readable text",
      "fields": [{ "field": "note", "message": "Required" }],
      "request_id": "uuid" }

## 2. Endpoints

### Health
| Method | Path | Who |
|---|---|---|
| GET | /health | public |
| GET | /ready | public |

### Auth (module: auth)
| Method | Path | Who | Purpose |
|---|---|---|---|
| POST | /auth/register | public | Register as organizer or sponsor. Needs age and terms confirmation |
| POST | /auth/login | public | Start session |
| POST | /auth/logout | any signed in | End session |
| GET | /auth/me | any signed in | Current user and role |
| POST | /auth/change-password | any signed in | |
| DELETE | /auth/account | any signed in | Erasure request |

### Reference data (module: users)
| Method | Path | Who |
|---|---|---|
| GET | /locations | any signed in |
| GET | /industries | any signed in |
| GET | /event-categories | any signed in |

### Profiles (modules: organizers, sponsors)
| Method | Path | Who | Purpose |
|---|---|---|---|
| GET, PUT | /organizers/me | organizer | Own profile |
| GET, PUT | /sponsors/me | sponsor | Own profile |
| POST | /verification-submissions | organizer, sponsor | Ask for verification |
| GET | /sponsors | organizer | Discovery list with filters |
| GET | /sponsors/{id} | organizer | Sponsor detail with published packages |
| GET | /organizers/{id} | sponsor | Organizer detail. Only visible when they have a published event |

### Events (module: events)
| Method | Path | Who | Purpose |
|---|---|---|---|
| POST | /events | organizer | Create draft |
| GET | /events/mine | organizer | Own events |
| GET, PUT | /events/{id} | organizer (owner) | Read and edit own |
| POST | /events/{id}/publish | organizer (owner) | |
| POST | /events/{id}/unpublish | organizer (owner) | Pauses active requests |
| POST | /events/{id}/archive | organizer (owner) | |
| POST, DELETE | /events/{id}/media | organizer (owner) | Storage decided in Iteration 7 |
| GET | /events | sponsor | Browse published events. Read only |
| GET | /events/{id}/public | sponsor, organizer | Published event detail |

### Packages (module: packages)
| Method | Path | Who | Purpose |
|---|---|---|---|
| POST | /packages | sponsor | Create draft |
| GET | /packages/mine | sponsor | Own packages |
| GET | /packages/{id} | sponsor (owner), organizer (published only) | |
| PUT | /packages/{id} | sponsor (owner) | Edit own |
| POST | /packages/{id}/publish | sponsor (owner) | |
| POST | /packages/{id}/archive | sponsor (owner) | |

There is no organizer endpoint that creates or edits a package.

### Requests (module: requests)
| Method | Path | Who | Purpose |
|---|---|---|---|
| POST | /requests | organizer only | Create and submit. Body: event_id, package_id, message, optional proposed_amount_paise |
| GET | /requests | organizer, sponsor | Own list. Organizer sees sent, sponsor sees received |
| GET | /requests/{id} | the two parties, admin (read) | Detail and history |
| POST | /requests/{id}/revise | organizer (owner) | After changes requested |
| POST | /requests/{id}/withdraw | organizer (owner) | |
| POST | /requests/{id}/accept | sponsor (recipient) | |
| POST | /requests/{id}/reject | sponsor (recipient) | Reason required |
| POST | /requests/{id}/request-changes | sponsor (recipient) | Note required |
| POST | /requests/{id}/negotiate | either party | Opens negotiation. Sponsor from submitted, revised, changes_requested. Organizer from changes_requested, revised |
| POST | /requests/{id}/reopen-terms | either party | Only from accepted |
| POST | /requests/{id}/agree | either party | Only from accepted |

Required negative rule: a sponsor calling POST /requests gets 403. No other sponsor endpoint creates a request.

### Negotiation (module: negotiation)
| Method | Path | Who |
|---|---|---|
| GET | /requests/{id}/messages | the two parties |
| POST | /requests/{id}/messages | the two parties, while status is submitted, changes_requested, revised, negotiating or accepted. Posting never changes status |

### Notifications (module: notifications)
| Method | Path | Who |
|---|---|---|
| GET | /notifications | any signed in |
| POST | /notifications/{id}/read | owner |
| POST | /notifications/read-all | owner |

### Reports (module: admin)
| Method | Path | Who |
|---|---|---|
| POST | /reports | any signed in |

### Admin (module: admin)
| Method | Path | Who |
|---|---|---|
| GET | /admin/overview | admin |
| GET | /admin/verifications | admin |
| POST | /admin/verifications/{id}/approve or /reject | admin |
| POST | /admin/users/{id}/suspend or /reinstate | admin |
| POST | /admin/events/{id}/hide, /packages/{id}/hide, and similar | admin |
| GET | /admin/reports | admin |
| POST | /admin/reports/{id}/resolve or /dismiss | admin |
| GET | /admin/audit-logs | admin |
| GET | /admin/requests, /admin/requests/{id} | admin, read only |

Admin has no write endpoint on requests or messages.

## 3. Discovery filters (GET /sponsors)

q (name), industry_id, location_id, min_budget_paise, max_budget_paise, event_category_id, verified_only. Returns only visible, active, published data.

## 4. Open questions

1. Rate limit numbers per endpoint group (set in Iteration 5).
2. Whether sponsors see a short organizer summary inside a request only, or also a public organizer page.
