FROM node:24-bookworm-slim AS frontend

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY resources ./resources
COPY public ./public
COPY vite.config.ts tsconfig.json ./
RUN npm run build

FROM rust:1.100-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
COPY storage ./storage
RUN cargo build --locked --release

FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app

COPY --from=builder /app/target/release/rosy-backend ./rosy-backend
COPY --from=frontend /app/public ./public
COPY --from=builder /app/resources/views ./resources/views
COPY --from=builder /app/storage ./storage

RUN chown -R app:app /app

USER app

EXPOSE 8080

CMD ["./rosy-backend"]
