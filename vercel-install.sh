#!/usr/bin/env bash
# Vercel's install command: Rust, the wasm target and the matching wasm-bindgen.
set -euo pipefail
cd "$(dirname "$0")"

curl https://sh.rustup.rs -sSf | sh -s -- -y --default-toolchain none --profile minimal
export PATH="$HOME/.cargo/bin:$PATH"
rustup toolchain install # The one in rust-toolchain.toml

version=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)
name="wasm-bindgen-$version-x86_64-unknown-linux-musl"
curl -fsSL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version/$name.tar.gz" | tar -xz
mv "$name/wasm-bindgen" "$HOME/.cargo/bin/"
rm -rf "$name"
