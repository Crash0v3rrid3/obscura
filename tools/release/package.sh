#!/usr/bin/env bash
# Package built binaries into release artifacts.
set -euo pipefail
TAG="${1:?usage: package.sh <tag>}"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
DIST="$ROOT/dist"

mkdir -p "$DIST"
rm -f "$DIST"/*.tar.gz "$DIST"/*.zip "$DIST"/*.node "$DIST"/SHA256SUMS.txt

cd "$ROOT"

# (target, dylib-ext, cli-suffix)
ENTRIES=(
    "aarch64-apple-darwin       dylib  "
    "x86_64-apple-darwin        dylib  "
    "aarch64-unknown-linux-gnu  so     "
    "x86_64-unknown-linux-gnu   so     "
    "aarch64-unknown-linux-musl -      "
    "x86_64-unknown-linux-musl  -      "
    "x86_64-pc-windows-gnu      -      .exe"
)

for row in "${ENTRIES[@]}"; do
    # shellcheck disable=SC2086
    set -- $row
    target="$1"; ext="$2"; suffix="${3:-}"
    stage="obscura-${TAG}-${target}"

    rm -rf "$DIST/$stage"
    mkdir -p "$DIST/$stage"
    cp "target/${target}/release/obscura${suffix}" "$DIST/$stage/"
    cp LICENSE README.md "$DIST/$stage/"

    if [[ "$target" == *windows* ]]; then
        (cd "$DIST" && zip -qr "$stage.zip" "$stage")
    else
        (cd "$DIST" && tar czf "$stage.tar.gz" "$stage")
    fi
    rm -rf "$DIST/$stage"

    # napi cdylib (when built for this target).
    if [ "$ext" != "-" ]; then
        if [[ "$target" == *windows* ]]; then
            src="target/${target}/release/obscura_napi.dll"
        else
            src="target/${target}/release/libobscura_napi.${ext}"
        fi
        if [ -f "$src" ]; then
            cp "$src" "$DIST/obscura.${target}.node"
        fi
    fi
done

# WASM packaging.
stage="obscura-${TAG}-wasm"
rm -rf "$DIST/$stage"
mkdir -p "$DIST/$stage/web" "$DIST/$stage/nodejs"
cp -R "$ROOT/crates/obscura-wasm/pkg-web/"*  "$DIST/$stage/web/"
cp -R "$ROOT/crates/obscura-wasm/pkg-node/"* "$DIST/$stage/nodejs/"
cp "$ROOT/LICENSE" "$ROOT/README.md" "$DIST/$stage/"
(cd "$DIST" && tar czf "$stage.tar.gz" "$stage")
rm -rf "$DIST/$stage"

echo
echo "──── checksums ────"
(cd "$DIST" && shasum -a 256 obscura-*.tar.gz obscura-*.zip obscura.*.node 2>/dev/null | tee SHA256SUMS.txt)

echo
ls -lh "$DIST"
