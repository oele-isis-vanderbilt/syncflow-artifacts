# =============================================================================
# Multi-stage Dockerfile for syncflow-artifacts
#
# Builds:
#   1. Rust binary (syncflow-artifacts)
#   2. SvelteKit frontend (web/build/)
#
# Default CMD: orchestrator (uses dispatcher mode from config)
# =============================================================================

# -----------------------------------------------------------------------------
# Stage 1: Rust Builder
# - Builds the release binary
# -----------------------------------------------------------------------------
FROM rust:1.98-bookworm AS rust-builder

WORKDIR /app

# Install build dependencies; 
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    build-essential \ 
    lsb-release wget software-properties-common gnupg \
    && rm -rf /var/lib/apt/lists/* 

ARG LLVM_VERSION=22

# clang++ is needed for webrtc builds
RUN wget https://apt.llvm.org/llvm.sh \
    && chmod +x llvm.sh \
    && ./llvm.sh ${LLVM_VERSION} \
    && rm llvm.sh \
    && clang++-${LLVM_VERSION} --version

ENV CC=clang-22 \
    CXX=clang++-22 \
    LIBCLANG_PATH=/usr/lib/llvm-22/lib

# Copy Cargo files first for dependency caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
RUN mkdir -p src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual source code
COPY src ./src

# Build the release binary
RUN touch src/main.rs && cargo build --release

# -----------------------------------------------------------------------------
# Stage 2: Node Builder
# - Builds the SvelteKit frontend
# -----------------------------------------------------------------------------
FROM node:22-bookworm-slim AS web-builder

WORKDIR /app/web

# Install pnpm
RUN corepack enable && corepack prepare pnpm@latest --activate

# Copy web package files for dependency caching
COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml* ./

# Install dependencies
RUN pnpm install --frozen-lockfile

# Copy web source (bindings are already committed to the repo)
COPY web/ ./

# Build the SvelteKit app (static adapter outputs to build/)
# Run vite build directly, skipping typegen since bindings are pre-committed
RUN pnpm exec vite build

# -----------------------------------------------------------------------------
# Stage 3: Runtime
# - Minimal image with binary and web assets
# -----------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user for security
RUN useradd --create-home --shell /bin/bash appuser

# Copy the binary from rust-builder
COPY --from=rust-builder /app/target/release/syncflow-artifacts /usr/local/bin/syncflow-artifacts

# Copy the web build from web-builder
COPY --from=web-builder /app/web/build /app/web/build

# Copy config example as reference (user mounts actual config)
COPY config.toml.example /app/config.toml.example

# Set ownership
RUN chown -R appuser:appuser /app

USER appuser

# Expose the default server port
EXPOSE 3000

# Default: run orchestrator with dispatcher mode (configured in config.toml)
# Override with: docker run <image> server | orchestrator | room | stream-worker
CMD ["syncflow-artifacts", "orchestrator"]
