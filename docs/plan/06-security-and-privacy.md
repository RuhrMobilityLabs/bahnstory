# 06 – Security and privacy

## Assets and threats

| Asset | Threat | Mitigation |
|---|---|---|
| Feed quality | Automated spam, flooding | Proof-of-work captcha, honeypot, per-IP rate limits (app + Traefik), length limits, moderation |
| Feed quality | Abusive / illegal / personal content | Flagging (DSA notice), auto-hide threshold, admin API, form hint not to enter personal data |
| Other users' stories | Unauthorised edit/delete | 256-bit random edit token, only SHA-256 hash stored, constant-time compare, unguessable story IDs |
| Visitors | XSS via user content | React escapes all output, no `dangerouslySetInnerHTML`, strict CSP without `unsafe-inline` scripts, control characters stripped server-side |
| Visitors | Clickjacking, MIME sniffing, referrer leaks | `frame-ancestors 'none'`, `X-Frame-Options: DENY`, `nosniff`, `Referrer-Policy: no-referrer` |
| Visitors | Tracking / third-party data transfer | No external resources, no cookies, no analytics (GDPR, TDDDG) |
| Service | Resource exhaustion | 32 KiB body limit, pagination limits, search length limit, timeouts, SQLite busy timeout, in-memory limiter with bounded size |
| Service | SQL injection | Only parameterised queries (SQLx binds); `LIKE` wildcards escaped |
| Admin API | Token brute force | Disabled unless `BAHNSTORY_ADMIN_TOKEN` (≥ 32 chars) is set; constant-time compare; rate limited |
| Container | Compromise impact | Distroless image, non-root user, read-only root FS, `no-new-privileges`, all capabilities dropped, only `/data` writable |

## Captcha without external service (ADR-003)

A proof-of-work challenge following the open ALTCHA scheme, implemented in-house (no
library, no service):

1. `GET /api/challenge` – server picks random `salt` = `<16 random bytes hex>.<expires unix>`
   and a secret random `number` in `[0, max_number]`; returns
   `challenge = SHA-256(salt + number)` (hex), `salt`, `max_number`,
   `signature = HMAC-SHA256(captcha_key, salt + ":" + challenge)`. `captcha_key` is derived
   from the master secret and differs from the key used for IP pseudonyms.
2. Browser (Web Worker) tries `n = 0..max_number` until `SHA-256(salt + n) == challenge`.
   Default `max_number = 150 000` ⇒ on average ~75 000 hashes, roughly 0.1–1 s on phones.
3. Submit sends `{ salt, challenge, signature, number }`.
4. Server checks: canonical form (lowercase hex, `<32 hex>.<digits>` salt) → signature
   (constant time) → expiry → hash → not used before (unique insert into
   `used_challenges`). Any failure ⇒ `400 captcha_invalid`. The canonical-form check matters:
   hex decoding accepts both letter cases, so without it one solution could be replayed with
   differently cased signatures (found in review).

Required for creating stories **and** for flags (so hiding a story by flags costs work too).

Properties: invisible, no images or audio ⇒ accessible (WCAG 1.1.1/3.3.8 friendly), no
cookies, no third party. It raises the cost of bulk posting, it does not stop a determined
human; therefore it is combined with rate limits and moderation.

The worker uses a small pure-JS SHA-256 so it also works where `crypto.subtle` is missing
(non-HTTPS LAN testing). The difficulty is configurable (`BAHNSTORY_CAPTCHA_MAX_NUMBER`).

## Rate limits (defaults, per client IP)

| Action | App limit | Notes |
|---|---|---|
| Create story | 6 / 10 min, burst 3 | |
| Update / delete | 30 / 10 min | |
| Flag | 10 / 10 min | Dedup per IPv4 address or IPv6 /48 |
| Search (`q` set) | 120 / min, burst 30 | `LIKE` scans are the most expensive read |
| Challenge | 60 / 10 min, burst 20 | Cheap; one per form plus one prefetched after each submit |
| Admin | 30 / 10 min | |
| PDF report | 10 / 10 min, burst 3 | Plus at most 2 renders in parallel |
| Raw data export (CSV/JSON) | 20 / 10 min, burst 5 | Reads all matching stories |
| All `/api` | Traefik: 20 req/s average, burst 50 | Edge protection |

Client IP = TCP peer, or – when `BAHNSTORY_TRUST_PROXY=true` (set in Compose, where
Traefik is the only way in) – the last entry of `X-Forwarded-For`. Buckets live in memory
only and are pruned every minute.

## HTTP security headers

Set by the app (so they also apply without Traefik) and by a Traefik middleware:

```
Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self';
  img-src 'self' data:; font-src 'self'; connect-src 'self'; worker-src 'self';
  manifest-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
  frame-ancestors 'none'
(HTTPS is enforced by HSTS at Traefik, so `upgrade-insecure-requests` is not needed.)
Strict-Transport-Security: max-age=31536000; includeSubDomains   (Traefik, TLS only)
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
Referrer-Policy: no-referrer
Permissions-Policy: camera=(), microphone=(), geolocation=(), interest-cohort=()
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Resource-Policy: same-origin
```

No CORS headers: frontend and API share one origin.

## Privacy (GDPR / DSGVO, TDDDG, DDG, DSA)

| Topic | Design |
|---|---|
| Personal data in stories | Free text may contain personal data. Form hint (R7.5), flag reason "Persönliche Daten", admin delete (Art. 17 GDPR) |
| IP addresses | Processed transiently for rate limiting (Art. 6 (1) (f) GDPR, legitimate interest: abuse prevention). Not persisted. For flags only `HMAC(pseudonym_key, IP or IPv6 /48)` is stored; it is replaced by a random value after 30 days and deleted with the story. Set `BAHNSTORY_SECRET` so the key is not in database backups |
| Logs | App logs contain no IPs or story content. Traefik access log disabled by default; if enabled, use field `ClientHost` drop |
| Device storage | `localStorage`: edit tokens and unsent draft. Strictly necessary for the service the user requested ⇒ no consent banner (§ 25 (2) no. 2 TDDDG). No cookies |
| Third parties | None at runtime. Fonts/icons bundled (cf. LG München I, 3 O 17493/20, Google Fonts). Let's Encrypt is contacted only by the server |
| Imprint / privacy notice | Pages `/impressum`, `/datenschutz`; operator data from env (`BAHNSTORY_OPERATOR_*`) – must be filled before going live |
| Notice & action (DSA Art. 16) | Flag button with reason + note on every story; contact point = operator e-mail (Art. 11/12) |
| Retention | Stories until deleted by author/operator; flags with the story (reporter pseudonym randomised after 30 days); used challenges ≤ 10 min; rate-limit state in memory only |

The operator must additionally: conclude a data processing agreement with the hosting
provider (Art. 28 GDPR), keep a record of processing activities (Art. 30), and have the
privacy notice reviewed. This is documented in [`docs/privacy.md`](../privacy.md); it is not
legal advice.
