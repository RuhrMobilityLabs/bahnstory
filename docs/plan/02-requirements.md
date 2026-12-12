# 02 – Requirements

IDs are referenced from code comments, tests and other documents.
"MUST" = v1, "SHOULD" = v1 if cheap, otherwise roadmap.

## R1 Report a problem

| ID | Requirement | Acceptance criteria |
|---|---|---|
| R1.1 | MUST capture route: origin, destination, travel date | Origin/destination 1–80 chars, date between 2000-01-01 and tomorrow (server time) |
| R1.2 | MUST capture planned transport (long-distance train, regional train, S-Bahn, U-Bahn, tram, bus, other) and optional line ("RE 7", ≤ 20 chars) | Enum validated server-side |
| R1.3 | MUST capture planned departure and planned arrival time (HH:MM) | Planned duration is shown live; arrival before departure = next day |
| R1.4 | MUST capture *what happened* (multi-select): delay, cancelled, partially cancelled (ended early / started late), missed connection, too crowded / could not board, other | At least one selected |
| R1.5 | MUST capture *what you did instead* (multi-select): same connection but later, rail replacement service, other train/bus, taxi / ride service, car, bicycle / bike sharing, e-scooter, walked, other, did not travel / gave up | At least one; "did not travel" excludes all others |
| R1.6 | MUST capture actual arrival time unless "did not travel" | Actual duration and delay shown live (R4) |
| R1.7 | MUST capture cost effect of the alternative: more / same / less / don't know, optional amount 0–9 999.99 € for more/less | Amount only allowed with more/less |
| R1.8 | MUST allow an optional comment ≤ 2 000 chars | – |
| R1.9 | SHOULD keep an unsent draft on the device and offer to restore or discard it | Draft is deleted after successful submit |

## R2 Share a positive story ("Lichtblick")

| ID | Requirement | Acceptance criteria |
|---|---|---|
| R2.1 | MUST capture origin, destination, date, transport, optional line | as R1.1/R1.2 |
| R2.2 | MUST capture what was good (multi-select): on time, connection worked, friendly staff, helpful passengers, good information, clean & comfortable, scenic route, other | – |
| R2.3 | MUST allow a text ≤ 2 000 chars | At least one of R2.2 or text required |

## R3 Browse

| ID | Requirement | Acceptance criteria |
|---|---|---|
| R3.1 | MUST list all visible stories, newest first, 20 per page, "load more" | Cursor pagination, stable under inserts |
| R3.2 | MUST filter: all / problems / positive | – |
| R3.3 | MUST search in origin, destination, line, comment | Case-insensitive substring, ≤ 100 chars |
| R3.4 | MUST show a detail page per story with a shareable URL | `/story/:id` |
| R3.5 | MUST show key figures: number of problem reports, average delay, total extra cost, share with cancellation, number of positive stories, most frequent reasons and alternatives | Note "self-reported, unverified" next to the numbers |

## R4 Calculations (server is authoritative, client mirrors for preview)

| ID | Rule |
|---|---|
| R4.1 | planned_minutes = planned_arrival − planned_departure; if negative +24 h |
| R4.2 | delay_minutes = actual_arrival − planned_arrival, normalised into [−120, +1 320) minutes (arrival up to 2 h early, up to 22 h late; crossing midnight handled) |
| R4.3 | actual_minutes = planned_minutes + delay_minutes (never below 0) |
| R4.4 | No actual arrival ("did not travel") ⇒ delay and actual duration are empty and excluded from averages |
| R4.5 | Averages use only stories with a delay value; early arrivals count as 0 for "average delay" |

## R5 Own stories (no account)

| ID | Requirement | Acceptance criteria |
|---|---|---|
| R5.1 | MUST return a random edit token once on creation; server stores only its SHA-256 hash | Token never appears in list/detail responses |
| R5.2 | MUST keep the token in `localStorage` and show "Bearbeiten"/"Löschen" on that device | – |
| R5.3 | MUST allow update and delete with the token | Wrong token ⇒ 403, constant-time compare |
| R5.4 | MUST confirm deletion inline (no browser dialog) | – |

## R6 Abuse protection and moderation

| ID | Requirement | Acceptance criteria |
|---|---|---|
| R6.1 | MUST require a solved proof-of-work challenge for creating a story | Challenge is HMAC-signed, expires after 10 min, single use |
| R6.2 | MUST solve the challenge automatically in the background (Web Worker) – no puzzle for the user | Visible status text; works without `crypto.subtle` (plain HTTP on LAN) |
| R6.3 | MUST reject submissions with a filled honeypot field | Silent 4xx-style rejection |
| R6.4 | MUST rate-limit writes per client IP in the app (in memory only) and at Traefik | 429 with `Retry-After` |
| R6.5 | MUST let anyone flag a story with a reason (and optional note); one flag per client and story | Stored with salted HMAC of IP, never raw IP |
| R6.6 | SHOULD auto-hide a story after N distinct flags (configurable, default 5, 0 = off) | Hidden stories return 404 publicly |
| R6.7 | MUST provide an admin API (bearer token from env) to list flagged/hidden stories, hide, unhide, delete | Disabled when no token configured |

## R7 Legal and privacy (Germany / EU)

| ID | Requirement |
|---|---|
| R7.1 | MUST show imprint (§ 5 DDG) and privacy notice (Art. 13 GDPR) pages; operator details come from configuration |
| R7.2 | MUST NOT load any third-party resource at runtime (fonts, icons, scripts, images) |
| R7.3 | MUST NOT set cookies or use analytics; `localStorage` only for edit tokens and drafts (strictly necessary, § 25 (2) TDDDG) |
| R7.4 | MUST NOT store IP addresses persistently; logs contain no IPs |
| R7.5 | MUST warn in the form not to enter personal data (own name, names of staff or other passengers) |
| R7.6 | MUST provide a notice mechanism for illegal content (flag with reason, DSA Art. 16) and a contact point (imprint e-mail, DSA Art. 11/12) |

## R8 Quality

| ID | Requirement |
|---|---|
| R8.1 | WCAG 2.2 AA (see [07](07-accessibility.md)) |
| R8.2 | Mobile-first, works from 320 px width, usable with one thumb |
| R8.3 | Light and dark mode following the system |
| R8.4 | Initial load (gzip) < 150 KB JS on a mid-range phone |
| R8.5 | Backend unit + integration tests, frontend unit tests for calculations and captcha |
