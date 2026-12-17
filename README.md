# bahnstory

**Geplant war das anders.** A mobile-first web app where anyone – without an account –
can tell what went wrong (or right) on a bus or train trip: planned vs. actual travel
time, optionally door to door with every leg and wait, what happened, what they used
instead, whether it cost more and whether it was refunded. All stories are public,
searchable, filterable by period, place and line, summarised in statistics and available
as a PDF report and as raw data (CSV, JSON).

- No registration, no cookies, no tracking, no external services or CDNs at runtime
- Self-hosted, accessible proof-of-work captcha (no puzzles)
- React + TypeScript frontend, Rust (Axum, SQLite) backend, Traefik, Docker
- PDF report rendered on the server with embedded Typst; raw data export as CSV and JSON
- German and English UI, WCAG 2.2 AA target, light and dark mode
- Built for thousands of stories: paged lists, FTS5 search, cached statistics

## Quick start

```bash
# Full stack locally (Traefik + app) on http://localhost:8080
docker compose -f compose.local.yaml up --build

# Production (TLS via Let's Encrypt)
cp .env.example .env    # set domain, e-mail, operator details
docker compose up -d --build
```

Development without Docker: see [docs/development.md](docs/development.md).

## Documentation

| | |
|---|---|
| [docs/](docs/README.md) | Reference: architecture, API, configuration, deployment, operations, security, privacy, accessibility, external dependencies |
| [docs/plan/](docs/plan/README.md) | Planning: product brief, requirements, UX, data model, security, accessibility, decisions, roadmap |

## Repository layout

```
backend/      Rust API + static file server (Axum, SQLx/SQLite)
frontend/     React SPA (Vite, TypeScript)
traefik/      Traefik dynamic configuration (production and local)
docs/         Documentation; docs/plan/ holds the planning documents
Dockerfile    Multi-stage build → distroless image
compose.yaml  Production stack;  compose.local.yaml: local HTTP stack
```

## License

[MIT](LICENSE). Bundled Barlow fonts: SIL Open Font License 1.1 (`backend/assets/fonts/OFL.txt`).
