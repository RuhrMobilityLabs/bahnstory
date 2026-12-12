# Deployment

Target: one Linux server with Docker (or Podman) and Compose, a domain pointing to it,
ports 80 and 443 open.

## First deployment

```bash
git clone <repo> bahnstory && cd bahnstory
cp .env.example .env
$EDITOR .env          # BAHNSTORY_DOMAIN, ACME_EMAIL, BAHNSTORY_OPERATOR_*, optional admin token
docker compose up -d --build
docker compose ps     # app should become "healthy"
```

Traefik obtains a Let's Encrypt certificate via the HTTP-01 challenge on port 80 and
redirects all HTTP traffic to HTTPS.

Before going live, work through the [privacy checklist](privacy.md#operator-checklist).

## What runs

| Service | Image | Exposed | Notes |
|---|---|---|---|
| `traefik` | `traefik:v3.6` | 80, 443 | File provider only (no Docker socket), no access log, telemetry and update check off |
| `app` | built from `Dockerfile` | 8080 inside the Compose network only | Distroless, non-root (uid 65532), read-only root FS, all capabilities dropped, data in volume `bahnstory-data` |

Configuration files: [`compose.yaml`](../compose.yaml), [`traefik/dynamic.yml`](../traefik/dynamic.yml).
TLS: minimum TLS 1.2, strict SNI, HSTS one year.

## Image build

Multi-stage [`Dockerfile`](../Dockerfile):

1. `node:24-alpine` – `npm ci && npm run build` (produces `.br`/`.gz` next to each asset)
2. `rust:1-bookworm` – `cargo build --release --locked`
3. `gcr.io/distroless/cc-debian12:nonroot` – binary + `dist/` (~35 MB)

The build needs network access to the npm and crates.io registries and to the container
registries (see [external-dependencies.md](external-dependencies.md)); the running system
does not.

## Updates

```bash
git pull
docker compose up -d --build
```

Migrations run automatically at start. The SPA's `index.html` is served with `no-cache`,
hashed assets with a one-year immutable cache, so clients pick up new versions on the next
page load.

## IPv6

`compose.yaml` enables IPv6 on the internal network (`fd42:ba5e:5707::/64`). Without it,
Docker forwards IPv6 connections through its userland proxy and Traefik sees every IPv6
visitor as the bridge gateway (`172.30.0.1`). All of them would then share one rate-limit
bucket. If the host has no IPv6, remove `enable_ipv6` and the IPv6 subnet. With rootless
Podman the port forwarder hides client addresses in the same way; there, run Traefik with
`network_mode: host` (and point it at the app's published loopback port).

## Podman / SELinux

The Traefik config is bind-mounted with the `z` option so it can be read on SELinux hosts
(Fedora, RHEL). With rootless Podman, binding to ports 80/443 requires
`sysctl net.ipv4.ip_unprivileged_port_start=80` or a rootful setup.

## Running without Traefik

The app can run behind any reverse proxy. Then:

- terminate TLS and set HSTS at the proxy,
- make the app reachable only through the proxy and set `BAHNSTORY_TRUST_PROXY=true`, with
  the proxy **overwriting** (not appending to untrusted) `X-Forwarded-For`,
- limit request bodies (≤ 64 KiB) and rate-limit `/api`.

The app itself already sets CSP and the other security headers.

## Local stack

`docker compose -f compose.local.yaml up --build` runs Traefik + app on
`http://127.0.0.1:8080` without TLS, with its own volume and an admin token
`local-admin-token-change-me-0123456789` (override with `BAHNSTORY_ADMIN_TOKEN`).
