FROM rust:1-slim-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release --locked --bin rageops-radar --bin rageops-agent

FROM debian:bookworm-slim AS runtime

ENV MALLOC_ARENA_MAX=2

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -u 1000 -m -s /usr/sbin/nologin rageops

WORKDIR /app
COPY --from=builder /app/target/release/rageops-radar /usr/local/bin/rageops-radar
COPY --from=builder /app/target/release/rageops-agent /usr/local/bin/rageops-agent

RUN mkdir -p /app/data && chown -R 1000:1000 /app/data
USER 1000:1000

EXPOSE 8080
VOLUME ["/app/data"]

HEALTHCHECK --interval=30s --timeout=5s --retries=3 --start-period=15s \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1

ENTRYPOINT ["rageops-radar"]
CMD ["serve"]
