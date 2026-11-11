# Imagem do Synestia: frontend e servidor num binário só, rodando sem root.

FROM node:22-bookworm-slim AS web
WORKDIR /src
RUN corepack enable
COPY . /src
RUN mkdir -p apps/web/dist && pnpm install --frozen-lockfile && pnpm -r --if-present build

FROM rust:1-bookworm AS server
WORKDIR /src
ENV SQLX_OFFLINE=true
COPY . /src
RUN cargo build --release --locked -p synestia-server

FROM debian:trixie-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home synestia \
    && mkdir -p /var/lib/synestia \
    && chown 10001 /var/lib/synestia
COPY --from=server /src/target/release/synestia-server /usr/local/bin/
COPY --from=web /src/apps/web/dist /usr/share/synestia/web
USER 10001
ENV SYNESTIA_BIND_ADDR=0.0.0.0:8080 \
    SYNESTIA_WEB_DIR=/usr/share/synestia/web
EXPOSE 8080
ENTRYPOINT ["synestia-server"]
CMD ["serve"]
