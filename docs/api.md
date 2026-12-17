# API reference

Base path `/api`, JSON only, same origin as the frontend, no cookies, no CORS. All
responses carry `Cache-Control: no-store`. Request bodies are limited to 32 KiB (64 KiB at
Traefik).

## Errors

```json
{ "error": "validation", "message": "Bitte gib das Ziel an.", "field": "destination" }
```

| Status | `error` | When |
|---|---|---|
| 400 | `invalid_request` | Malformed JSON, unknown filter, bad cursor, honeypot filled |
| 400 | `captcha_invalid` | Missing, wrong, expired or reused proof of work |
| 401 | `unauthorized` | Admin token wrong |
| 403 | `forbidden` | Edit token missing or wrong |
| 404 | `not_found` | Unknown or hidden story, unknown route, admin API disabled |
| 422 | `validation` | Field invalid; `field` names it, `message` is user-facing German |
| 429 | `rate_limited` | Too many requests; `Retry-After` header in seconds |
| 500 | `internal` | Unexpected error (details only in server log) |

## Story object

```json
{
  "id": "k3m9x2p7q4ab",
  "kind": "problem",
  "created_at": "2026-12-11T10:00:00.000Z",
  "updated_at": null,
  "date": "2026-12-10",
  "origin": "Köln Hbf",
  "destination": "Bonn Hbf",
  "mode": "regional",
  "line": "RE 5",
  "planned_departure": "07:58",
  "planned_arrival": "08:20",
  "actual_arrival": "09:06",
  "planned_minutes": 22,
  "actual_minutes": 68,
  "delay_minutes": 46,
  "reasons": ["delay", "missed_connection"],
  "alternatives": ["rail_replacement", "walk"],
  "cost_effect": "more",
  "cost_amount_cents": 1250,
  "tags": [],
  "comment": "Ersatzbus kam spät.",
  "details": {
    "planned": {
      "start": "07:40", "end": "08:55",
      "legs": [
        { "mode": "regional", "line": "RE 5", "from": "Köln Hbf", "departure": "07:58",
          "to": "Bonn Hbf", "arrival": "08:20", "status": "delayed" },
        { "mode": "bus", "line": "610", "from": "Bonn Hbf", "departure": "08:30",
          "to": "Poppelsdorf", "arrival": "08:45", "status": null }
      ]
    },
    "actual": { "start": null, "end": "09:45", "legs": [ … ] }
  },
  "door_planned_minutes": 75, "door_actual_minutes": 125,
  "ride_planned_minutes": 37, "ride_actual_minutes": 71,
  "wait_planned_minutes": 10, "wait_actual_minutes": 14,
  "refund": "claimed"
}
```

Positive stories (`"kind": "positive"`) have `tags` and `comment`; time, reason,
alternative and cost fields are `null`/empty. Enum values and their German labels:
[plan/04-data-model-and-api.md](plan/04-data-model-and-api.md#enums). Computed fields
(`*_minutes`) are ignored on input.

**Details** (optional, problem stories only, V6): `planned` and `actual` sections, each
with:

- `start`/`end` (`HH:MM` or `null`): the door-to-door times;
- 0–8 `legs`. Each leg has:
  - `mode`: `long_distance`, `regional`, `sbahn`, `subway`, `tram`, `bus`,
    `rail_replacement`, `taxi`, `car`, `bicycle`, `e_scooter`, `walk` or `other`;
  - `line` (≤ 20 characters);
  - `from` and `to` (≤ 80 characters);
  - `departure` and `arrival` (`HH:MM`);
  - `status`: `on_time`, `delayed`, `cancelled`, `replaced` or `null`. It is only kept
    on planned legs.

Rules:

- Times that go backwards mean the next day.
- Empty details are dropped.
- The actual section is ignored when `alternatives` is `["none"]`.
- Detail errors use `field: "details"`.
- The minute fields are computed as in [plan/10-v2-features.md](plan/10-v2-features.md#v6-optional-details-legs).

**Refund** (optional, problem stories only, V7): `not_claimed`, `claimed`, `refunded`,
`rejected` or `null`.

## Endpoints

### `GET /api/health`
`200 {"status":"ok"}` when the database answers.

### `GET /api/config`
`{ "operator": { "name", "address", "email", "phone" } }`

### `GET /api/challenge`
Proof-of-work challenge, valid 10 minutes, single use. Rate limited.
```json
{ "algorithm": "SHA-256", "challenge": "<hex>", "salt": "<32 hex>.<expires>",
  "max_number": 150000, "signature": "<hex>", "expires": 1797000000 }
```
Solve: find `n` in `0..=max_number` with `hex(sha256(salt + decimal(n))) == challenge`.

### `GET /api/stories`
Query parameters:

- `kind`: `problem` or `positive`.
- `q`: up to 100 characters. Every word must match origin, destination, line, leg
  lines/stops or comment; matching ignores case and umlauts. Words of 3 or more
  characters use the FTS5 trigram index.
- `cursor`.
- `limit`: 1–50, default 20.
- The filters `from`, `to`, `place` and `line`, see below.

Response `{ "items": [Story], "next_cursor": "…" | null, "total": 123 }`, newest first.
`total` is only on the first page (no `cursor`). Search and filters are rate-limited
like `/api/places`.

**Filters** (shared by `/api/stories`, `/api/stats`, `/api/report.pdf` and `/api/export.*`, V2):

| Parameter | Meaning |
|---|---|
| `from`, `to` | Travel date range `YYYY-MM-DD`, inclusive; `from` ≤ `to` |
| `place` | Origin **or** destination; compared as a place key (case/umlauts folded, "Hbf", "Hauptbahnhof", "Bahnhof", "Bf", "ZOB" removed) |
| `line` | The story's line or any transit leg line; compared without spaces ("RE5" = "RE 5") |

Invalid dates give `422 validation`.

### `POST /api/stories`
```json
{ "story": { …input fields… }, "captcha": { "salt", "challenge", "signature", "number" }, "website": "" }
```
`201 { "story": Story, "edit_token": "<43 chars>" }`. The token is shown only once.

Input rules (problem): origin/destination 1–80 chars, `date` `YYYY-MM-DD` (2000-01-01 …
tomorrow), `mode` enum, `line` ≤ 20, `planned_departure`/`planned_arrival` `HH:MM` and
different, `reasons` ≥ 1, `alternatives` ≥ 1 (`none` only alone), `actual_arrival`
required unless `none`, `cost_effect` (default `unknown`), `cost_amount_cents` 0–999 999
only with `more`/`less`, `comment` ≤ 2 000. Positive: basics + `tags` and/or `comment`.

### `GET /api/stories/{id}`
`200 Story` or `404`.

### `PUT /api/stories/{id}`
Header `X-Edit-Token: <token>`, body `{ "story": { … } }` (full replacement; `kind` cannot
change). `200 Story`.

### `DELETE /api/stories/{id}`
Header `X-Edit-Token`. `204`. Also works while the story is hidden by moderation.

### `PATCH /api/stories/{id}/refund`
Header `X-Edit-Token`, body `{ "refund": "refunded" | null }` → `200 Story`. Problem
stories only (`422` otherwise). Lets the author update the refund status without a full
edit (V7).

### `POST /api/stories/{id}/token-check`
Header `X-Edit-Token` → `204` if the token is valid, `403` otherwise. Used by the edit link
import (`/story/{id}/uebernehmen#k=…`, V10). Rate-limited like edits.

### `POST /api/stories/{id}/flag`
`{ "reason": "offensive|personal_data|illegal|spam|other", "note": "≤ 500 chars", "captcha": {…} }`
→ `202 {"ok":true}`. Needs a solved proof-of-work challenge like creating a story
(`400 captcha_invalid` otherwise). Repeated flags from the same client (IPv4 address or
IPv6 /48) count once (same response). Stories an operator has unhidden are not auto-hidden
again.

### `GET /api/stats`
Optional filters `from`, `to`, `place`, `line`. Results are cached per filter for 60 s;
every write invalidates the cache. Filtered requests that miss the cache are
rate-limited like search. Only visible stories count.

```json
{
  "problems": 2, "positives": 1,
  "delay": { "stories": 2, "total_minutes": 56, "avg_minutes": 28.0,
             "median_minutes": 28.0, "max_minutes": 46 },
  "cancelled": 1,
  "costs": { "balance_cents": 5000, "extra_cents": 5250, "refunded_cents": 1250,
             "claimed_cents": 0, "not_refunded_cents": 4000 },
  "refunds": [{ "key": "refunded", "count": 1 }],
  "door": { "stories": 2, "avg_planned": 22.0, "avg_actual": 50.0 },
  "ride": { "stories": 1, "avg_planned": 37.0, "avg_actual": 71.0 },
  "wait": { "stories": 1, "avg_planned": 10.0, "avg_actual": 14.0 },
  "reasons": [{ "key": "delay", "count": 2 }], "alternatives": […], "tags": […],
  "months": [{ "month": "2026-12", "stories": 3, "total_delay": 56, "avg_delay": 28.0,
               "cancelled": 1, "extra_cents": 5250 }, …],
  "places": [{ "name": "Bonn Hbf", "stories": 2, "total_delay": 56, "avg_delay": 28.0,
               "cancelled": 1, "replaced": 0, "extra_cents": 5250 }, …],
  "lines_by_delay": […], "lines_by_cancellation": […], "places_by_cancellation": […],
  "line_min_mentions": 1,
  "records": { "month": "2026-12",
               "biggest_delay": { "id": "…", "origin": "…", "destination": "…", "line": "RE 5", "delay_minutes": 46 },
               "top_place": { "name": "Bonn Hbf", "delay_minutes": 56, "stories": 2 } }
}
```

Field notes:

- `delay` covers problem stories with an actual arrival; early arrival counts as 0.
- `cancelled`: problem stories with a cancellation, partial cancellation, a cancelled or
  replaced planned leg, or rail replacement.
- `balance_cents` = "more" amounts minus "less" amounts. `extra_cents` = "more" amounts,
  split by refund status.
- `door` falls back to the main connection without details. `ride` and `wait` only
  cover stories with legs.
- `months`: the last 24 months up to the end of the period, oldest first.
- `places`: top 25 by total delay; each story counts for origin and destination.
- `lines_by_delay`: top 15 by average delay with at least `line_min_mentions` mentions.
- `records`: the current calendar month.

### `GET /api/report.pdf`
Same filters as `/api/stats`. Returns `application/pdf` with
`Content-Disposition: attachment; filename="bahnstory-bericht-YYYY-MM-DD.pdf"` (German,
see [plan/10-v2-features.md](plan/10-v2-features.md#v5-pdf-report)).

- Own rate limit (default 10 per 10 min, burst 3).
- At most 2 renders run at a time; when busy for more than 8 s the answer is
  `429` with `Retry-After: 10`.
- Cached per filter and data version for 10 min.

### `GET /api/export.json` and `GET /api/export.csv`
Raw data: all visible stories matching the filters (same parameters as `/api/stats`),
uncut and without a cap, newest travel date first. Download with
`Content-Disposition: attachment; filename="bahnstory-daten-YYYY-MM-DD.json|csv"`.
Own rate limit (default 20 per 10 min, burst 5). Hidden stories, edit tokens, flags and
internal columns (search text, filter keys) are never exported.

**JSON** (`application/json`), lossless:

```json
{
  "source": "bahnstory",
  "note": "Selbst gemeldet, nicht überprüft.",
  "generated_at": "2026-12-17T10:00:00.000Z",
  "filter": { "from": null, "to": null, "place": "Bonn", "line": null },
  "count": 123,
  "stories": [Story]
}
```

**CSV** (`text/csv; charset=utf-8`), one row per story, for spreadsheets:

- UTF-8 with BOM, separator `;`, fields quoted as needed (RFC 4180 otherwise), so that
  Excel and LibreOffice with German settings open it directly.
- Columns: the flat `Story` fields with the same names and raw values (enum keys,
  minutes, cents, `HH:MM`, ISO dates); empty cell = `null`.
- Lists (`reasons`, `alternatives`, `tags`) are joined with `|`.
- Details become `planned_start`, `planned_end`, `planned_legs`, `actual_start`,
  `actual_end`, `actual_legs`; legs are one readable cell each, e.g.
  `regional RE 5: Köln Hbf 07:58 → Bonn Hbf 08:20 [cancelled] | walk: Bonn Hbf → Uni`.
  Use the JSON export for the exact structure.
- Text cells starting with `=`, `+`, `-`, `@`, tab or CR get a leading `'` so that
  spreadsheets do not run them as formulas (CSV injection).

### `GET /api/places?q=koel`
Up to 8 suggestions, rate-limited like search.

- Sources: built-in cities/main stations, imported GTFS stops (see
  [operations.md](operations.md#stop-database)) and places used in ≥ 2 stories.
- Ranking: prefix matches first, then matches inside the name; cities before stops,
  then by use.

## Admin API

Enabled only when `BAHNSTORY_ADMIN_TOKEN` is set; header `Authorization: Bearer <token>`.

| Method | Path | Effect |
|---|---|---|
| GET | `/api/admin/stories?filter=flagged\|hidden\|all` | Up to 200 stories with `hidden`, `flag_count`, `flags[]` (reason, note, time) |
| POST | `/api/admin/stories/{id}/hide` | Hide |
| POST | `/api/admin/stories/{id}/unhide` | Unhide and clear flags |
| DELETE | `/api/admin/stories/{id}` | Delete permanently |

Examples: [operations.md](operations.md#moderation).
