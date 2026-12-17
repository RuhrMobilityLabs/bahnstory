# 08 – Decisions (ADR)

Format: context → decision → consequences. Status of all: **accepted** (2026-12-11).

## ADR-001 No registration, edit tokens instead of accounts

- **Context:** The brief requires that anyone can add and view entries without registration.
  The original plan (F9.2) wanted accounts so that only authors edit/delete.
- **Decision:** On creation the server returns a random 256-bit edit token once and stores
  only its SHA-256 hash. The browser keeps it in `localStorage`. Edit/delete require
  the token in the `X-Edit-Token` header.
- **Consequences:** Zero friction, no personal data. Clearing browser data or switching
  devices loses edit rights (the operator can still delete on request). Documented in the
  UI after publishing.

## ADR-002 SQLite instead of PostgreSQL

- **Context:** Expected volume: thousands to low hundreds of thousands of short rows, write
  rate low (rate-limited), one server.
- **Decision:** SQLite in WAL mode via SQLx, file on a Docker volume.
- **Consequences:** One container less, no DB credentials, simple backups. Single-node only;
  migrating to PostgreSQL later is straightforward (plain SQL, SQLx supports both) –
  needed only for horizontal scaling.

## ADR-003 Own proof-of-work captcha

- **Context:** Captcha wanted, ideally without external service. Visual/audio captchas hurt
  accessibility; hCaptcha/reCAPTCHA/Friendly Captcha are external services (GDPR issues).
- **Decision:** Implement the ALTCHA-style proof-of-work scheme (SHA-256, HMAC-signed,
  expiring, single-use) in Rust and TypeScript without libraries. Combine with honeypot and
  rate limits.
- **Consequences:** No third party, no user interaction, accessible. Weaker against humans
  or well-resourced bots than interactive captchas – acceptable with moderation.

## ADR-004 Simplified trip model instead of multi-leg editor

- **Context:** The original plan captured planned and actual journeys as lists of legs with
  per-leg status. The brief asks for clean and simple, and asks five concrete questions
  (planned/actual duration, why, what instead, cost, positive).
- **Decision:** A report has one planned trip (departure, arrival, transport, line), the
  reasons (multi-select), the alternatives actually used (multi-select), the actual arrival
  time and the cost effect.
- **Consequences:** ~10 inputs instead of 20–40, completes on a phone in about a minute.
  Loses per-leg detail (which leg failed); the comment and line fields partly compensate.
  A leg editor can be added later as an optional "details" section without breaking the
  model.
- **Update (v2):** done as an optional section, see ADR-010. The simple trip stays the
  required core.

## ADR-005 Axum serves the frontend; Traefik at the edge

- **Context:** Original tech-stack decision, still valid.
- **Decision:** The Rust binary serves the precompressed React build with long-lived
  caching for hashed assets and `no-cache` for `index.html`; Traefik terminates TLS and adds
  edge protection.
- **Consequences:** Same origin ⇒ no CORS, simple CSP. Frontend and backend deploy together.

## ADR-006 German UI, English code and docs

- **Context:** Target audience is in Germany; the original plan and prototype are German;
  the brief and developers use English.
- **Decision:** UI text German; code, API values and documentation English.
- **Update (v2):** the UI strings now live in `frontend/src/i18n/` and an English UI was
  added, see ADR-013.

## ADR-007 No service worker in v1

- **Context:** The original plan suggested a PWA with offline drafts.
- **Decision:** Ship a web app manifest (installable) and keep drafts in `localStorage`,
  but no service worker.
- **Consequences:** Avoids stale-cache bugs after deployments; offline publishing is not
  possible (the captcha needs the server anyway).

## ADR-008 Home page shows a summary, the list has its own page

- **Context:** The app must work with several thousand stories. v1 listed every story on
  the home page (with "load more").
- **Decision:** The home page shows key figures, records of the month and the 5 newest
  stories. The full list moves to `/storys` with search, filters, cursor pagination
  (20 per page) and a result count. The count is one `COUNT(*)` on the first page only.
- **Consequences:** The home page has a constant cost. Lists are always ordered by an
  index (`hidden, created_at, id`). Deep paging stays cheap thanks to the keyset cursor.

## ADR-009 PDF report rendered on the server with embedded Typst

- **Context:** F8/P0–P10 ask for an official PDF with all stories. Browser printing is
  not reproducible, and an external service or CLI is not allowed.
- **Decision:** Embed the Typst compiler crates (`typst`, `typst-pdf`, `typst-layout`).
  Rust prepares a JSON with formatted numbers, and a Typst template lays it out. The
  fonts are compiled into the binary.
- **Consequences:**
  - The binary is larger, by roughly 15 MB.
  - Rendering is CPU-heavy, so it has its own rate limit, at most 2 renders in parallel
    and a 10-minute cache per filter and data version.
  - Stories in the PDF are capped (600 problem stories with all details, 300 positive
    stories), and the PDF says so.
  - The PDF is German only.

## ADR-010 Optional details as JSON plus computed columns

- **Context:** F1.2–F1.6 ask for legs, door-to-door times and waits. ADR-004 kept the
  core simple.
- **Decision:** Details are optional in step 2. They are stored as one JSON column
  (`details`), plus six computed minute columns (door/ride/wait × planned/actual) that
  the statistics use. The server validates the details and recomputes the minutes;
  `calc.ts` mirrors `calc.rs` with a shared test table.
- **Consequences:** No join tables, and the details can change shape without a
  migration. Statistics on the details only use the computed columns. Line filters use
  a `line_keys` JSON array via `json_each`.

## ADR-011 Normalised place and line keys

- **Context:** Filters and statistics must count "Köln Hbf", "Köln Hauptbahnhof" and
  "Köln" together, and "RE 5" and "RE5".
- **Decision:** On write, store `origin_key`/`destination_key`: folded text without
  station suffixes. Also store `line_keys`: alphanumerics of the line and the transit
  legs. Rows from before the migration are backfilled at startup.
- **Consequences:** Indexed equality filters. Display names stay as entered. The most
  frequent spelling is shown in tables.

## ADR-012 Full-text search with FTS5 (trigram)

- **Context:** `LIKE '%…%'` scans every row. The security review flagged this as a cost
  risk at scale.
- **Decision:** A `stories_fts` FTS5 table with the trigram tokenizer, kept in sync by
  triggers. Words of 3 or more characters use `MATCH` with quoted phrases; shorter words
  fall back to `LIKE`. Search is rate-limited.
- **Consequences:** Substring search ("dorf" finds "Poppelsdorf") stays fast. The index
  costs roughly 3× the text size.

## ADR-013 English UI with typed dictionaries

- **Context:** Visitors and commuters who don't speak German should be able to use the
  app (roadmap "English UI").
- **Decision:**
  - `frontend/src/i18n/de.ts` is the source, and `en.ts` must have the same type.
  - Default: the stored choice, otherwise the browser language (German if preferred,
    otherwise English). There is a switch in the footer.
  - Dates and numbers use `Intl`.
  - Server error messages stay German; in English mode the frontend maps error codes to
    its own text.
  - Imprint, privacy notice and the PDF stay German.
- **Consequences:** No i18n library. A missing translation fails the type check.

## ADR-014 Edit link export via the URL fragment

- **Context:** Edit tokens live in one browser (ADR-001). People switch devices.
- **Decision:** The author can reveal a link `/story/{id}/uebernehmen#k=<token>`. The
  receiving page reads the fragment, checks it with
  `POST /api/stories/{id}/token-check` (rate-limited), stores it and removes it from the
  address bar.
- **Consequences:** The fragment never reaches the server, logs or referrers. Anyone with
  the link can edit the story; the UI warns about this. There is no way to revoke a
  single link; deleting the story is the fallback.

## ADR-015 Stop database imported from GTFS, no runtime download

- **Context:** F4.4 asks for stop suggestions. A live API would be an external service.
- **Decision:** `bahnstory import-stops <stops.txt>` imports the station names of a GTFS
  feed (e.g. DELFI / gtfs.de) into `places` (`builtin = 2`). The operator downloads the
  feed, e.g. monthly via cron.
- **Consequences:**
  - No network access at runtime.
  - Suggestions use an index range scan for prefixes, then a contains-match.
  - The feed's licence (usually CC BY 4.0) must be credited; see
    external-dependencies.md.
