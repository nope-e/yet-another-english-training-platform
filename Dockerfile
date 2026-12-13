ARG RUST_VERSION=1-slim-bookworm

# Stage 1: Build the frontend with the existing pnpm lockfile.
FROM node:24-alpine AS frontend-builder
ARG PNPM_VERSION=10
WORKDIR /app/frontend
RUN corepack enable && corepack prepare pnpm@${PNPM_VERSION} --activate
COPY frontend/package.json frontend/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY frontend/ ./
RUN pnpm build

# Stage 2: Share the same Rust toolchain between dependency and application builds.
FROM lukemathwalker/cargo-chef:latest-rust-${RUST_VERSION} AS backend-chef-base
WORKDIR /app

# Stage 3: Plan the Rust workspace dependency build.
FROM backend-chef-base AS backend-chef
COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/
COPY migration/ ./migration/
RUN cargo chef prepare --recipe-path recipe.json

# Stage 4: Cache dependencies separately from the application source.
FROM backend-chef-base AS backend-builder
COPY --from=backend-chef /app/recipe.json ./recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/
COPY migration/ ./migration/
RUN cargo build --release --frozen --bin yet-another-english-training-platform \
    && install -Dm755 target/release/yet-another-english-training-platform /out/yaet-server

# Stage 5: Actix serves both /api and the compiled frontend.
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libgcc-s1 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --user-group --no-create-home app
WORKDIR /app
ENV HOST=0.0.0.0 \
    PORT=8080 \
    FRONTEND_DIST=/app/frontend/dist \
    DATA_DIR=/app/data \
    RUST_LOG=info,sqlx=warn,sea_orm=warn
COPY --from=backend-builder /out/yaet-server /app/yaet-server
COPY --from=frontend-builder /app/frontend/dist /app/frontend/dist
USER app
EXPOSE 8080
ENTRYPOINT ["/app/yaet-server"]
