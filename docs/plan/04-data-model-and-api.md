# 04 – Data model and API

The reference for the implemented API is [`docs/api.md`](../api.md); this document records
the design.

## Story

One table, `stories`, holds both kinds. Arrays are stored as JSON text (SQLite `json_each`
is used for statistics).

| Field | Type | Problem | Positive | Notes |
|---|---|---|---|---|
| `id` | text(12) | ✓ | ✓ | Random, `[a-z0-9]`, ~62 bits; not guessable/enumerable |
| `kind` | enum | `problem` | `positive` | |
| `created_at`, `updated_at` | RFC 3339 UTC | ✓ | ✓ | |
| `date` | `YYYY-MM-DD` | ✓ | ✓ | Travel date |
| `origin`, `destination` | text ≤ 80 | ✓ | ✓ | Free text, suggestions offered |
| `mode` | enum | ✓ | ✓ | Planned transport |
| `line` | text ≤ 20 | opt. | opt. | "RE 7", "ICE 578" |
| `planned_departure`, `planned_arrival` | `HH:MM` | ✓ | – | |
| `actual_arrival` | `HH:MM` | ✓ unless `none` | – | |
| `planned_minutes`, `actual_minutes`, `delay_minutes` | int | computed | – | Server-side, stored for fast stats |
| `reasons` | enum[] | ≥ 1 | – | What happened |
| `alternatives` | enum[] | ≥ 1 | – | What the user did instead |
| `cost_effect` | enum | ✓ | – | |
| `cost_amount_cents` | int ≥ 0 | opt. (more/less) | – | Absolute amount; sign from `cost_effect` |
| `tags` | enum[] | – | opt. | What was good |
| `comment` | text ≤ 2 000 | opt. | opt.* | *Positive: tags or comment required |
| `edit_token_hash` | hex | ✓ | ✓ | Never leaves the server |
| `flag_count`, `hidden` | int, bool | ✓ | ✓ | Moderation |

### Enums

| Enum | Values (API) | German label |
|---|---|---|
| `mode` | `long_distance` · `regional` · `sbahn` · `subway` · `tram` · `bus` · `other` | Fernzug (ICE/IC/EC) · Regionalzug (RE/RB) · S-Bahn · U-Bahn · Straßenbahn · Bus · Anderes |
| `reasons` | `delay` · `cancelled` · `partial_cancellation` · `missed_connection` · `overcrowded` · `other` | Verspätung · Ausgefallen · Teilausfall (endete früher / fuhr später ab) · Anschluss verpasst · Zu voll / nicht mitgekommen · Anderes |
| `alternatives` | `same_later` · `rail_replacement` · `other_connection` · `taxi` · `car` · `bicycle` · `e_scooter` · `walk` · `other` · `none` | Gleiche Verbindung, nur später · Schienenersatzverkehr · Andere Bahn / anderer Bus · Taxi / Fahrdienst · Auto · Fahrrad / Leihrad · E-Scooter · Zu Fuß · Anderes · Gar nicht gefahren |
| `cost_effect` | `more` · `same` · `less` · `unknown` | Mehr · Gleich · Weniger · Weiß nicht |
| `tags` | `on_time` · `connection_worked` · `friendly_staff` · `helpful_passengers` · `good_information` · `clean_comfortable` · `scenic` · `other` | Pünktlich · Anschluss hat geklappt · Nettes Personal · Hilfsbereite Mitreisende · Gute Information · Sauber & bequem · Schöne Strecke · Anderes |
| flag `reason` | `offensive` · `personal_data` · `illegal` · `spam` · `other` | Beleidigend · Persönliche Daten · Rechtswidrig · Spam · Anderes |

## Other tables

| Table | Purpose |
|---|---|
| `flags (story_id, reporter, reason, note, created_at)` | One row per reporter and story. `reporter` = HMAC-SHA256(pseudonym key, IPv4 or IPv6 /48) – pseudonymous, replaced by a random value after 30 days, deleted with the story |
| `used_challenges (signature, expires_at)` | Replay protection for proof-of-work; rows deleted after expiry |
| `settings (key, value)` | Master secret, generated on first start unless `BAHNSTORY_SECRET` is set |
| `stories.reviewed` | Set when an operator unhides a story; such stories are not auto-hidden again (migration 0002) |

## Calculations

See [R4](02-requirements.md#r4-calculations-server-is-authoritative-client-mirrors-for-preview).
Implemented in `backend/src/calc.rs` (authoritative) and `frontend/src/lib/calc.ts`
(preview); both are tested against the same table of cases.

## Endpoints

| Method | Path | Auth | Purpose |
|---|---|---|---|
| GET | `/api/health` | – | Liveness |
| GET | `/api/config` | – | Public config: operator/imprint data, captcha parameters |
| GET | `/api/challenge` | – | New proof-of-work challenge |
| GET | `/api/stories?kind=&q=&cursor=&limit=` | – | List (newest first) |
| POST | `/api/stories` | captcha | Create → `{ story, edit_token }` |
| GET | `/api/stories/:id` | – | Detail |
| PUT | `/api/stories/:id` | `X-Edit-Token` | Replace content |
| DELETE | `/api/stories/:id` | `X-Edit-Token` | Delete |
| POST | `/api/stories/:id/flag` | captcha + rate limit | Flag `{ reason, note?, captcha }` |
| GET | `/api/stats` | – | Key figures (cached 60 s) |
| GET | `/api/places?q=` | – | Place suggestions |
| GET | `/api/admin/stories?filter=flagged\|hidden` | Bearer admin | Moderation list |
| POST | `/api/admin/stories/:id/hide` · `/unhide` | Bearer admin | |
| DELETE | `/api/admin/stories/:id` | Bearer admin | |

Errors are JSON: `{ "error": "<code>", "message": "<German text>", "field"?: "<name>" }`.
