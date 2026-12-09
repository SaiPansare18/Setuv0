# Setuva Integration Notes

Status: step 1 of 4 complete (data boundary with mock default).

## Rule
Screens import data only from `apps/web/lib/data`. Never from `mock`, never from `fetch` directly.

## Source flag
`NEXT_PUBLIC_DATA_SOURCE` in `apps/web/.env.local`:
- `mock` (default): demo data, in browser storage. Presentation-safe.
- `api`: real Rust API. Not implemented yet; currently falls back to mock.

## Files
- `lib/data/index.ts`: the single entry point screens use.
- `lib/data/mock/`: re-exports the demo implementation.
- `lib/data/api/`: empty until the API client exists.
- `lib/demo/`: types and the localStorage store used by the mock.

## Swap plan
1. Boundary and flag (done).
2. Build `lib/data/api/` with fetch to `/api/v1`.
3. Switch each domain to `api` as its endpoint goes live.
4. Generate types and client from OpenAPI, replacing hand-written types.

## Contract
Function names and return types match `docs/DEMO_CONTRACT.md`.
