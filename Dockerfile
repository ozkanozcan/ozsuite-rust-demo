# syntax=docker/dockerfile:1

# The public demo image: one release binary, the views, the public assets and the GraphQL schema. The SQLite database
# is created in storage/ on every start, so it lives on the machine's ephemeral disk.

FROM rust:1.99.1-slim-trixie AS build
WORKDIR /src

COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    cargo build --release --locked \
    && cp target/release/ozsuite-demo /usr/local/bin/ozsuite-demo

FROM debian:trixie-20261123-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --user-group --home-dir /app --shell /usr/sbin/nologin app

WORKDIR /app
COPY --from=build /usr/local/bin/ozsuite-demo /app/ozsuite-demo
COPY public /app/public
COPY resources/views /app/resources/views
COPY resources/geoip /app/resources/geoip
COPY graphql /app/graphql

# Only storage/ is written: the SQLite database, sessions and cache live there.
RUN mkdir -p /app/storage/app /app/storage/logs && chown -R app:app /app/storage

ENV APP_ENV=production \
    APP_DEBUG=false \
    DEMO_PUBLIC=true \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    SERVER_MAX_CONNECTIONS=1024 \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc" \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync \
    MAIL_MAILER=log \
    GEOIP_DATABASE_PATH=resources/geoip/GeoIP2-City-Test.mmdb

USER app
EXPOSE 8080

# APP_KEY comes from the environment (a Fly secret). Build a fresh database with the demo data and the Turkish
# provinces and districts, then serve.
CMD ["/bin/sh", "-c", "./ozsuite-demo migrate:fresh --seed --force && ./ozsuite-demo turkiye:seed && exec ./ozsuite-demo serve"]
