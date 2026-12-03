---
name: database-engineering
description: PostgreSQL schema design and SQLx database engineering for Setuva. Use when designing or changing tables, relationships, constraints, indexes, enums, migrations, seed data, queries, transactions, pagination or search, or when reviewing data integrity. Includes how the organizer-initiated sponsorship rule is represented in the data model.
---

# Database Engineering

Owns schema, migrations and query design. API behaviour is owned by `rust-backend`; access control policy by `security`; test requirements by `testing-qa`.

## Principles

- PostgreSQL is the source of truth. Let the database enforce integrity (constraints), not only application code.
- Migrations are the only way schema changes. Never edit the database by hand and never modify an already-applied migration; add a new one.
- Design the smallest schema that satisfies the current iteration. Do not invent tables or columns for features not specified.

## Migrations (SQLx)

- Sequentially named, one logical change per migration, with a clear descriptive name.
- Every migration must run cleanly on an empty database and on the current schema. Test both.
- Prefer safe, additive changes. For destructive or locking changes, state the risk and use a staged approach (add, backfill, switch, remove).
- Keep seed and demo data separate from migrations. Never seed real or production-like personal data.
- Keep SQLx compile-time query metadata in sync if the project uses offline mode, and commit it.

## Naming and types

- snake_case, plural table names, singular column names. Foreign keys named for what they reference (for example `organizer_id`).
- Primary keys: UUIDs unless the project has chosen otherwise. Use one strategy consistently.
- Timestamps: `created_at` and `updated_at` on every table, stored with time zone, in UTC.
- Money: integer minor units plus an explicit currency code. Never floating point.
- Use PostgreSQL enums or constrained text for closed sets, chosen consistently. Use constraints rather than free text for statuses.
- Text fields have deliberate length limits. Emails are stored normalized.

## Integrity

- Declare `NOT NULL` by default; allow null only with a reason.
- Foreign keys everywhere a relationship exists, with an explicit `ON DELETE` decision (restrict by default; cascade only for true ownership).
- `UNIQUE` constraints for natural uniqueness (for example one account per email). `CHECK` constraints for valid ranges and state combinations.
- Prefer soft deletion or archival for records with legal or audit value (requests, partnerships); hard delete only where truly appropriate, and document it.
- Keep an immutable history of request and negotiation events (who, what, when) rather than overwriting state.

## The organizer-initiated rule in the data model

- A sponsorship request references the organizer who created it, the event and package, and the target sponsor. The creator is always an organizer.
- Do not include any column, enum value or relationship representing a sponsor-initiated proposal or origin.
- Enforce with constraints where possible (valid foreign keys, event/package ownership consistency, restricted status set). The service layer enforces who may perform each transition.
- Avoid duplicate active requests for the same event, package and sponsor combination, if the iteration specifies it, with a partial unique index.

## Indexing and performance

- Index foreign keys and every column used in frequent filters, joins and ordering. Use composite and partial indexes where they fit the real query.
- Sponsor discovery (industry, audience, geography, budget) needs deliberate indexing; consider full-text search or trigram indexes when text search is specified. Justify each index; they cost writes.
- Verify important queries with `EXPLAIN` and report findings. Avoid N+1 patterns and unbounded result sets.
- List queries use stable, deterministic ordering and bounded pagination; prefer keyset pagination for large or fast-changing lists.

## Queries (SQLx)

- Parameterized queries only. Never build SQL by string concatenation of user input.
- Prefer compile-time checked queries. Select only the columns needed; no `SELECT *` in production queries.
- Use transactions for multi-step writes and state transitions. Use row-level locking or version checks where concurrent updates can conflict.
- Keep queries inside repositories; no SQL in handlers or services.

## Data protection

- Store only personal data that is needed. Mark sensitive columns in documentation.
- Passwords are stored only as strong hashes (see `security`). Never store secrets or raw tokens in plain text.
- Backups and restore are documented before production use. Use separate databases and least-privilege database roles per environment.

## Documentation

Keep a current schema overview (tables, relationships, state machine, key indexes) in project docs and update it with each migration.

## Definition of done (database)

Migrations apply cleanly from scratch and incrementally, constraints encode the rules, indexes are justified, queries are parameterized and tested, rollback or recovery approach is stated, and documentation is updated.
