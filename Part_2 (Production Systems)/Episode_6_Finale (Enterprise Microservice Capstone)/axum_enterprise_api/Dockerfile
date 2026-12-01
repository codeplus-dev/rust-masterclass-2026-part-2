# Stage 1: Optimized Release Builder
FROM rust:1.82-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release

# Stage 2: Minimal Cloud Runtime (< 90MB)
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/axum_enterprise_api /app/axum_enterprise_api
COPY --from=builder /app/migrations /app/migrations
EXPOSE 3000
CMD ["/app/axum_enterprise_api"]
