#!/usr/bin/env bash
# Build the wasm package via wasm-pack and (optionally) run wasm-opt -Oz.
#
# Outputs:
#   pkg/                          (wasm-pack web target — default)
#   pkg-node/                     (wasm-pack nodejs target, when --node passed)
#   pkg/obfuscator_wasm_bg.opt.wasm  (only if `wasm-opt` is on PATH)
#
# Usage:
#   ./build-wasm.sh           # web target
#   ./build-wasm.sh --node    # nodejs target
#   ./build-wasm.sh --all     # both
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

PKG_NAME="rust-javascript-obfuscator-wasm"

build_target() {
    local target="$1"
    local out_dir="$2"
    echo "==> wasm-pack build --target $target --release --out-dir $out_dir --out-name obfuscator_wasm"
    wasm-pack build \
        --target "$target" \
        --release \
        --out-dir "$out_dir" \
        --out-name obfuscator_wasm \
        -- --no-default-features --features console_error_panic_hook
}

run_wasm_opt() {
    local out_dir="$1"
    local in_file="$out_dir/obfuscator_wasm_bg.wasm"
    local out_file="$out_dir/obfuscator_wasm_bg.opt.wasm"
    if command -v wasm-opt >/dev/null 2>&1; then
        echo "==> wasm-opt -Oz -o $out_file $in_file"
        wasm-opt -Oz -o "$out_file" "$in_file"
        # Replace the original with the optimized blob so downstream consumers
        # (and the generated JS glue) pick it up transparently.
        mv "$out_file" "$in_file"
    else
        echo "wasm-opt not found on PATH; skipping size optimization."
        echo "Install binaryen (https://github.com/WebAssembly/binaryen) for -Oz."
    fi
}

if ! command -v wasm-pack >/dev/null 2>&1; then
    echo "error: wasm-pack not found on PATH." >&2
    echo "Install with: cargo install wasm-pack" >&2
    exit 1
fi

mode="${1:-web}"
case "$mode" in
    web)
        build_target web pkg
        run_wasm_opt pkg
        ;;
    --node|node|nodejs)
        build_target nodejs pkg-node
        run_wasm_opt pkg-node
        ;;
    --all|all)
        build_target web pkg
        run_wasm_opt pkg
        build_target nodejs pkg-node
        run_wasm_opt pkg-node
        ;;
    *)
        echo "unknown mode: $mode (expected: web | node | all)" >&2
        exit 1
        ;;
esac

echo "==> done. Generated package name: $PKG_NAME (see pkg/package.json)."
