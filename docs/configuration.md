# Configuration

All settings are environment variables. In the Compose setup put them into `.env`
(template: [`.env.example`](../.env.example)).

## App (`bahnstory` binary)

| Variable | Default | Description |
|---|---|---|
| `BAHNSTORY_BIND` | `0.0.0.0:8080` | Listen address |
| `BAHNSTORY_DATABASE` | `./data/bahnstory.db` (image: `/data/bahnstory.db`) | SQLite file; directory is created |
| `BAHNSTORY_STATIC_DIR` | `../frontend/dist` (image: `/app/web`) | React build to serve |
| `BAHNSTORY_TRUST_PROXY` | `false` | Use the last `X-Forwarded-For` entry as client IP. **Only** enable when the app is reachable exclusively through the proxy (as in `compose.yaml`); otherwise clients can spoof their IP and bypass rate limits |
| `BAHNSTORY_OPERATOR_NAME` | – | Operator name for imprint/privacy (required for going live) |
| `BAHNSTORY_OPERATOR_ADDRESS` | – | Postal address; `\n` for line breaks |
| `BAHNSTORY_OPERATOR_EMAIL` | – | Contact e-mail (also DSA contact point) |
| `BAHNSTORY_OPERATOR_PHONE` | – | Optional phone |
| `BAHNSTORY_ADMIN_TOKEN` | – | Enables the admin API; ≥ 32 characters (`openssl rand -hex 32`) |
| `BAHNSTORY_SECRET` | generated | Master secret for captcha signatures and IP pseudonyms; ≥ 32 characters (`openssl rand -hex 32`). Recommended in production so the secret is not part of database backups. Changing it invalidates open captchas and makes existing flags count anew |
| `BAHNSTORY_CAPTCHA_MAX_NUMBER` | `150000` | Proof-of-work difficulty (1 000–10 000 000). Average work ≈ half of it; 150 000 ≈ 0.2–1 s on phones |
| `BAHNSTORY_FLAG_HIDE_THRESHOLD` | `5` | Hide a story after this many distinct flags; `0` disables auto-hide |
| `BAHNSTORY_LOG` | `info` | Log filter (`tracing` syntax, e.g. `info,sqlx=warn`) |
| `BAHNSTORY_RATE_LIMIT_SCALE` | `1` | **Tests only.** Multiplies all app rate limits (1–1000); used by the E2E tests. Logs a warning when not 1 |

Rate limits are compiled-in defaults (see
[plan/06](plan/06-security-and-privacy.md#rate-limits-defaults-per-client-ip)); change them in
`backend/src/config.rs` (`default_rate_limits`). The PDF report has its own limit (10 per
10 minutes, burst 3), and so has the raw data export (20 per 10 minutes, burst 5).

Subcommands of the binary: `healthcheck` (used by the container) and
`import-stops <stops.txt>` (see [operations.md](operations.md#stop-database)).

## Compose / Traefik

| Variable | Used by | Description |
|---|---|---|
| `BAHNSTORY_DOMAIN` | Traefik | Public host name for the certificate |
| `ACME_EMAIL` | Traefik | Let's Encrypt account e-mail |

Edge rate limit and body limit are in [`traefik/dynamic.yml`](../traefik/dynamic.yml).
