# Setuva

A sponsorship discovery and partnership marketplace. Setuva (from Setu, a bridge) connects event organizers with sponsors.

## Core rule
Sponsorship requests are started by organizers only. Sponsors own and publish packages. Sponsors respond to requests but cannot create them.

## Stack
- Web: Next.js, React, TypeScript, Tailwind CSS, shadcn/ui, Three.js with React Three Fiber, GSAP, Framer Motion
- API: Rust, Axum, Tokio, SQLx
- Database: PostgreSQL
- Tests: Vitest, Playwright, Rust tests
- Tooling: pnpm, Docker

## Structure
- apps/web: Next.js frontend
- apps/api: Rust API and migrations
- docs: product and technical documents

## Setup
Prerequisites: Node 22, pnpm, Rust, Docker.

    git clone https://github.com/SaiPansare18/Setuv0.git
    cd Setuv0
    pnpm install
    docker compose up -d
    cd apps/api && cargo run
    pnpm --filter web dev

Application code arrives in Iteration 2. Until then this repository holds documentation only.

## Documents
PRD, DATABASE, API_SPEC, ARCHITECTURE, SECURITY, DESIGN_SYSTEM, WORKFLOW and DEVELOPMENT_ROADMAP are in docs.
