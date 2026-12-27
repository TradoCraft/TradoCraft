# API image: Rust binaries (staff API, worker, customer portal server) + Typst for PDF rendering
# + templates.

FROM rust:1.100.1-trixie@sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f AS typst
ARG TYPST_VERSION=0.15.1
RUN cargo install typst-cli --locked --version ${TYPST_VERSION}

FROM rust:1.100.1-trixie@sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY apps apps
COPY crates crates
COPY migrations migrations
COPY seed seed
RUN cargo build --locked --release -p tradocraft-api -p tradocraft-worker -p tradocraft-portal-api

FROM rust:1.100.1-trixie@sha256:d8efef4176c256ac3b3a94cb964ce570e37906df5a818b4e8a0993a886b5932f AS web-ui
WORKDIR /src
RUN rustup target add wasm32-unknown-unknown \
    && cargo install --locked trunk
COPY Cargo.toml Cargo.lock ./
COPY apps apps
COPY crates crates
RUN cd crates/web-ui && trunk build --release

FROM debian:trixie-20261123-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home /app tradocraft \
    && install -d -o tradocraft -g tradocraft /var/lib/tradocraft/files /app/outbox
WORKDIR /app
COPY --from=typst /usr/local/cargo/bin/typst /usr/local/bin/typst
COPY --from=build /src/target/release/tradocraft-api /usr/local/bin/tradocraft-api
COPY --from=build /src/target/release/tradocraft-worker /usr/local/bin/tradocraft-worker
# The customer-facing server (ADR 0050): run it with `command: ["tradocraft-portal-api"]`.
COPY --from=build /src/target/release/tradocraft-portal-api /usr/local/bin/tradocraft-portal-api
COPY --from=web-ui /src/crates/web-ui/dist /app/web-ui
COPY templates templates
USER tradocraft
ENV BIND_ADDR=0.0.0.0:8080 TEMPLATE_DIR=/app/templates TYPST_BIN=/usr/local/bin/typst WEB_UI_DIR=/app/web-ui
EXPOSE 8080
# The API answers GET /health. The portal server and the worker share this image: their Compose
# services override or disable the check (the portal on port 8090, the worker has no HTTP port).
HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
    CMD curl --fail --silent --show-error --output /dev/null http://127.0.0.1:8080/health || exit 1
CMD ["tradocraft-api"]
