# syntax=docker/dockerfile:1
# bahnstory – one image: Rust API + React build. See docs/deployment.md.

# ---- 1. Frontend build ----
FROM docker.io/library/node:24-alpine AS web
WORKDIR /web
COPY frontend/package.json frontend/package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci --no-audit --no-fund
COPY frontend/ ./
RUN npm run build

# ---- 2. Backend build ----
FROM docker.io/library/rust:1-bookworm AS api
WORKDIR /src
COPY backend/ ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/bahnstory /bahnstory
# empty data dir owned by the distroless "nonroot" user (65532)
RUN mkdir -p /data-empty

# ---- 3. Runtime: distroless, non-root, no shell ----
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=api /bahnstory /app/bahnstory
COPY --from=web /web/dist /app/web
COPY --from=api --chown=65532:65532 /data-empty /data
ENV BAHNSTORY_BIND=0.0.0.0:8080 \
    BAHNSTORY_DATABASE=/data/bahnstory.db \
    BAHNSTORY_STATIC_DIR=/app/web \
    BAHNSTORY_LOG=info
USER nonroot
EXPOSE 8080
VOLUME ["/data"]
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 CMD ["/app/bahnstory", "healthcheck"]
ENTRYPOINT ["/app/bahnstory"]
