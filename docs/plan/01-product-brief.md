# 01 – Product brief

## One sentence

bahnstory is a mobile-first web app where anyone – without an account – can report what
went wrong (or right) on a public-transport trip, and everyone can read all reports.

## Problem

Delays, cancellations and missed connections are experienced individually and forgotten
quickly. Official statistics count trains, not people: they do not show that a 12-minute
delay cost someone a connection, a 60-minute detour and a 45 € taxi ride. bahnstory
collects these *passenger-side* stories in a structured way so that they can be counted,
compared and – just as important – balanced by positive experiences.

## Audience

| Who | Need |
|---|---|
| Commuters and travellers (primary) | Vent and document a bad trip in under a minute, on the phone, often right on the platform |
| Readers, journalists, local politicians, passenger associations | Browse and search stories, see aggregate numbers |
| Operator of the instance | Run it cheaply on one server, keep spam out, remove abuse |

## Principles

- **Fast on a phone.** One column, big touch targets, three short steps, nothing optional
  is in the way. Target: a typical report in ≤ 60 s.
- **No account, no tracking.** No registration, no cookies, no analytics, no third-party
  requests. The only thing stored on the device is what the user needs to edit their own
  report (and an unsent draft).
- **Plan vs. reality.** Every problem report shows planned and actual travel time side by
  side (the core visual of the original design).
- **Honest numbers.** All data is self-reported and unverified – the UI says so where numbers
  are shown.
- **Positive stories are first-class.** "On time, friendly staff" is as easy to report as a
  delay.

## Scope v1

- Report a **problem**: route, date, transport, planned departure/arrival, what happened
  (delay, cancellation, …), what you actually did instead (same train later, rail
  replacement, other connection, car, taxi, bike, e-scooter, walked, …), actual arrival,
  whether that cost more or less, comment.
- Share a **positive story** ("Lichtblick"): route, date, transport, what was good (multi-select), text.
- Public feed with filter (all / problems / positive), full-text search, "load more".
- Story detail page with planned-vs-actual visual.
- Key figures on the home page.
- Edit / delete your own report from the same device (secret edit token, no account).
- Flag inappropriate reports; operator moderation via a small admin API.
- Spam protection: self-hosted proof-of-work captcha, honeypot, rate limits.
- Self-hosted fonts and icons, no external requests at runtime.
- Docker image + Compose with Traefik (TLS via Let's Encrypt).

## Non-goals v1

- Accounts, profiles, comments on stories, likes.
- Live timetable data or verification against operator APIs.
- PDF report (planned in the original spec, moved to [roadmap](09-roadmap.md)).
- Multi-leg journey editor (see deviation D2).
- Multiple languages (UI is German; all strings are centralised to make i18n possible).

## Deviations from the original plan

| # | Original plan (`original/`) | v1 | Reason |
|---|---|---|---|
| D1 | Accounts optional, only author may edit (F9.2) | **No registration at all.** Authorship proven by a secret edit token kept on the device | Brief: "No registration required" |
| D2 | Planned and actual journey as 1..n legs with stops and per-leg status (F1.2–F1.6) | **One planned trip** (departure + arrival time, transport, line) plus **what happened** and **what you did instead** as choices | Brief: "clean, easy to use, simple to understand"; leg editor is the slowest part on a phone. The captured data still answers every question of the brief. See ADR-004 |
| D3 | Refund status (F1.7) | Replaced by **cost effect**: more / same / less / unknown + optional amount | Brief asks "did the new connection cost more or less"; refund is roadmap |
| D4 | PostgreSQL | **SQLite** (WAL) inside the app container | One service less, trivial backups, enough for the expected load. See ADR-002 |
| D5 | PDF export (F8, P0–P10) | Not in v1 | Not in brief; large feature. Roadmap |
| D6 | Stop autocomplete from open stop database (F4.4) | Built-in list of major German cities/stations **plus** places already used in reports | No external service; DELFI import is roadmap |
| D7 | Story kinds `delay` / `good` | `problem` / `positive` | A report can be a cancellation or overcrowding, not only a delay |
| D8 | Captcha not specified | Self-hosted proof-of-work captcha (ALTCHA-style protocol, own implementation) | Brief: captcha without external service. See ADR-003 |

The visual design (colours, type, components, tone of voice) of the original design system
is kept wherever it applies.
