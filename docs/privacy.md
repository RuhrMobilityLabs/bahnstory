# Privacy and legal (Germany / EU)

> This is an engineering summary, not legal advice. Have the privacy notice and imprint
> reviewed before going live.

Design details: [plan/06-security-and-privacy.md](plan/06-security-and-privacy.md#privacy-gdpr--dsgvo-tdddg-ddg-dsa).

## What the software does

| Data | Where | Retention | Legal basis (suggested) |
|---|---|---|---|
| Story content (places, times, choices, free text) | SQLite, public | Until deleted by author/operator | Art. 6 (1) (a) GDPR (voluntary publication), (f) platform operation |
| IP address | RAM only (rate limiting) | Minutes; never written to disk or logs | Art. 6 (1) (f) – abuse prevention |
| Flag reporter | SQLite: HMAC-SHA256(pseudonym key, IPv4 or IPv6 /48) | Replaced by a random value after 30 days; deleted with the story or when unhidden | Art. 6 (1) (f) – prevent duplicate flags |
| Flag reason and note | SQLite | Deleted with the story or when unhidden | Art. 6 (1) (f) / DSA Art. 16 |
| Used captcha signatures | SQLite | ≤ 10 minutes | Art. 6 (1) (f) |
| Edit tokens, drafts, language choice | Visitor's `localStorage` | Until the visitor clears it | § 25 (2) no. 2 TDDDG (strictly necessary) – no consent needed |
| Admin token | Operator's `sessionStorage` (moderation page) | Until the tab is closed | Not visitor data |
| PDF reports | Downloaded by visitors | Outside our control | Contain public story content (problem stories with all details and full comments, positive stories shortened); stories deleted later remain in downloaded copies – the privacy notice says so |
| Raw data exports (CSV/JSON) | Downloaded by visitors | Outside our control | All public fields of visible stories, uncut; no edit tokens, flags or hidden stories; stories deleted later remain in downloaded copies – the privacy notice says so |
| Request logs | stdout | As configured in your log driver | Method, path (ids redacted), status, duration – no personal data |

Not used: cookies, analytics, fingerprinting, third-party fonts/scripts/CDNs, external
captcha services, e-mail.

## Built-in legal pages

- `/impressum` – imprint (§ 5 DDG, which replaced § 5 TMG in May 2024) and DSA contact
  point (Art. 11/12), filled from `BAHNSTORY_OPERATOR_*`.
- `/datenschutz` – privacy notice (Art. 13 GDPR) describing the processing above.
- Both pages are in `frontend/src/pages/TextPages.tsx`; adapt the texts to your situation.
- Both stay German in the English UI (the German version is binding); English visitors
  see a note saying so.

## Operator checklist

- [ ] Set `BAHNSTORY_OPERATOR_NAME`, `_ADDRESS`, `_EMAIL` (imprint is mandatory for
      business-like services, § 5 DDG; a purely private, non-commercial site may be exempt).
- [ ] Review and adapt the privacy text, including the supervisory authority of your state.
- [ ] Data processing agreement with the hosting provider (Art. 28 GDPR); prefer EU hosting.
- [ ] Record of processing activities (Art. 30 GDPR).
- [ ] Keep Traefik's access log disabled, or anonymise client IPs if you enable it.
- [ ] Docker log driver: set a retention (e.g. `max-size`/`max-file`).
- [ ] Moderation routine for flags (DSA Art. 16 notice and action), deletion requests
      (Art. 17 GDPR) and a statement of reasons when removing content (DSA Art. 17).
- [ ] Encrypted backups with a retention period.

## Third-party personal data in stories

Free text can mention staff or fellow passengers. Mitigations: form hints ("keine Namen
oder persönlichen Daten"), flag reason "Enthält persönliche Daten", auto-hide after
several flags, admin delete. User-entered place names only appear as suggestions after
being used in two stories, so a single name typed into "Von" does not spread.
