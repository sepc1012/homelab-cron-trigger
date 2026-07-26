# --- Stage 1: Build ---
FROM rust:1.86-alpine AS builder

WORKDIR /app

RUN apk add --no-cache musl-dev

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

# --- Stage 2: Runtime ---
FROM alpine:latest

RUN apk add --no-cache ca-certificates tzdata

ENV TZ=America/Lima

WORKDIR /app

COPY --from=builder /app/target/release/homelab-cron-trigger /app/cron-trigger

CMD ["./cron-trigger"]