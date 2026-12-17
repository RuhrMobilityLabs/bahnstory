# Security

Threat model and rationale: [plan/06-security-and-privacy.md](plan/06-security-and-privacy.md).

## Measures in place

| Area | Measure | Code |
|---|---|---|
| Spam | Proof-of-work captcha for creating and flagging (HMAC-signed, 10 min expiry, single use, canonical lowercase hex only so it cannot be replayed with a different spelling), honeypot field | `backend/src/captcha.rs`, `routes/stories.rs` |
| Abuse | Per-IP token buckets (IPv6 per /64; flags deduplicated per IPv6 /48) in the app, hard size cap; search rate-limited; stats cached 60 s; Traefik rate limit and body limit on `/api` | `ratelimit.rs`, `routes/stats.rs`, `traefik/dynamic.yml` |
| Moderation | Auto-hide after N flags; once an operator unhides a story it is marked reviewed and never auto-hidden again. Hidden stories do not feed place suggestions; one story counts once per place | `routes/stories.rs`, `routes/admin.rs` |
| Keys | Separate HMAC sub-keys for captcha and IP pseudonyms, derived from one master secret (`BAHNSTORY_SECRET` or generated into the database). Flag pseudonyms are replaced by random values after 30 days | `captcha.rs`, `lib.rs`, `db.rs` |
| Authorisation | Edit token: 256-bit random, only SHA-256 stored, constant-time compare; admin bearer token ≥ 32 chars, constant-time compare, admin API disabled by default | `routes/stories.rs`, `routes/admin.rs` |
| IDs | 12 random chars (~60 bits), not enumerable | `routes/stories.rs` |
| Injection | Parameterised SQL only; `LIKE` wildcards escaped; dynamic SQL only from fixed identifiers | `routes/*.rs`, `text.rs` |
| XSS | React escaping, no `dangerouslySetInnerHTML`, CSP `script-src 'self'` without inline scripts, control and bidi-override characters stripped | `security.rs`, `text.rs` |
| Headers | CSP, `X-Frame-Options: DENY`, `nosniff`, `Referrer-Policy: no-referrer`, `Permissions-Policy`, COOP/CORP; HSTS at Traefik | `security.rs`, `traefik/dynamic.yml` |
| Resources | 32 KiB body limit, 15 s request timeout, page size ≤ 50, search ≤ 100 chars / 5 words, details ≤ 8 legs per section | `lib.rs`, `routes/stories.rs`, `validate.rs` |
| PDF report | Own rate limit (10/10 min, burst 3), at most 2 renders in parallel (semaphore, 8 s wait, then `429`), rendering in a blocking thread, cached per filter and data version; Typst has no file or network access beyond the embedded template, fonts and data | `routes/stats.rs`, `report/pdf.rs` |
| Raw data export | Own rate limit (20/10 min, burst 5); only public story fields of visible stories (no tokens, flags, hidden stories); CSV cells that start like a formula are prefixed with `'` | `routes/export.rs` |
| Search and filters | FTS5 trigram index with quoted phrases (no FTS query syntax from users); filters and stats with filters rate-limited like search | `routes/stories.rs`, `filter.rs` |
| Edit link export | Token only in the URL fragment (never sent to the server or in referrers), removed from the address bar after import, checked via a rate-limited endpoint | `pages/Takeover.tsx`, `routes/stories.rs` |
| Moderation UI | Separate chunk, `noindex`, token only in `sessionStorage`, all actions via the bearer-token admin API | `pages/Admin.tsx`, `routes/admin.rs` |
| Client IP | `X-Forwarded-For` only trusted when `BAHNSTORY_TRUST_PROXY=true` (Compose: app not published, only Traefik reaches it) | `client_ip.rs` |
| Container | App: distroless, non-root, read-only root FS, `cap_drop: ALL`, `no-new-privileges`. Traefik: read-only root FS, only `NET_BIND_SERVICE`, `no-new-privileges`, no Docker socket | `Dockerfile`, `compose.yaml` |
| Privacy | No IPs in DB or logs; story ids redacted in logs | `lib.rs` |

## Known limitations

- Proof of work costs a browser a fraction of a second and a native script only
  milliseconds. It mainly binds each post to a fresh server round trip; the real brake on
  bulk posting is the per-IP rate limit, and moderation is the backstop.
- Auto-hide by flags can still be abused by several distinct IPs (or IPv6 /48s) to hide a
  legitimate story until an operator reviews it; set `BAHNSTORY_FLAG_HIDE_THRESHOLD=0` to
  disable it, and review hidden stories regularly.
- Client IPs behind Docker: if the Docker network has no IPv6, IPv6 visitors reach Traefik
  through the userland proxy and all appear as the gateway address, so they share one
  rate-limit bucket. `compose.yaml` enables IPv6 on the network for this reason; see
  [deployment.md](deployment.md#ipv6).
- Search words shorter than 3 characters fall back to a `LIKE` scan (FTS5 trigrams need
  3 characters); they are limited by the search rate limit.
- An exported edit link stays valid until the story is deleted; it cannot be revoked
  separately.
- If `BAHNSTORY_SECRET` is not set, the secret lives in the same database as the flag
  pseudonyms; anyone with a database copy could then brute-force reporter IPv4 addresses of
  flags younger than 30 days. Set `BAHNSTORY_SECRET` in production.
- Edit tokens live in `localStorage`; anyone with access to the browser profile, or with an
  exported edit link, can edit that person's stories.
- Rate-limit state is per process and resets on restart.
- Rate limits are per IP. Many people behind one address (train Wi-Fi, carrier-grade NAT)
  share a bucket, e.g. 6 new stories per 10 minutes. Raise the limits in `config.rs` if this
  becomes a problem in practice.

## Reporting vulnerabilities

Please report security issues privately to the operator's e-mail address from the
imprint, not via public flags or issues.
