# syntax=docker/dockerfile:1
FROM rust:1.97-bookworm AS builder
WORKDIR /service
COPY Cargo.toml Cargo.lock build.rs ./
COPY migrations ./migrations
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/service/target \
    cargo build --locked --release && cp target/release/popcornscan-api /usr/local/bin/popcornscan-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/bin/popcornscan-api /usr/local/bin/
USER 65534:65534
EXPOSE 8080
CMD ["popcornscan-api"]
