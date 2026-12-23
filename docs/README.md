# Setuvo

Setuvo connects college event organisers with sponsors. It has three parts:

1. **Marketplace** — organisers request sponsors and sponsors discover events, negotiate offers, and sign a digital agreement.
2. **Transparency Log** — sponsors see live, aggregate metrics from the event (registrations, attendance, food).
3. **Event Tools** — registration, passes, scanners, food, and judging. Event tools are an add-on for organisers.

## Roles

- **Super Admin** (founder only) — approves organiser/sponsor role requests.
- **Participant** — default role after Google sign-in.
- **Organiser** — granted after super admin approval.
- **Sponsor** — granted after super admin approval.

## Stack (Stage 1)

- Next.js with TypeScript (App Router)
- Supabase: Postgres, Google auth, storage, row-level security
- Tailwind CSS, with design tokens defined once in one place

## Documentation

- [`product-spec.md`](docs/product-spec.md) — what the product does, the roles, the three areas, and the metric definitions
- [`skills.md`](docs/skills.md) — how to work in this codebase, step by step
- [`regulations.md`](docs/regulations.md) — legal and privacy rules that the code must follow
- [`security.md`](docs/security.md) — the threat model and the required controls
- [`design-system.md`](docs/design-system.md) — colours, type, and component rules
- [`iterations.md`](docs/iterations.md) — the build plan. Work one iteration at a time.

## Non-negotiable Rules

- **Privacy first** — Never store or log personal data in plain text. Mask emails and phone numbers in any output.
- **No secrets in client code** — Server-only keys stay on the server. Only public keys may reach the browser.
- **Access is enforced in the database** — Row-level security, checked again on the server. Hiding a button is never access control.
- **No passwords** — Sign-in is Google only.
- **No payment, email, SMS, WhatsApp, or push notification sending in stage 1** — Build the screens and data models. Leave a clearly marked adapter interface with no live keys.
- **Sponsors see aggregates only** — No participant names or emails ever reach a sponsor.
- **Original implementations** — Do not copy code, screens, or assets from any other product.
- **No external product references** — The product is Setuvo.
- **Ask before guessing** — On anything that touches personal data, money, or legal text.

## Getting Started

```bash
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) with your browser to see the result.

## Environment Variables

Copy `.env.example` to `.env.local` and fill in your Supabase credentials:

```
NEXT_PUBLIC_SUPABASE_URL=your-project-url
NEXT_PUBLIC_SUPABASE_ANON_KEY=your-anon-key
SUPABASE_SERVICE_ROLE_KEY=your-service-role-key
```