#!/usr/bin/env bash
# Build libvillain_wear.so the way the 0.2.2-beta.1 Linux release was built (portable, x86-64-v2).
# Needs: podman, rustup with the toolchain from rust-toolchain.toml, a populated or online cargo registry.
# Usage: ./build.sh [cargo-target-dir]     (extra cargo args via CARGO_ARGS, e.g. CARGO_ARGS=--offline)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
target="${1:-$here/target-portable}"
mkdir -p "$target"
podman build -q -t vw-build:24.04 -f "$here/Containerfile" "$here" >/dev/null
podman run --rm --userns=keep-id --security-opt label=disable \
  -e HOME="$HOME" -e PATH="$HOME/.cargo/bin:/usr/bin:/bin" \
  -e RUSTFLAGS="-C target-cpu=x86-64-v2" -e CARGO_TARGET_DIR="$target" \
  -v "$HOME:$HOME" -v "$here:$here" -v "$target:$target" -w "$here" \
  vw-build:24.04 cargo build -q --release -p villain-wear ${CARGO_ARGS:-}
echo "$target/release/libvillain_wear.so"
