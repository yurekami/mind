FROM rust:1.93-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY . .
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/mind /usr/local/bin/mind
COPY --from=builder /app/public /app/public
COPY --from=builder /app/scripts /app/scripts
ENV DATA_DIR=/data
EXPOSE 3000
CMD ["mind"]
