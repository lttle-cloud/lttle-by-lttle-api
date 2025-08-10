FROM rust:1.88-slim-bullseye AS builder

RUN apt-get update -qq && \
    DEBIAN_FRONTEND=noninteractive \
    apt-get install --no-install-recommends -y \
        pkg-config \
        libssl-dev \
        libpq-dev  \
        ca-certificates && \
    apt-get clean && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN cargo fetch --locked

COPY . .

ENV SQLX_OFFLINE=true
RUN cargo build --release --locked
RUN strip target/release/lttle-by-lttle-api

FROM debian:bullseye-slim AS runtime

RUN apt-get update -qq && \
    apt-get install --no-install-recommends -y \
        ca-certificates \
        libpq5 && \
    apt-get clean && rm -rf /var/lib/apt/lists/*
    
WORKDIR /app
COPY --from=builder /app/target/release/lttle-by-lttle-api /usr/local/bin/app    
COPY migrations ./migrations

ENV RUST_LOG=info

CMD ["app"]