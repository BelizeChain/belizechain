# ─────────────────────────────────────────────────────────
# BelizeChain Node — Multi-stage Production Dockerfile
# ─────────────────────────────────────────────────────────

# Stage 1: Build the node binary
FROM paritytech/ci-linux:production AS builder

WORKDIR /build

# Cargo's `[env]` section only sets variables that are not already present, so
# the image provides its own toolchain paths here instead of rewriting the
# tracked `.cargo/config.toml`. `TMPDIR` points inside the build context because
# the tracked config keeps a machine-local value for local builds.
ENV LLVM_CONFIG_PATH=/usr/bin/llvm-config-14 \
    LIBCLANG_PATH=/usr/lib/llvm-14/lib \
    TMPDIR=/tmp/belizechain-tmp

RUN mkdir -p "$TMPDIR"

# Copy entire workspace (filtered by .dockerignore)
COPY . .

# `CARGO_FEATURES` MUST be set to match the target chain. A testnet image needs
# `testnet-fast-epoch` (BabeEpochDuration = 300); building without it silently
# embeds the 14,400-slot mainnet epoch, which permanently halts block import on a
# fast-epoch chain — that defect killed the previous testnet chain. Mainnet
# builds leave this empty. Keep in sync with `scripts/build-runtime-blob.sh`.
ARG CARGO_FEATURES=""

# Build optimised release binary
RUN set -eux; \
    if [ -n "$CARGO_FEATURES" ]; then \
        cargo build --release --package belizechain-node --features "$CARGO_FEATURES"; \
    else \
        cargo build --release --package belizechain-node; \
    fi; \
    # Strip debug symbols to shrink binary (~50 %)
    strip /build/target/release/belizechain-node

# Public testnet specs must be supplied explicitly at runtime.


# Stage 2: Minimal runtime image
FROM debian:bookworm-slim

LABEL maintainer="BelizeChain Core Team <dev@belizechain.org>" \
      org.opencontainers.image.source="https://github.com/BelizeChain/belizechain" \
      org.opencontainers.image.description="BelizeChain sovereign blockchain node"

# Runtime dependencies only.
# Package versions are deliberately unpinned: a `pkg=version` pin breaks the
# build the day Debian ships an update, and the builder stage runs
# `apt-get upgrade` for the OS-level fixes. DL3008 is suppressed for that reason.
# hadolint ignore=DL3008
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
      ca-certificates libssl3 curl && \
    rm -rf /var/lib/apt/lists/*

# Copy the compiled binary and chain spec
COPY --from=builder /build/target/release/belizechain-node /usr/local/bin/belizechain-node

# Non-root user
RUN useradd -m -u 1000 -U -s /bin/sh -d /data belizechain && \
    mkdir -p /data /etc/belizechain && \
    chown -R belizechain:belizechain /data /etc/belizechain

# Numeric UID:GID — same ids useradd assigned above; numeric form is
# resolvable without /etc/passwd (hadolint DL3066).
USER 1000:1000

# P2P | RPC (legacy) | RPC (unified) | Prometheus
EXPOSE 30333 9933 9944 9615

VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=10s --start-period=60s --retries=3 \
    CMD ["curl", "-sf", "-X", "POST", "-H", "Content-Type: application/json", \
        "-d", "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"system_health\",\"params\":[]}", \
        "http://localhost:9944"]

ENTRYPOINT ["belizechain-node"]
