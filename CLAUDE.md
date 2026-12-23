CLAUDE.md: Setuvo platform website
Read this file first, every session. It is the entry point. The other documents are referenced below and are part of the project.

What this project is
Setuvo connects college event organisers with sponsors. It has three parts:

1. A marketplace where organisers request sponsors and sponsors discover events, negotiate offers, and sign a digital agreement.
2. A transparency log that shows sponsors live, aggregate metrics from the event (registrations, attendance, food).
3. An event tools area for organisers, staff, and participants: registration, passes, scanners, food, and judging. Event tools are an add-on for organisers.

The founder is the only super admin. Everyone else signs in with Google and starts as a participant. Organiser and sponsor roles are granted only after the super admin approves a request.

Documents to read, in this order

1. `docs/README.md`: folder map and how the documents fit together.
2. `docs/product-spec.md`: what the product does, the roles, the three areas, and the metric definitions.
3. `docs/skills.md`: how to work in this codebase, step by step.
4. `docs/regulations.md`: legal and privacy rules that the code must follow.
5. `docs/security.md`: the threat model and the required controls.
6. `docs/design-system.md`: colours, type, and component rules.
7. `docs/iterations.md`: the build plan. Work one iteration at a time.

Non-negotiable rules

* Privacy first. Never store or log personal data in plain text. Mask emails and phone numbers in any output. Read `docs/regulations.md` before touching personal data.
* No secrets in client code. Server-only keys stay on the server. Only public keys may reach the browser.
* Access is enforced in the database through row-level security, and checked again on the server. Hiding a button is never access control.
* No passwords. Sign-in is Google only.
* No payment, email, SMS, WhatsApp, or push notification sending in stage 1. Build the screens and data models. Leave a clearly marked adapter interface with no live keys.
* Sponsors see aggregates only. No participant names or emails ever reach a sponsor.
* Do not copy code, screens, or assets from any other product. Write original implementations. Inspiration is for behaviour only.
* Do not name or reference other products in code, comments, or copy. The product is Setuvo.
* Ask before guessing on anything that touches personal data, money, or legal text.

Stack (fixed for stage 1)

* Next.js with TypeScript (App Router)
* Supabase: Postgres, Google auth, storage, row-level security
* Tailwind CSS, with design tokens defined once in one place

When you finish a task
Report what was built, what was deliberately left out, how to run the checks, and any open questions. Keep the report short and specific.