# product-spec.md: What Setuvo does

## Summary

Setuvo connects college event organisers with sponsors. Sponsors see verified, aggregate proof of how an event performed. Organisers get an event-operations tool as an add-on.

## Roles

| Role | How it is granted | What they can do |
|---|---|---|
| Participant | Automatic on first Google sign-in | Register for events, see their own pass, and see announcements and Q&A for events they joined |
| Organiser | Super admin approves a request | Create events, edit and publish registration forms, assign staff, request sponsors (5 requests on the free plan), negotiate, sign, and view their own event data |
| Sponsor | Super admin approves a request | Discover events, propose sponsorship, negotiate, sign, and view aggregate metrics for their deals |
| Staff (scanner, coordinator, manager, admin) | Assigned by an organiser to a Google email, for one event | Scanner screens for attendance and food, and limited operations as assigned |
| Super admin | Founder only | Approve and revoke roles, monitor health, handle disputes, and run logged lookups |

A person can hold more than one role, requested and approved separately. A participant role is always present.

## The three areas

1. **Super Admin.** Platform health, the request queue, flagged deals, and logged lookups. Shows aggregates by default. Every personal-data view requires a reason and is logged.
2. **Marketplace.** Sponsor listings, event discovery, requests, offers, counter-offers, comments, signing, and the sponsor transparency view. Visible to organisers and sponsors.
3. **Event Tools.** Event creation, registration form editor and publish, passes, scanners, food, submissions, judging (later), announcements (later), and staff assignment. Visible to organisers, staff, and participants, each with their own view.

Area 2 reads only published aggregate snapshots from area 3. It never reads personal records directly.

## Navigation and locked areas

- Navigation shows the Marketplace and Organiser entries to everyone.
- A user without the role sees them locked. Clicking shows a message explaining how to request access. The message reveals no area content.
- Direct access to a locked route is refused on the server and logged.

## Event lifecycle

Stages: draft, published, active, completed, archived.

- **Draft:** visible only to the organiser. Registration link returns nothing.
- **Published:** participants can see the event and register. The form is frozen as a version. Later edits create a new draft version.
- **Active:** check-in and food scanning run during the event.
- **Completed:** the organiser or platform marks completion. This starts the 45-day retention clock.
- **Archived:** the event is read-only, and personal data is deleted after 45 days.

## Registration

- Participants register through a published form version.
- A registration is an individual or a team of up to six members (the limit can vary by event type).
- Each registration has one pass, with one QR code.
- The organiser approves or rejects pending registrations. Only approved registrations get a pass.
- Registration fees are not collected in stage 1. A "payment gateway coming soon" card is shown in the editor. No fee value is stored.

## Attendance

- The attendance scanner shows the registration's member names, never emails.
- Each member has a checkbox. The scanner ticks those present and confirms the team.
- On confirm, unticked members are recorded as absent.
- Each confirmation records the scanner's identity and time.
- Scans queue offline on the device and sync later. Each scan has a unique identifier, so replays are harmless.

## Food

- The food scanner works like the attendance scanner, against a meal session.
- Each person can be served once per session, offline or online.
- Inventory records supplied and distributed units for in-kind sponsors, with units per person.

## Metrics for sponsors

Three mandatory metrics, shown in every deal:

| Metric | Definition |
|---|---|
| Registered | Count of approved registrations. Pending and rejected are excluded. |
| Attended | Count of individual member check-ins. Team totals are calculated from member rows. |
| Food received | Count of unique people served at least once across all meal sessions. |

For in-kind food deals, the sponsor also sees units distributed, units supplied, and units per person.

Optional metrics, which an organiser may hide: Submissions and Winners. A hidden metric shows the label "Hidden by organiser".

If an event had no food or no submissions, the metric shows "Not applicable", never zero.

Self-reported figures (organiser not using event tools) carry the label "Self-reported by organiser, not verified by the platform".

Sponsors see aggregates only. They never see names, emails, or any participant-level data.

## Deals

1. An organiser requests a sponsor, or a sponsor proposes sponsorship for an event.
2. Both sides make structured offers and counter-offers, with comments. Only an accepted offer changes the agreed terms.
3. Both sides sign a digital agreement. The template is chosen by event type and sponsor type.
4. Changing an agreed term after signing requires a new signature on a new template version.
5. The agreement states the deal amount and the platform fee. No money moves through the platform in stage 1. Sponsor and college pay each other directly.

## Refunds, cancellations, and disputes

- Refund and cancellation terms are written in the signed agreement, not in the product.
- Disputes: the founder decides in stage 1. The response deadline is an open item.

## Data retention (summary)

- Personal data is deleted 45 days after the event is completed.
- Financial records, invoices, and signed agreements are kept for the period the tax and legal rules require.
- Aggregate metric snapshots are kept until the organiser deletes the event, or for the term of a signed agreement if longer (to confirm).
- Verification documents are deleted automatically after decision (default 30 days; to confirm).
- The receipt is produced before deletion. It contains no personal data.

Full detail is in `docs/regulations.md`.

## Explicitly out of scope for stage 1

- Payment gateway and fee collection.
- Email, SMS, WhatsApp, and push notifications.
- Payment escrow, invoicing, and tax deduction flows.
- The full judging module, unless the first pilot needs it.
- Mobile apps. The web app is responsive.
- Languages other than English.

## Open questions

- Platform fee amount, and the first two agreement templates.
- Verification document retention (default 30 days).
- Validity window for the rotating QR code.
- Team size limits by event type.
- Participant under-18 consent flow.
- What happens to registrations and metrics when an event is cancelled or postponed.
- Dispute decision-maker and response deadline.
- Limits on premium plans, and what an organiser sees at the cap.
- Accessibility standard the front end meets.
- Deck generator contents and template ownership.