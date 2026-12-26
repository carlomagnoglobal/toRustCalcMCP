# Multi-stage Dockerfile for toRustCalcMCP

# Stage 1: Builder
# Same Debian release as the runtime stage so glibc matches
FROM rust:slim-trixie AS builder

# The image can be some days behind the newest stable Rust
RUN rustup toolchain install stable --profile minimal && rustup default stable

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build the release binary
RUN cargo build --release --locked --bin toRustCalcMCP

# Stage 2: Runtime
FROM debian:trixie-slim

WORKDIR /app

# Install runtime dependencies (minimal)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/toRustCalcMCP /app/toRustCalcMCP

# The MIT license must accompany copies of the software
COPY LICENSE /app/LICENSE

# Set the entrypoint
ENTRYPOINT ["/app/toRustCalcMCP", "--mcp"]

# Labels for metadata
LABEL org.opencontainers.image.title="toRustCalcMCP"
LABEL org.opencontainers.image.description="Rust port of calc - exact-rational calculator as MCP server"
LABEL org.opencontainers.image.authors="Elis Javier Mendez Perez"
LABEL org.opencontainers.image.source="https://github.com/carlomagnoglobal/toRustCalcMCP"
LABEL org.opencontainers.image.version="0.9.1"
