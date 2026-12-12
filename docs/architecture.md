# Architecture

Design rationale: [plan/05-architecture.md](plan/05-architecture.md) and the ADRs in
[plan/08-decisions.md](plan/08-decisions.md).

```
Browser ──HTTPS──► Traefik ──HTTP──► app (Rust/Axum) ──► SQLite (/data/bahnstory.db)
                    TLS, HSTS,         /api/*  JSON API
                    rate limit         /*      React build (precompressed, SPA fallback)
```

## Backend (`backend/`)

| File | Responsibility |
|---|---|
| `src/main.rs` | Startup, graceful shutdown, `healthcheck` subcommand for the container |
| `src/lib.rs` | `AppState`, router assembly, request logging (no IPs), housekeeping task |
| `src/config.rs` | Environment variables → `Config` |
| `src/db.rs` | Pool (WAL, busy timeout, foreign keys), migrations, server secret, place seeding |
| `migrations/` | SQL schema |
| `src/model.rs` | Enums, input/output types |
| `src/validate.rs` | Normalisation + validation with German, field-specific messages |
| `src/calc.rs` | Durations and delay incl. midnight handling; door-to-door, ride and waiting time from the details |
| `src/captcha.rs` | Proof-of-work challenge issue/verify, keyed hashing |
| `src/ratelimit.rs` | Token buckets per IP (IPv6 per /64), in memory |
| `src/client_ip.rs` | Peer IP or last `X-Forwarded-For` entry when the proxy is trusted |
| `src/routes/` | `stories` (CRUD, list with filters/FTS, flag, refund, token check), `stats` (stats and PDF), `places`, `admin`, `meta` (health, config, challenge) |
| `src/filter.rs` | Shared filters (period, place key, line key) for list, stats and report |
| `src/report/` | `aggregate.rs` (all statistics), `format.rs` (German number/date formats), `pdf.rs` (embedded Typst: World, fonts, data JSON) |
| `assets/` | `report.typ` (PDF template), logo, Barlow TTF fonts (compiled in) |
| `src/cache.rs` | Small TTL cache keyed by filter and data version (stats 60 s, PDF 10 min) |
| `src/stops.rs` | GTFS `stops.txt` import (`import-stops` subcommand) |
| `src/static_files.rs` | Frontend delivery and cache headers |
| `src/security.rs` | Security headers incl. CSP |
| `src/text.rs` | Text cleaning, search folding (ä→ae …), `LIKE` escaping, place and line keys |
| `tests/api.rs` | Integration tests against the full router |

The server secret (32 random bytes) is generated on first start and stored in the
`settings` table. It keys the captcha HMAC and the pseudonymised flag reporters.

## Frontend (`frontend/`)

| Path | Responsibility |
|---|---|
| `src/App.tsx` | Routes (`/`, `/storys`, `/statistik`, `/neu`, `/neu/problem`, `/neu/lichtblick`, `/story/:id`, `/story/:id/bearbeiten`, `/story/:id/uebernehmen`, `/admin` (lazy chunk), `/info`, `/datenschutz`, `/impressum`) |
| `src/pages/` | One component per screen; `formShared.tsx` holds shared form logic (basics, drafts, captcha line, honeypot); `DetailsFields.tsx` the optional legs editor |
| `src/components/` | Layout (language switch), story card, duration bars, stats, filters, journey timeline, form fields, place combobox, notice |
| `src/i18n/` | `de.ts` (source), `en.ts`, `LangProvider`/`useT`, error-code texts |
| `src/lib/api.ts` | Fetch wrapper, `ApiError` with `field` for server validation errors |
| `src/lib/calc.ts` | Mirror of `calc.rs` for the live preview and the timeline (shared test tables) |
| `src/lib/captcha.ts`, `pow.ts`, `pow.worker.ts`, `sha256.ts` | Background proof-of-work in a Web Worker |
| `src/lib/storage.ts` | `localStorage`: edit tokens and drafts |
| `src/lib/format.ts` | Durations, dates, money via `Intl` in the UI language |
| `e2e/` | Playwright tests and the test server starter |
| `src/styles/` | `tokens.css` (design tokens, light/dark), `base.css`, `components.css` |
| `scripts/make-icons.mjs` | Generates the PNG app icons from the logo geometry |

No state library: pages load data with a small `useLoad` hook. Forms use plain React state
with client-side validation that mirrors the server.

## Create flow

1. Form opens → `useCaptcha` fetches `/api/challenge` and solves it in a worker.
2. The user fills the form; durations are previewed live; a draft is autosaved.
3. Submit → `POST /api/stories` with `{ story, captcha, website }`.
4. Server: honeypot → validate → verify captcha → rate limit → mark captcha used →
   insert story, update place counts → return `{ story, edit_token }`.
5. Browser stores the token, deletes the draft and opens the detail page.

If the captcha was rejected (expired), the client fetches a new one and retries once.
