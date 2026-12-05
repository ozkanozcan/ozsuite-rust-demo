# syntax=docker/dockerfile:1

# Builder and runtime are the same Debian release (trixie), so the binary's glibc matches. The Rust tag follows
# `rust-version` in Cargo.toml.
FROM rust:1.99-trixie AS builder

WORKDIR /app
COPY . .

# The cache mounts keep the downloaded crates and the compiled dependencies between builds, so a change to the
# application's own code recompiles only the application. They are not part of the image, so the binary is copied
# out in the same step. `.cargo/config.toml` puts Cargo's build directory under `$CARGO_HOME/build`.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && install -D target/release/ozsuite-demo /out/ozsuite-demo

FROM debian:trixie-slim

# ca-certificates: outbound HTTPS (the demo sends nothing in public mode, but a local run with real credentials does).
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --user-group --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin app

WORKDIR /app

# Migrations, the schema and the framework's own views are compiled into the binary. The application reads these
# from disk at runtime, relative to the working directory: the page templates and the GeoIP database
# (`resources/`), the static assets (`public/`) and the GraphQL schema (`graphql/`).
COPY --from=builder /out/ozsuite-demo /usr/local/bin/ozsuite-demo
COPY resources ./resources
COPY public ./public
COPY graphql ./graphql

# The only place the application writes is `storage/app` (the SQLite database; logs go to stderr). Mount a volume or
# a tmpfs there when the root filesystem is read-only; the mount must be writable by uid 10001.
RUN mkdir -p storage/app storage/logs && chown -R app:app storage

ENV APP_ENV=production \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080

USER 10001:10001
EXPOSE 8080

# No HEALTHCHECK: the image has no curl or wget and the binary has no health command. Probe `/up` from outside.
CMD ["ozsuite-demo", "demo:start"]
