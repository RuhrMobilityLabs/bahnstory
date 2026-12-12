# External dependencies

Requirement: no external services or CDNs at runtime. This page lists everything from third
parties and **when** it is contacted.

## At runtime (visitors)

**Nothing.** The browser loads only from the bahnstory origin: HTML, JS, CSS, fonts,
icons, the proof-of-work worker and the API. Enforced by the CSP (`default-src 'self'`).

## At runtime (server)

| Component | Contacted | Purpose | Notes |
|---|---|---|---|
| Let's Encrypt ACME API (`acme-v02.api.letsencrypt.org`) | Traefik, for certificate issue/renewal | TLS certificates | No visitor data. Replace with your own certificate to avoid it entirely |

Traefik telemetry (`sendanonymoususage`) and update checks (`checknewversion`) are
disabled in `compose.yaml`.

## At build time

| Source | Used for |
|---|---|
| Docker Hub (`node`, `rust`, `traefik`, `alpine` for backups) | Base and proxy images |
| npm registry: `@playwright/test` and its Chromium build | E2E tests only (development), not part of the image |
| Google Container Registry (`gcr.io/distroless/cc-debian12`) | Runtime base image |
| npm registry | Frontend packages (below) |
| crates.io | Rust crates (below) |

## Bundled third-party code and assets

### Frontend (shipped to browsers, served from our origin)

| Package | License | Purpose |
|---|---|---|
| react, react-dom | MIT | UI |
| react-router | MIT | Routing |
| lucide-react | ISC | Icons (only used icons are bundled) |
| @fontsource/barlow, @fontsource/barlow-condensed | OFL-1.1 (fonts), MIT | Self-hosted Barlow fonts (latin subset, woff2/woff) |

Dev-only: vite, @vitejs/plugin-react, vite-plugin-compression2, typescript, vitest,
@playwright/test, @types/*.

### Backend (compiled into the binary)

axum, tokio, tower, tower-http, sqlx (with bundled SQLite), serde, serde_json, sha2, hmac,
subtle, rand, hex, base64, time, tracing, tracing-subscriber, anyhow, csv – all MIT and/or
Apache-2.0. Full list with versions: `backend/Cargo.lock`.

PDF report (ADR-009): the Typst compiler as a library – `typst`, `typst-pdf`,
`typst-layout` (Apache-2.0) and their dependencies. No Typst CLI, no package downloads:
the template (`backend/assets/report.typ`) uses no Typst packages.

Fonts in the PDF: Barlow and Barlow Condensed (SIL OFL 1.1, `backend/assets/fonts/OFL.txt`).
They were converted from the bundled `@fontsource` WOFF files to TTF with
`scripts/woff2ttf.py` and are compiled into the binary.

### Data

- Built-in place list (cities, main stations) – own list in the migrations.
- Optional GTFS stop list (e.g. DELFI e. V., CC BY 4.0), imported by the operator with
  `import-stops`, never downloaded by the app. Credit the source in the imprint.

### Own implementations instead of dependencies

- Proof-of-work captcha (server and client) – instead of ALTCHA/hCaptcha/Friendly Captcha.
- SHA-256 in JavaScript for the worker – instead of a crypto library.
- Place suggestions from a built-in list and an optional offline GTFS import – instead of a
  geocoding/stop API.
- Translations as typed dictionaries (`frontend/src/i18n/`) – instead of an i18n library.
- PNG icon generation (`frontend/scripts/make-icons.mjs`) – instead of image tooling.
