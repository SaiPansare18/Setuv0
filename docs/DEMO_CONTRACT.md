# Setuva Demo Contract

Status: v1, document only. Scope: the organizer-to-sponsor flow for the presentation.
Out of scope for now: auth, profiles, verification, admin, notifications, payments.

## Principles
- Organizers start every request. Sponsors respond to requests but never create one.
- Sponsors own packages. Organizers select them, never edit them.
- Money is integer paise plus currency (INR). Shown in rupees in the UI only.
- IDs are strings in the contract (UUIDs in the real API).
- Dates are ISO 8601 in UTC.

## Entities

### Event (owned by an organizer)
| Field | Type | Notes |
|---|---|---|
| id | string | |
| title | string | 3 to 200 chars |
| category | string | e.g. Technical, Cultural |
| startsAt | string (ISO) | |
| endsAt | string (ISO) | after startsAt |
| city | string | e.g. Mumbai |
| expectedAttendance | number | greater than 0 |
| status | "draft" \| "published" \| "archived" | |

### Sponsor (owns packages)
| Field | Type | Notes |
|---|---|---|
| id | string | |
| businessName | string | |
| industry | string | e.g. Food and Beverage |
| city | string | |
| verified | boolean | |

### Package (owned by a sponsor)
| Field | Type | Notes |
|---|---|---|
| id | string | |
| sponsorId | string | must reference a Sponsor |
| name | string | |
| tier | string | e.g. Title, Gold, Silver |
| minAmountPaise | number | integer, 0 or more |
| maxAmountPaise | number | integer, at least minAmountPaise |
| currency | "INR" | fixed in V1 |
| deliverables | string[] | |
| status | "draft" \| "published" \| "archived" | only published is shown to organizers |

### Request (created by an organizer)
| Field | Type | Notes |
|---|---|---|
| id | string | |
| eventId | string | organizer must own the event |
| packageId | string | package must be published |
| sponsorId | string | must match the package's sponsor |
| organizerId | string | the initiator, always an organizer |
| message | string | 20 to 4000 chars |
| status | RequestStatus | see below |
| history | HistoryEntry[] | append-only |
| expiresAt | string (ISO) | 14 days from submit or revision |

Note: there is no field that marks a request as sponsor-initiated.

### HistoryEntry
| Field | Type | Notes |
|---|---|---|
| at | string (ISO) | |
| actor | "organizer" \| "sponsor" \| "system" | |
| event | string | e.g. submitted, accepted, rejected |
| note | string \| null | required for reject and change requests |

## Request statuses (demo subset)
submitted, changes_requested, revised, accepted, rejected, confirmed.

Allowed transitions for the demo:
| From | To | Actor |
|---|---|---|
| (new) | submitted | organizer |
| submitted | accepted | sponsor |
| submitted | rejected | sponsor (note required) |
| submitted | changes_requested | sponsor (note required) |
| changes_requested | revised | organizer |
| revised | accepted | sponsor |
| revised | rejected | sponsor (note required) |
| accepted | confirmed | both sides mark agreed |

Any other transition is illegal and must be rejected.

## Endpoints (planned, for the real API)
| Method | Path | Who | Returns |
|---|---|---|---|
| GET | /api/v1/events/mine | organizer | Event[] |
| GET | /api/v1/sponsors | organizer | Sponsor[] |
| GET | /api/v1/sponsors/{id}/packages | organizer | Package[] (published only) |
| POST | /api/v1/requests | organizer | Request (201) |
| GET | /api/v1/requests/received | sponsor | Request[] |
| POST | /api/v1/requests/{id}/accept | sponsor | Request |
| POST | /api/v1/requests/{id}/reject | sponsor | Request |
| POST | /api/v1/requests/{id}/request-changes | sponsor | Request |

There is deliberately no endpoint for a sponsor to create a request.

## Errors
Illegal transition: 409. Wrong actor: 403. Not found or not owned: 404.

## Mock module rule
The frontend reads all demo data through one typed module, `apps/web/lib/demo/`. Each function there has the same name and return type as its endpoint above. Swapping mock for real calls later must not change any screen.

## Demo screens (next batch)
1. Organizer: pick an event, browse sponsors, open a package, write a message, submit.
2. Sponsor: see the received request, accept, reject or ask for changes.
3. Both: a status timeline built from the history.
