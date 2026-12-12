# 05 – Architecture

```
Browser (React SPA, mobile-first)
   │ HTTPS (HTTP/2)
Traefik v3 ── TLS (Let's Encrypt, HTTP-01), HTTP→HTTPS redirect,
   │          rate limit, security headers, request body limit, no access log
   ▼
app container (Rust, Axum)                       volume: /data
   ├── /api/*  REST/JSON  ───────────────►  SQLite (WAL) /data/bahnstory.db
   └── /*      React build (static, precompressed .br/.gz, SPA fallback)
```

One application container, one proxy container. No database server, no cache server,
no external service at runtime.

## Components

| Component | Technology | Responsibility |
|---|---|---|
| Frontend | React 19 + TypeScript + Vite, React Router | Screens, forms, live calculation preview, proof-of-work solving in a Web Worker |
| Backend | Rust, Axum, Tokio, SQLx (SQLite), tower-http | API, validation, calculations, captcha verification, rate limiting, static files, security headers |
| Database | SQLite 3 (bundled via `libsqlite3-sys`), WAL mode | Stories, flags, used challenges, server secret |
| Reverse proxy | Traefik v3 | TLS termination, certificates, edge rate limit, headers |
| Packaging | Docker multi-stage build (Node → Rust → distroless) + Docker Compose | Reproducible image, non-root, read-only root FS |

## Backend modules (`backend/src/`)

| Module | Content |
|---|---|
| `main.rs` | Startup, config, router, graceful shutdown, background cleanup task |
| `config.rs` | Environment variables |
| `db.rs` | Pool, migrations, server secret |
| `model.rs` | Enums, input/output types |
| `validate.rs` | Input normalisation and validation (R1, R2) |
| `calc.rs` | Durations and delay (R4) |
| `captcha.rs` | Proof-of-work challenge issue/verify (R6.1) |
| `ratelimit.rs` | In-memory token buckets per client IP (R6.4) |
| `client_ip.rs` | Client IP extraction with trusted-proxy setting |
| `routes/` | `stories`, `stats`, `places`, `admin`, `meta` |
| `static_files.rs` | Frontend delivery, cache headers, SPA fallback |
| `security.rs` | Security headers (CSP etc.) – also set when running without Traefik |
| `error.rs` | Error type → JSON response |

## Frontend structure (`frontend/src/`)

| Folder | Content |
|---|---|
| `pages/` | One file per route |
| `components/` | Reusable UI (cards, bars, chips, combobox, form fields) |
| `lib/` | API client, calculations, formatting, sha256 + proof-of-work worker, local storage helpers |
| `content/` | All German strings and enum labels |
| `styles/` | `tokens.css` (design tokens), `base.css`, `components.css` |

No UI framework, no CSS framework. Runtime dependencies: `react`, `react-dom`,
`react-router`, `lucide-react` (icons, bundled), `@fontsource/*` (font files, bundled).

## Request flow: create a problem report

1. Form opens → `GET /api/challenge` → worker starts searching the number.
2. User fills 3 steps; live calculation in the browser.
3. Publish → `POST /api/stories` with data + solved challenge + empty honeypot.
4. Server: rate limit → body limit → honeypot → verify challenge signature/expiry/solution
   → mark challenge used → validate & normalise → compute → insert → return story +
   edit token.
5. Browser stores `{id → token}` in `localStorage`, deletes draft, navigates to detail.

## Deployment

- `docker compose up -d` with `BAHNSTORY_DOMAIN` and `ACME_EMAIL` set.
- `compose.local.yaml` override runs everything on `http://localhost:8080` without TLS.
- Data in the named volume `bahnstory-data`; backup = SQLite online backup (`sqlite3 .backup`)
  or stopping the container and copying the file. See [`docs/operations.md`](../operations.md).
