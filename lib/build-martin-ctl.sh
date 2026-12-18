#!/usr/bin/env bash
# Build the Rust martin-ctl helper and place the release binary inside the
# installed skill reference directory. Requires cargo/rustc.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE="$ROOT/tools/martin-ctl"
OUT_DIR="$ROOT/skills/martin/martin-references/scripts"
OUT="$OUT_DIR/martin-ctl"

if ! command -v cargo >/dev/null 2>&1 && [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "FATAL: Rust/Cargo is required to build martin-ctl (https://rustup.rs)" >&2
  exit 2
fi
[ -f "$CRATE/Cargo.toml" ] || { echo "FATAL: $CRATE/Cargo.toml not found" >&2; exit 2; }

cd "$CRATE"
BIN=""
if [ "$(uname -s)" = "Linux" ] && ! command -v cc >/dev/null 2>&1; then
  if command -v rustup >/dev/null 2>&1 && rustup target list --installed 2>/dev/null | grep -qx 'x86_64-unknown-linux-musl'; then
    export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
    cargo build --release --locked --quiet --target x86_64-unknown-linux-musl
    BIN="$CRATE/target/x86_64-unknown-linux-musl/release/martin-ctl"
  else
    echo "FATAL: no C linker (cc) found. Install gcc/clang or run: rustup target add x86_64-unknown-linux-musl" >&2
    exit 2
  fi
else
  cargo build --release --locked --quiet
  BIN="$CRATE/target/release/martin-ctl"
fi

[ -x "$BIN" ] || { echo "FATAL: expected built binary at $BIN" >&2; exit 2; }
mkdir -p "$OUT_DIR"
cp "$BIN" "$OUT"
chmod +x "$OUT"
