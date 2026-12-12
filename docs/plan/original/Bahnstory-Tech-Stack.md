# Bahnstory – Tech Stack

Bezüge (F…, S…, P…) beziehen sich auf `Bahnstory-Spezifikation.md`.

## 1. Überblick

```
Browser (React SPA/PWA)
        │ HTTPS
     Traefik ── TLS (Let's Encrypt), Routing, Rate Limit, Security-Header
     └── app (Rust/Axum, ein Container)
           ├── /api/*  → REST-API
           ├── /*      → React-Build (statisch, SPA-Fallback auf index.html)
           ├── PostgreSQL (Storys, Nutzer, Haltestellen)
           └── PDF-Erzeugung (Typst, im Hintergrund-Job)
```

Kein separater Webserver (kein nginx): Axum liefert das Frontend mit aus, Traefik übernimmt alles am Rand.

## 2. Frontend (React)

| Bereich | Wahl | Zweck |
|---|---|---|
| Basis | React + TypeScript + Vite | SPA, schneller Build |
| Routing | React Router | Screens S1–S7 |
| Server-State | TanStack Query | Laden, Cache, Paginierung (F9.5) |
| Formulare | React Hook Form + Zod | Mehrschritt-Formular S3, Validierung (F1.10, F2.4) |
| Styling | CSS Modules oder Tailwind, Design-Tokens als CSS-Variablen | Hell/Dunkel, Typ-Farben |
| Autocomplete | eigene Komponente oder Downshift | F4 (C5) |
| PWA | vite-plugin-pwa | Installierbar, Entwurf offline (F1.9) |
| Tests | Vitest, Testing Library, Playwright (E2E mobil) | |

- Berechnungen F3 als reines TS-Modul (Live-Anzeige); **dieselbe Logik serverseitig in Rust** ist maßgeblich.
- Typen aus der API generieren (OpenAPI → TS, z. B. `openapi-typescript`).

## 3. Backend (Rust)

| Bereich | Wahl | Zweck |
|---|---|---|
| Web | Axum + Tokio + tower-http | REST-API, CORS, Kompression, Tracing |
| DB-Zugriff | SQLx (geprüfte Queries) + Migrationen | PostgreSQL |
| Serialisierung | serde | JSON |
| Validierung | validator oder eigene Typen | Pflichtfelder, Zeitformate |
| API-Doku | utoipa (OpenAPI) | Typen fürs Frontend |
| Auth | Sessions (Cookie) + Magic Link per E-Mail **oder** OIDC (Authentik/Keycloak) | F9.2 |
| Jobs | Tokio-Tasks oder apalis | PDF, Haltestellen-Import |
| PDF | Typst (als Crate eingebettet) | P1–P10, volle Schriftunterstützung |
| Logging | tracing + tracing-subscriber | |
| Frontend-Auslieferung | `tower-http::ServeDir` | React-Build aus `/srv/web` |

### Frontend-Auslieferung

- `ServeDir` mit `.precompressed_br()` / `.precompressed_gzip()`; Vite erzeugt `.br`/`.gz` beim Build.
- SPA-Fallback: unbekannte Pfade außerhalb `/api` → `index.html`.
- Cache-Header:

  | Dateien | Header |
  |---|---|
  | `/assets/*` (mit Hash im Namen) | `public, max-age=31536000, immutable` |
  | `index.html`, `sw.js`, `manifest.webmanifest` | `no-cache` |

- Unbekannte `/api/*`-Pfade → JSON-404, nie `index.html`.

### Module

- `stories` – CRUD, Filter, Suche, Paginierung (F1, F2, F5, F7)
- `calc` – Zeiten/Verspätung inkl. Mitternacht (F3); Ergebnis beim Speichern mitspeichern
- `stats` – Kennzahlen, Rekorde (F6), Aggregationen für PDF (P3–P6)
- `stops` – Autocomplete (F4)
- `report` – PDF-Erzeugung, Download (F8, F9.6)
- `moderation` – Melden, Ausblenden (F9.3)
- `auth` – Konten, Rechte (nur Autor bearbeitet/löscht)

### API (Auszug)

| Methode | Pfad | Zweck |
|---|---|---|
| GET | `/api/stories?kind=&q=&cursor=` | Liste (S1) |
| POST | `/api/stories` | Anlegen |
| GET/PATCH/DELETE | `/api/stories/:id` | Detail, Bearbeiten, Löschen |
| GET | `/api/stats/home` | Kennzahlen F6 |
| GET | `/api/stops?q=` | Autocomplete F4 |
| POST | `/api/reports` | PDF anstoßen (mit Filtern) → Job-ID |
| GET | `/api/reports/:id` | Status / Download |
| POST | `/api/stories/:id/report` | Story melden |

## 4. Datenbank (PostgreSQL)

- Tabellen: `users`, `stories` (gemeinsame Felder + `kind`), `story_legs` (Soll/Ist, `status`), `good_tags`, `stops`, `reports`, `flags`.
- Berechnete Werte (Verspätung, Tür zu Tür, Fahrt) als Spalten → schnelle Statistiken.
- Indizes:
  - `pg_trgm` für Autocomplete und Suche
  - `(kind, date)` für Liste und Monatsstatistik
- Große Aggregationen bei Bedarf als Materialized Views, regelmäßig aktualisiert.
- **Haltestellen:** Import offener Daten (z. B. DELFI-Haltestellenverzeichnis bzw. GTFS `stops.txt`), periodischer Job.

## 5. Infrastruktur

| Bereich | Wahl |
|---|---|
| Container | Ein Image, Multi-Stage-Build: Stufe 1 Node (`vite build`), Stufe 2 Rust (`cargo build --release`), Endstufe distroless mit Binary + `dist/` |
| Orchestrierung | Docker Compose (Start), später optional Kubernetes |
| Reverse Proxy | Traefik: Let's Encrypt, ein Router → `app`, Middlewares (RateLimit für POST `/api`, Security-Header inkl. CSP/HSTS) |
| Backups | `pg_dump`/WAL-Archiv (z. B. pgBackRest) auf externen Speicher |
| Monitoring | Prometheus-Metriken (Axum), Grafana; Logs via Loki (optional) |
| CI/CD | GitHub/GitLab CI: `cargo clippy`/`test`, `sqlx prepare --check`, Frontend-Tests, Image-Build, Deploy |

### Compose-Dienste

- `traefik`, `app` (API + Frontend), `postgres`
- optional `worker` (Jobs getrennt vom API-Server)
- optional Monitoring

## 6. Entscheidungen

- **Frontend aus Axum statt nginx/Caddy:**
  - kein C-Webserver
  - ein Dienst weniger
  - gleiche Domain → keine CORS-Konfiguration, Session-Cookies einfach
  - Nachteil: Frontend und Backend werden gemeinsam deployt
  - Bei Bedarf später eigener Container mit Caddy (Go) oder static-web-server (Rust); Traefik-Router dann auf `/` und `/api` aufteilen.
- **PDF in Rust (Typst) statt jsPDF im Browser:** große Datenmengen, eingebettete Schriften, einheitliches Layout.
- **Berechnung im Backend maßgeblich:** keine manipulierten Statistiken durch Clients; Frontend rechnet nur für die Vorschau.
- **REST statt GraphQL:** wenige, klare Ressourcen.
- **Ohne Konto posten?** Entscheidung offen: anonym (mehr Beiträge, mehr Spam) vs. Pflichtkonto (Moderation leichter).
