#!/usr/bin/env bash
# Build Obscura release artifacts for every supported target.
#
# Native targets (Apple) build directly via rustup; everything else uses
# `cross` (Docker-backed cross-compilation). Each target produces:
#
#   - obscura-<tag>-<target>.{tar.gz | zip}   ─ CLI binary + LICENSE + README
#   - obscura.<target>.node                    ─ napi addon cdylib (when applicable)
#
# WASM is built once via `wasm-pack` (architecture-independent).
#
# Usage: ./build.sh <tag>
#   tag: e.g. v0.1.0

set -euo pipefail

TAG="${1:?usage: build.sh <tag>}"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
DIST="$ROOT/dist"

mkdir -p "$DIST"
rm -f "$DIST"/*.tar.gz "$DIST"/*.zip "$DIST"/*.node "$DIST"/SHA256SUMS*.txt

CARGO="$HOME/.cargo/bin/cargo"
CROSS="$HOME/.cargo/bin/cross"

# Target ↔ (host-tool, dylib-extension)
#   host-tool: "cargo" (native) | "cross" (Docker)
#   dylib-ext: dylib | so | dll
declare -a TARGETS=(
    "aarch64-apple-darwin       cargo  dylib"
    "x86_64-apple-darwin        cargo  dylib"
    "x86_64-unknown-linux-gnu   cross  so"
    "aarch64-unknown-linux-gnu  cross  so"
    "x86_64-unknown-linux-musl  cross  so"
    "aarch64-unknown-linux-musl cross  so"
    "x86_64-pc-windows-gnu      cross  dll"
)

stage_unix() {
    local target="$1" stage="obscura-${TAG}-$1"
    rm -rf "$DIST/$stage"
    mkdir -p "$DIST/$stage"
    cp "target/$target/release/obscura" "$DIST/$stage/"
    cp LICENSE README.md "$DIST/$stage/"
    (cd "$DIST" && tar czf "$stage.tar.gz" "$stage")
    rm -rf "$DIST/$stage"
}

stage_windows() {
    local target="$1" stage="obscura-${TAG}-$1"
    rm -rf "$DIST/$stage"
    mkdir -p "$DIST/$stage"
    cp "target/$target/release/obscura.exe" "$DIST/$stage/"
    cp LICENSE README.md "$DIST/$stage/"
    (cd "$DIST" && zip -qr "$stage.zip" "$stage")
    rm -rf "$DIST/$stage"
}

stage_napi() {
    local target="$1" ext="$2"
    local src
    if [ "$ext" = "dll" ]; then
        src="target/$target/release/obscura_napi.dll"
    else
        src="target/$target/release/libobscura_napi.$ext"
    fi
    if [ -f "$src" ]; then
        cp "$src" "$DIST/obscura.$target.node"
    fi
}

build_target() {
    local target="$1" tool="$2" ext="$3"
    echo
    echo "──────── $target ($tool) ────────"

    if [ "$tool" = "cargo" ]; then
        "$CARGO" build -p obscura-cli --release --target "$target"
        "$CARGO" build -p obscura-napi --release --target "$target"
    else
        "$CROSS" build -p obscura-cli --release --target "$target"
        "$CROSS" build -p obscura-napi --release --target "$target"
    fi

    if [[ "$target" == *windows* ]]; then
        stage_windows "$target"
    else
        stage_unix "$target"
    fi
    stage_napi "$target" "$ext"
}

build_wasm() {
    echo
    echo "──────── wasm32-unknown-unknown ────────"
    if ! command -v wasm-pack >/dev/null 2>&1; then
        echo "wasm-pack not on PATH — installing"
        "$CARGO" install wasm-pack --quiet
    fi
    (
        cd "$ROOT/crates/obscura-wasm"
        rm -rf pkg-web pkg-node
        wasm-pack build --target web    --release --out-dir pkg-web
        wasm-pack build --target nodejs --release --out-dir pkg-node
    )
    local stage="obscura-${TAG}-wasm"
    rm -rf "$DIST/$stage"
    mkdir -p "$DIST/$stage/web" "$DIST/$stage/nodejs"
    cp -R "$ROOT/crates/obscura-wasm/pkg-web/"*  "$DIST/$stage/web/"
    cp -R "$ROOT/crates/obscura-wasm/pkg-node/"* "$DIST/$stage/nodejs/"
    cp "$ROOT/LICENSE" "$ROOT/README.md" "$DIST/$stage/"
    (cd "$DIST" && tar czf "$stage.tar.gz" "$stage")
    rm -rf "$DIST/$stage"
}

cd "$ROOT"
for row in "${TARGETS[@]}"; do
    # shellcheck disable=SC2086
    set -- $row
    build_target "$1" "$2" "$3"
done

build_wasm

echo
echo "──────── SHA-256 sums ────────"
(cd "$DIST" && shasum -a 256 obscura-*.tar.gz obscura-*.zip obscura.*.node 2>/dev/null | tee SHA256SUMS.txt)

echo
ls -lh "$DIST"
