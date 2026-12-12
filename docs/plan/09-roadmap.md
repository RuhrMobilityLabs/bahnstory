# 09 – Roadmap

## v1 (this implementation)

- [x] Problem report (3 steps) and positive story (1 page)
- [x] Feed with filter, search, pagination; detail page
- [x] Key figures (stats)
- [x] Edit/delete with device-bound edit token
- [x] Proof-of-work captcha, honeypot, rate limits
- [x] Flagging + auto-hide + admin API
- [x] Imprint / privacy / info pages, operator data via env
- [x] Self-hosted fonts and icons, no external requests
- [x] Docker image, Compose with Traefik (Let's Encrypt), local override
- [x] Tests: Rust unit + API integration, frontend unit tests
- [x] Security review (captcha replay, flag abuse, place suggestions, key separation) and
      WCAG 2.2 AA review (focus management, contrast, wording) – findings fixed

## v2 (this implementation, see [10-v2-features.md](10-v2-features.md))

- [x] Home page without the full list; `/storys` with filters, count and paging (V1, V2)
- [x] Statistics page with filters, records of the month (V3, V4)
- [x] PDF report with embedded Typst (V5)
- [x] Optional leg details: door-to-door, ride and waiting time (V6)
- [x] Refund status, editable later (V7)
- [x] Stop database via GTFS import (V8)
- [x] Moderation UI (V9)
- [x] Edit link export (V10)
- [x] English UI (V11)
- [x] FTS5 search (V12)
- [x] Uniform wording "Story/Storys", "beanstanden" (V13)
- [x] Playwright E2E tests on mobile, 320 px and desktop (V14)

## Later

| Item | Notes |
|---|---|
| English PDF report | The template takes texts from the JSON; a second label set is enough |
| Per-leg delay inputs | Status plus times cover most cases today |
| Automatic stop updates | Needs a network call at runtime; currently a cron job of the operator |
| Revocable edit links | Today an exported link stays valid until the story is deleted |
| Monthly report archive | Pre-rendered PDFs per month instead of on-demand rendering |
