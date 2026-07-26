FROM rust:1.80-alpine as builder
RUN apk add --no-libc-dev musl-dev gcc
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release
FROM alpine:latest
RUN apk --no-cache add ca-certificates tzdata
ENV TZ=America/Lima
WORKDIR /app
COPY --from=builder /app/target/release/homelab-cron-trigger /app/cron-trigger
CMD ["./cron-trigger"]