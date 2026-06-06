#!/usr/bin/env bash
# Cross-compile Obscura inside a rust:1.96 Linux container.
#
# Builds CLI + napi cdylib for each Linux/Windows target. WASM and macOS
# binaries are produced natively on the host (separate script paths).
#
# Usage: ./docker-build.sh
#
# Outputs land in dist/.

set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"

cd "$ROOT"

# Targets to build inside the linux container.
LINUX_TARGETS=(
    x86_64-unknown-linux-gnu
    aarch64-unknown-linux-gnu
    x86_64-unknown-linux-musl
    aarch64-unknown-linux-musl
)
WINDOWS_TARGET=x86_64-pc-windows-gnu

mkdir -p "$ROOT/dist"

# Single container build via heredoc — installs rustup targets, apt cross-libs,
# builds, copies artifacts to /work/dist (volume-mapped to host dist/).
docker run --rm --platform linux/amd64 \
    -v "$ROOT:/work" \
    -w /work \
    -e CARGO_TARGET_DIR=/work/target \
    rust:1.96-bookworm \
    bash -euo pipefail -c '
        echo "──── installing cross-libs ────"
        apt-get update -qq
        apt-get install -y --no-install-recommends \
            gcc-aarch64-linux-gnu \
            gcc-x86-64-linux-gnu \
            musl-tools \
            gcc-mingw-w64-x86-64 \
            zip >/dev/null

        # cross compilation env for each target
        cat > /root/.cargo/config.toml <<CONF
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"

[target.aarch64-unknown-linux-musl]
linker = "aarch64-linux-musl-gcc"

[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
CONF

        # aarch64-musl: install the static cross-toolchain
        apt-get install -y --no-install-recommends \
            wget xz-utils >/dev/null
        # musl-cross from musl.cc — small static toolchain for aarch64
        if [ ! -f /opt/aarch64-linux-musl-cross/bin/aarch64-linux-musl-gcc ]; then
            wget -q https://musl.cc/aarch64-linux-musl-cross.tgz -O /tmp/aarch64-musl.tgz
            tar -xzf /tmp/aarch64-musl.tgz -C /opt/
            rm /tmp/aarch64-musl.tgz
        fi
        export PATH="/opt/aarch64-linux-musl-cross/bin:$PATH"

        for target in '"${LINUX_TARGETS[@]}"' '"$WINDOWS_TARGET"'; do
            echo
            echo "──── $target ────"
            rustup target add "$target"
            cargo build -p obscura-cli  --release --target "$target"
            cargo build -p obscura-napi --release --target "$target"
        done
    '

echo "──── docker build done ────"
