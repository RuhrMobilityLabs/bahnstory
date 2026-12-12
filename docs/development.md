# Development

## Requirements

- Rust (stable, edition 2024; tested with 1.100)
- Node.js 24 + npm
- Optional: Docker or Podman with Compose for the full stack

## Run locally

```bash
# 1. Backend (API on :8080, also serves frontend/dist if built)
cd backend
BAHNSTORY_OPERATOR_NAME="Dev" BAHNSTORY_OPERATOR_EMAIL="dev@example.org" cargo run

# 2. Frontend with hot reload on http://localhost:5173 (proxies /api to :8080)
cd frontend
npm install
npm run dev
```

The database is created at `backend/data/bahnstory.db`. Delete the file to start over.

Full stack with Traefik: `docker compose -f compose.local.yaml up --build` → http://localhost:8080.

If port 8080 is taken (e.g. by the Compose stack), start the backend with
`BAHNSTORY_BIND=127.0.0.1:8081` and the frontend with
`BAHNSTORY_API=http://127.0.0.1:8081 npm run dev`.

## Tests and checks

```bash
cd backend
cargo test            # unit tests + API integration tests (temporary SQLite files)
cargo clippy --all-targets

cd frontend
npm test              # vitest: calculations, formatting, SHA-256, proof of work
npm run typecheck
npm run build
npm run e2e           # Playwright: builds frontend + backend, starts a temporary server
```

The E2E tests (`frontend/e2e/`) need the Chromium build of `@playwright/test`
(`npx playwright install chromium` once). `e2e/server.mjs` starts the backend on port
8099 with a temporary database, the lowest captcha difficulty and
`BAHNSTORY_RATE_LIMIT_SCALE=1000`. Projects: `mobile` (390×844), `small` (320×640),
`desktop`. Set `E2E_SKIP_BUILD=1` to reuse existing builds.

Set `BAHNSTORY_TEST_PDF=/tmp/report.pdf` when running `cargo test pdf_report` to look at
the rendered test report.

`backend/src/calc.rs` and `frontend/src/lib/calc.test.ts` share the same case tables
(main connection and details) – change both together. `sha256.test.ts` checks the JS SHA-256 against `node:crypto`.

## Conventions

- Code, API values, comments and docs in English; UI text only in
  `frontend/src/i18n/de.ts` and `en.ts` (same shape, checked by TypeScript). Exceptions:
  imprint and privacy notice (German only) and the info page (both languages in
  `TextPages.tsx`).
- German wording: "Story/Storys" for entries, "melden" only for creating a problem story,
  "beanstanden" for flagging.
- Requirement IDs (`R1.3`, `F4`, `DS-C12`) in comments link code to [plan/](plan/).
- No new runtime dependency that loads anything from the network; record every new
  dependency in [external-dependencies.md](external-dependencies.md).
- Every new field: validation in `validate.rs` (+ test), mirrored client validation,
  API doc update.
- Accessibility checklist in [plan/07-accessibility.md](plan/07-accessibility.md#checklist-for-changes)
  before merging UI changes.
- Regenerate icons after logo changes: `node frontend/scripts/make-icons.mjs`.

## Database migrations

Add a new file `backend/migrations/000N_description.sql`; it runs automatically on start
(`sqlx::migrate!`). Never edit an applied migration.
