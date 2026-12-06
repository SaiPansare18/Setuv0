# Setuva Development Roadmap

Version: 2.0
Status: Draft for approval. Order follows technical dependencies.

## Rules
- One batch at a time. Each batch ends with a commit and a short report.
- No batch starts without founder approval.
- Migrations are added in the batch that needs them.

## Phase 1: Foundation
| Step | Scope |
|---|---|
| 1 | Blueprint docs (PRD, database, API, architecture, security, workflow, design system, roadmap) |
| 2A | Monorepo, Next.js, Tailwind, shadcn base |
| 2B | Axum skeleton, Docker PostgreSQL, SQLx, migrations for locations, industries, event categories |
| 2C | Lint, format, tests, OpenAPI client generation, web-to-API connection |

## Phase 2: Public website
| Step | Scope |
|---|---|
| 3A | Design tokens, fonts, base components |
| 3B | Landing page layout and content, no 3D |
| 3C | 3D bridge, fallbacks, performance |
| 3D | Scroll motion, SEO, accessibility audit |
| 4 | Public pages, legal pages |

## Phase 3: Core platform
| Step | Scope |
|---|---|
| 5A | Backend auth: users, sessions, CSRF, rate limits |
| 5B | Frontend auth, role routing, account settings |
| 6A | Organizer profile and dashboard shell |
| 6B | Sponsor profile and dashboard shell |
| 6C | Verification submissions |
| 7A | Events CRUD and publishing |
| 7B | Event media uploads |
| 8 | Sponsor packages |
| 9 | Sponsor discovery |

## Phase 4: Sponsorship engine
| Step | Scope |
|---|---|
| 10 | Notifications, email, expiry job |
| 11A | Requests backend, state machine, organizer-only enforcement |
| 11B | Requests frontend |
| 12 | Sponsor responses |
| 13 | Negotiation |

## Phase 5: Administration and launch
| Step | Scope |
|---|---|
| 14A | Admin backend: verification, moderation, reports, audit log |
| 14B | Admin frontend |
| 15A | Security hardening and audit |
| 15B | End-to-end tests, demo seed data |
| 16 | Deployment |

## Post-launch
AI matching. Payments and analytics.

## Why this order
- Notifications and the expiry job come before requests, because requests depend on both.
- Packages come before discovery, because discovery shows packages.
- Verification arrives with profiles, so admin tooling later only adds review screens.
- Design system is built together with the landing page, not separately.
