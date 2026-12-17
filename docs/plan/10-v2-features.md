# 10 – v2: the "Next" features

Scope: everything from the "Next" table of [09-roadmap.md](09-roadmap.md), plus the
requirement that the home page must **not** list all stories, since the app has to work
with several thousand entries. Decisions are recorded as ADR-008 to ADR-015 in
[08-decisions.md](08-decisions.md).

## Overview

| # | Feature | Original | Summary |
|---|---|---|---|
| V1 | Home page without full list | new | Home: key figures, records of the month, the 5 newest stories, links. Full list on `/storys` |
| V2 | Filters | F9.6 | Period (from/to), place, line: on `/storys`, `/statistik` and the PDF report |
| V3 | Statistics page | F6, F9.6 | `/statistik`: key figures, door-to-door vs. ride time, per month, top places, top lines, reasons, refunds |
| V4 | Records of the month | F6.3 | Biggest delay of the current month, place with the most delay minutes |
| V5 | PDF report | F8, P0–P10 | Server-side with embedded Typst, Barlow fonts embedded, same filters |
| V6 | Optional details | F1.2–F1.6, F1.8, F1.9, F3 | Door-to-door times, planned and actual legs (1–8 each), status per planned leg, waiting times |
| V7 | Refund status | F1.7 | Not claimed / claimed / refunded / rejected; can be updated later by the author |
| V8 | Stop database | F4.4 | `bahnstory import-stops stops.txt` imports a GTFS stop list (e.g. DELFI / gtfs.de) |
| V9 | Moderation UI | – | `/admin`: token login, flagged and hidden stories, hide/unhide/delete |
| V10 | Edit link export | ADR-001 | Private link (token in URL fragment) moves edit rights to another device |
| V11 | English UI | ADR-006 | Dictionaries `de`/`en`, switch in the footer, browser language as default |
| V12 | FTS5 search | security review | Trigram FTS5 index instead of `LIKE` scans |
| V13 | Uniform wording | a11y review | German UI: always "Story/Storys" for entries; "melden" only for creating a problem report, "beanstanden" for flagging |
| V14 | Playwright E2E | – | `frontend/e2e/`, mobile and desktop viewports, run against the real backend |

## V1 Home page and story list

- Home shows: hero with both calls to action, key figures (unfiltered, cached), records of
  the month, "Neueste Storys" (5), a search field that leads to `/storys?q=…`, and links
  to "Alle Storys (N)" and "Statistik & Bericht".
- `/storys`: search, kind filter, "Weitere Filter" (period from/to, place, line),
  result count, cursor pagination with "Mehr laden" (20 per page). Filters are kept in
  the URL so results can be shared.
- Scaling: the feed is index-ordered (`hidden, created_at, id`), the filters use indexed
  columns (`travel_date`, place keys) or FTS5. Counting the results is one extra `COUNT(*)`
  on the first page only.

## V2 Filters (shared by list, stats and report)

| Parameter | Meaning |
|---|---|
| `from`, `to` | Travel date range `YYYY-MM-DD`, inclusive |
| `place` | Matches origin **or** destination after normalising to a place key |
| `line` | Matches the story's line or any line of its legs after normalising to a line key |

- Place key: folded text (lowercase, umlauts → ae/oe/ue, ß → ss) with station suffixes
  removed ("Hbf", "Hauptbahnhof", "Bahnhof", "Bf", "ZOB"). So "Köln Hbf" and "Köln" are
  counted together (P2: "Hbf-Zusätze zusammengefasst").
- Line key: folded text without spaces ("RE 5" = "re5").
- Both are stored on write (`origin_key`, `destination_key`, `line_keys` JSON array).
  Existing rows are backfilled at startup.

## V3/V4 Statistics

One aggregation module (`backend/src/report/aggregate.rs`) computes everything from the
matching visible stories. It is used by `GET /api/stats` (with optional filters) and by
the PDF.

- **Delay statistics** use problem stories only. Early arrival counts as 0 (P2).
- **Door-to-door** (F3.1/F3.3) uses the detail times if given, otherwise the planned and
  actual times of the main connection. **Ride time** (F3.2) is the sum of the
  non-walking legs; it is only shown for stories with legs.
- **Per month**: the last 24 months in the filtered range, by travel date.
- **Places**: top 25 by total delay. Each story counts for its origin and its destination.
- **Lines** (P6.1): top 15 by average delay. The minimum number of mentions depends on the
  total: under 50 stories 1, from 50 on 3, from 200 on 5. Car, taxi, bicycle, e-scooter
  and walking legs are not lines.
- **Cancellations** (P6.2/P6.3): a story counts as "cancellation/SEV" if a reason is
  cancelled or partial cancellation, if a planned leg has the status cancelled or
  replaced, or if rail replacement was used.
- **Refunds** (P3): extra costs split by refund status.
- **Records** (F6.3, current calendar month): the story with the biggest delay, and the
  place with the most delay minutes.
- Cache: results are cached per filter for 60 s (at most 64 entries). A data version
  counter that increases on every write invalidates all cached stats and reports.

## V5 PDF report

- `GET /api/report.pdf?from&to&place&line` returns `application/pdf` with
  `Content-Disposition: attachment; filename="bahnstory-bericht-YYYY-MM-DD.pdf"`.
- Rendering: the Typst compiler is embedded as a library (no CLI, no network). The
  template `backend/assets/report.typ` reads the prepared data from a virtual
  `data.json`. Numbers are formatted in Rust, so the template only lays them out.
- Fonts: Barlow and Barlow Condensed (OFL), converted from the bundled WOFF files to
  TTF (`scripts/woff2ttf.py`) and compiled into the binary. Unlike the prototype (P10),
  "€" and "→" are available.
- Contents follow P0–P9:
  - A4, 18 mm margins, footer from page 2 on.
  - P1 title page: orange band, logo, period, generation date, planned vs. actual bars,
    6 tiles, disclaimer.
  - P2 introduction with "So wird gerechnet".
  - P3 overview table.
  - P4 per month (bar chart and table).
  - P5 places.
  - P6 lines and cancellations.
  - P7 positive stories.
  - P8 reported problems: every problem story (with or without a comment), newest travel
    date first, with all details: route, date, means of transport and line, planned and
    actual times, travel/door-to-door/ride/wait times, reasons, alternatives, costs,
    refund, planned and actual connections (legs) and the full comment.
  - P9 compact two-column format for positive stories (7 pt, text cut at 180 characters
    on a word boundary).
- Scaling (P0.2): tables are top-N, and the report lists at most the newest 600 problem
  stories and 300 positive stories, with a note on how many there are in total.
- Protection: own rate limit (10 per 10 min, burst 3), at most 2 renders at a time, each
  in `spawn_blocking`. The result is cached per filter and data version for 10 min.
- The report is German only. The UI says so in English mode.
- The PDF is tagged (Typst default) and carries a title and language for screen readers.

## V6 Optional details (legs)

Step 2 of the problem form gets a collapsed section "Details hinzufügen (optional)":

- **Door-to-door**: "Losgegangen" and "Angekommen (Tür)", each planned and actual.
- **Planned legs** (1–8): means of transport, line, from + departure, to + arrival,
  status (on time / delayed / cancelled / replaced by SEV).
- **Actual route** (1–8 legs, same fields without status). The button "Geplante
  Verbindungen übernehmen" copies the planned legs (F1.5).
- Comfort (F1.9): a new leg starts at the previous leg's destination and arrival time,
  with the same means of transport. The draft is saved as before.
- Hint (F1.8): walking to the first stop or from the last stop counts as walking unless
  it is entered as its own leg.

Calculations (F3, `calc.rs` and `calc.ts` with a shared test table):

- Times of a section are unrolled in order: a time earlier than the previous one means
  the next day (F3.7). The actual section is anchored within ±12 h of the planned start.
- Door-to-door planned = end − start. If start/end are missing, the first
  departure/last arrival of the legs are used, then the main connection (F3.6).
- Door-to-door actual: the same with actual times. A missing actual start is assumed to
  equal the planned start.
- Ride time = sum of (arrival − departure) over the legs that are not walking.
- Waiting: the gap between consecutive legs, attributed to the stop where the traveller
  waited. "Wo hast du gewartet?" lists the actual waits; the totals compare planned and
  actual waiting time.
- Stored: `details` (JSON) plus `door_planned_minutes`, `door_actual_minutes`,
  `ride_planned_minutes`, `ride_actual_minutes`, `wait_planned_minutes`,
  `wait_actual_minutes`.

The detail page shows a timeline (planned and actual rows, one segment per leg in the
colour of its means of transport, waiting gaps hatched) and the list of waits. The
timeline is decorative; the same information is available as text.

## V7 Refund status

- Values `not_claimed`, `claimed`, `refunded`, `rejected`, or empty.
- It is asked in step 3 with the hint "Kannst du später ändern".
- On the detail page the author gets a small inline form (`PATCH
  /api/stories/{id}/refund`), so no full edit is needed when the money arrives.

## V8 Stop database

- `bahnstory import-stops <stops.txt>` reads a GTFS `stops.txt`. It keeps stations
  (`location_type` 1) and stops without a parent station, deduplicates the names and
  replaces the previously imported set (`places.builtin = 2`). The built-in city list
  (`builtin = 1`) and user places are kept.
- There is no automatic download (no external service at runtime). The operator fetches
  the feed, e.g. monthly via cron. See docs/operations.md.
- Suggestions:
  - prefix matches first (index range scan on `folded`), then matches inside the name;
  - cities before stops, then more used before less used;
  - rate-limited like search.

## V9 Moderation UI

- Route `/admin`, loaded as a separate chunk, `noindex`, not linked.
- Token input (password field). The token is kept in `sessionStorage` only, so it is gone
  when the tab is closed.
- Tabs "Beanstandet" and "Ausgeblendet". Each item shows the story, the flags (reason,
  note, date) and the actions hide/unhide/delete; deleting needs an inline confirmation.

## V10 Edit link export

- The author sees "Auf anderem Gerät bearbeiten". It reveals the link
  `/story/{id}/uebernehmen#k=<token>`, a copy button and a warning ("Wer den Link hat,
  kann die Story ändern und löschen").
- The token is in the URL fragment, which browsers never send to the server and which
  does not appear in logs or referrers.
- The receiving page checks the token (`POST /api/stories/{id}/token-check`,
  rate-limited), stores it, removes the fragment from the address bar and opens the
  story.

## V11 English UI

- `frontend/src/i18n/de.ts` is the source; `en.ts` has the same type. `useT()` returns the
  dictionary, language and setter.
- Default: stored choice, otherwise German if the browser prefers German, otherwise
  English. `<html lang>` follows the choice. Numbers and dates use `Intl` with the
  selected locale.
- Imprint and privacy notice stay German (the binding version), with an English note.
- Server error messages are German. In English mode the frontend shows its own text
  based on the error code. Client-side validation covers all fields in both languages.

## V12 Search with FTS5

- `stories_fts` (FTS5, trigram tokenizer, ordinary table with `story_id UNINDEXED`),
  kept in sync by triggers on `stories`.
- Words with 3 or more characters use `MATCH` (quoted phrases). Shorter words fall back
  to `LIKE` on `search_text`.
- `search_text` now also includes the leg lines and stops.

## V14 E2E tests

- `@playwright/test` with projects for a mobile viewport (390×844), a 320 px viewport
  and desktop.
- The `webServer` starts the backend with a temporary database, low captcha difficulty
  and scaled rate limits (`BAHNSTORY_RATE_LIMIT_SCALE`, test only; it logs a warning).
- Scenarios:
  - problem report with details, positive story, search and filters, stats page, PDF
    download;
  - edit link export, refund update, flagging, moderation, language switch;
  - focus after navigation.

## Not in scope

- Automatic stop downloads.
- An English PDF.
- Accounts.
- Per-leg delay inputs beyond the status (the status plus times are enough to derive
  waits and the problem leg).
