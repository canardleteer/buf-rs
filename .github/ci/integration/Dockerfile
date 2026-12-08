# Integration image — build context is staged by CI, run-integration-docker.sh, or cargo xtask image
# (rust-toolchain.toml, this Cargo.toml, entrypoint.sh, examples *.rs + proto/).
# Do not COPY path-src: crates-io-publish may run this file from a feature
# checkout while the workflow YAML (and staging) still come from main.
# Path-preinstall bind-mounts workspace members at run (`cargo xtask image`).
#
# RUST_DOCKER_TAG comes from rust-toolchain.toml via
# rust-docker-tag-from-toolchain.sh (`stable` → slim-bookworm).
# Callers set it so the base image is not hardcoded here.
ARG RUST_DOCKER_TAG=slim-bookworm
FROM rust:${RUST_DOCKER_TAG}

RUN apt-get update \
    && apt-get install -y --no-install-recommends bash ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY rust-toolchain.toml ./
# Channel + components come from rust-toolchain.toml (directory override); no rustup default.

COPY Cargo.toml ./
COPY buf_lint.rs protoc_with_buf_plugins.rs ./
COPY proto ./proto/

ARG TEST_RUST_TOOLCHAIN
ENV RUSTUP_TOOLCHAIN=${TEST_RUST_TOOLCHAIN}

# Prefetch crates.io deps that do not depend on TEST_CRATE_VERSION (buf-tools is added at runtime).
RUN if [ -n "$RUSTUP_TOOLCHAIN" ]; then \
        rustup toolchain install --profile minimal -- "$RUSTUP_TOOLCHAIN"; \
    fi \
    && cargo fetch

COPY entrypoint.sh ./
RUN chmod +x entrypoint.sh

ENTRYPOINT ["/app/entrypoint.sh"]
