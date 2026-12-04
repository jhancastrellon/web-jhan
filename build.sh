#!/usr/bin/env sh
# Compila el Worker. Instala Rust si el entorno de build no lo trae (Cloudflare Workers Builds).
set -eu
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
rustup target add wasm32-unknown-unknown
command -v worker-build >/dev/null 2>&1 || cargo install -q --locked worker-build
worker-build --release
