# 🦀 Bootcamp Rust: imagen única para Docker Compose y Dev Container
# Versiones exactas, con 7 días o más desde su publicación.

FROM node:24.23.0-bookworm-slim AS node
FROM ghcr.io/astral-sh/uv:0.13.14 AS uv

FROM rust:1.99.1-slim-bookworm

LABEL maintainer="ergrato-dev"
LABEL description="Bootcamp Rust Zero to Hero - Entorno de desarrollo"

# python3-dev: tests de PyO3 (sem. 20 y 25). libclang-dev: bindgen (sem. 20).
# linux-perf: flamegraph (sem. 23)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    less \
    libclang-dev \
    libssl-dev \
    linux-perf \
    pkg-config \
    python3-dev \
    tree \
    vim \
    && rm -rf /var/lib/apt/lists/*

# Node y pnpm: napi-rs y WebAssembly (sem. 20, 22 y 25)
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/corepack /usr/local/lib/node_modules/corepack
RUN ln -s ../lib/node_modules/corepack/dist/corepack.js /usr/local/bin/corepack \
    && corepack enable pnpm

# uv: Python sin pip (maturin en sem. 20 y 25)
COPY --from=uv /uv /uvx /usr/local/bin/

# Componentes y targets declarados en rust-toolchain.toml
COPY rust-toolchain.toml /tmp/toolchain/
RUN cd /tmp/toolchain && rustup toolchain install && rm -rf /tmp/toolchain

RUN cargo install --locked cargo-audit@0.22.2 \
    && cargo install --locked cargo-expand@1.0.129 \
    && cargo install --locked bacon@3.26.0 \
    && cargo install --locked cbindgen@0.29.3 \
    && cargo install --locked wasm-pack@0.15.1 \
    && cargo install --locked flamegraph@0.6.14 \
    && rm -rf /usr/local/cargo/registry /usr/local/cargo/git

# Usuario sin privilegios. Los volúmenes heredan el dueño de estas carpetas.
RUN useradd --create-home --uid 1000 --shell /bin/bash dev \
    && mkdir -p /workspace/target /usr/local/cargo/registry \
    && chown -R dev:dev /workspace /usr/local/cargo /usr/local/rustup

USER dev
RUN corepack install --global pnpm@11.29.0 \
    && uv tool install maturin==1.15.0
ENV PATH="/home/dev/.local/bin:${PATH}"

WORKDIR /workspace

CMD ["bash"]
