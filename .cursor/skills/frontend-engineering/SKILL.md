---
name: frontend-engineering
description: Frontend engineering standards for Setuva using Next.js, React, TypeScript, Tailwind, shadcn/ui and Radix. Use when building or modifying pages, components, layouts, forms, routing, data fetching, client state, loading/empty/error states, accessibility or responsive behaviour. For visual identity, 3D and animation, use 3d-web-design instead.
---

# Frontend Engineering

Applies to everything under the Next.js application. Visual identity, design tokens, 3D and animation are owned by `3d-web-design`. Security rules are owned by `security`. Test requirements are owned by `testing-qa`.

## When to use

Pages, routes, layouts, components, forms, API integration, client state, accessibility, responsive fixes, frontend performance.

## Structure

- Use the Next.js App Router. Follow the existing folder layout; do not reorganize without approval.
- Organize by feature (organizer area, sponsor area, public marketing, shared UI), with shared primitives in one common place.
- Default to **Server Components**. Add `"use client"` only for interactivity, browser APIs, or client-only libraries (3D, animation). Keep client boundaries small and low in the tree.
- Separate concerns: route files compose; feature components render; hooks hold client logic; an API layer wraps the generated client.
- Route groups and layouts reflect roles: public, organizer, sponsor. Role-based route protection is enforced on the server (see `security`); hiding a link is never protection.

## TypeScript

- Strict mode on. No `any` without a written reason. Avoid type assertions; prefer narrowing.
- API types come from the generated OpenAPI client. Never hand-copy backend types.
- Model UI states explicitly (loading, empty, error, success) with discriminated unions rather than loose booleans.
- Validate form input with a schema library and share the schema between the form and its submit handler. The backend remains the authority.

## Data fetching and state

- Fetch on the server where possible. Use client-side fetching only for interactive or frequently changing data.
- Centralize API access in one typed layer: base URL from environment, consistent error mapping, no scattered raw fetch calls.
- Handle every response class: success, validation error (field-level), unauthenticated, forbidden, not found, conflict, server error, network failure.
- Prefer URL state (search params) for filters, search and pagination so views are shareable and back-button safe.
- Do not introduce a global state library unless a concrete need is demonstrated. Prefer server state, URL state and local state.
- Never store tokens or sensitive data in localStorage or exposed client state (see `security`).

## Components

- Build on shadcn/ui and Radix primitives, then **adapt them to the Setuva design system**. Do not paste library examples unmodified.
- Before using a third-party component source (21st.dev, Magic UI, Aceternity, React Bits, Kokonut, Uiverse, v0), check license, dependencies, accessibility, responsiveness and fit. Customize it. Never assemble the interface from unrelated snippets.
- Search for an existing component before creating one. One component, one responsibility. Props are typed and minimal.
- Use Tailwind with the project's design tokens. No hardcoded colors, spacing or font values outside the tokens.

## Required UI states

Every data-driven view implements:
- **Loading**: skeleton or purposeful placeholder, no layout jump.
- **Empty**: explains what to do next.
- **Error**: clear message and a recovery action.
- **Success/confirmation** for mutations, with controls disabled while submitting to prevent double submission.

Forms: label every field, show inline errors tied to the field, preserve input on failure, support keyboard submission.

## Accessibility (required)

- Semantic HTML first; ARIA only to fill gaps. Use Radix for dialogs, menus, selects and similar widgets.
- Fully keyboard operable with a visible focus indicator. Logical focus order; manage focus on dialogs and route changes.
- Meet WCAG AA contrast. The burgundy/off-white palette must be verified, not assumed.
- Provide text alternatives for meaningful imagery. Decorative and 3D canvases are hidden from assistive tech, with a text equivalent for essential content.
- Respect `prefers-reduced-motion` everywhere.

## Responsive behaviour

- Design mobile-first. Verify at roughly 360, 768, 1024 and 1440 px widths.
- No horizontal scrolling, no clipped content, touch targets large enough for fingers.
- Complex tables and dashboards need a deliberate mobile layout, not just shrinking.

## Performance

- Use `next/image` and `next/font`. Set explicit image dimensions.
- Lazy-load heavy client code (3D, charts, editors) with dynamic imports; never block first paint on them.
- Avoid unnecessary re-renders and large client bundles. Check bundle impact before adding a dependency.
- Watch Core Web Vitals (LCP, CLS, INP) on key pages.

## Environment and config

- Only variables intentionally exposed to the browser use the public prefix. Never put secrets in public variables.
- Keep `.env.example` current.

## Definition of done (frontend)

Type check, lint, unit tests and production build pass; loading/empty/error states exist; keyboard and responsive checks done; no console errors; the UI follows the organizer-initiated flow (no sponsor-side "send request" controls).
