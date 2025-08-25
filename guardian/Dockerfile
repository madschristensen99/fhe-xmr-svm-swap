FROM rust:1.72-slim

WORKDIR /app

# Install system dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libudev-dev \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock ./
COPY solana-program/ ./solana-program/
COPY guardian/ ./guardian/

# Build the application
WORKDIR /app/guardian
RUN cargo build --release

# Runtime image
FROM debian:bullseye-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=0 /app/guardian/target/release/guardian /usr/local/bin/

ENTRYPOINT ["guardian"]