# syntax=docker/dockerfile:1
# One image, four roles: serve, queue:work, schedule:work, reverb:start.

FROM node:24-bookworm-slim AS assets
WORKDIR /src/app
COPY app/package.json app/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY app/ ./
RUN npm run build

FROM rust:1.99-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY .cargo .cargo
COPY crates crates
COPY app app
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p inferencewatch -p inferencewatch-cli \
 && cp target/release/inferencewatch target/release/iw /usr/local/bin/

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home /app iw \
 && mkdir -p /app/storage /data && chown -R iw:iw /app /data
WORKDIR /app
COPY --from=build /usr/local/bin/inferencewatch /usr/local/bin/iw /usr/local/bin/
COPY --from=assets --chown=iw:iw /src/app/public public
COPY --chown=iw:iw app/resources/views resources/views
COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh
USER iw
ENV APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0 SERVER_PORT=8000 LOG_CHANNEL=stderr LOG_FORMAT=json
EXPOSE 8000 8080
ENTRYPOINT ["entrypoint.sh"]
CMD ["serve"]
