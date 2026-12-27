FROM rust:1.100.1-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --bin pragya-api --locked

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates wget && rm -rf /var/lib/apt/lists/*
RUN useradd --system --no-create-home --uid 10001 pragya

COPY --from=builder /app/target/release/pragya-api /usr/local/bin/pragya-api

USER pragya
EXPOSE 8080
CMD ["pragya-api"]
