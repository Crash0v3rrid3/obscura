#!/usr/bin/env bash
# Run INSIDE a rust:1.96-bookworm container running NATIVELY (linux/arm64 on
# our M-series host). Builds CLI + napi for each Linux/Windows target via
# native arm64 cargo cross-compiling outward.
set -euo pipefail

ARM64_NATIVE=(
    aarch64-unknown-linux-gnu
    aarch64-unknown-linux-musl
)
CROSS_TARGETS=(
    x86_64-unknown-linux-gnu
    x86_64-unknown-linux-musl
    x86_64-pc-windows-gnu
)

echo "──── installing cross-libs ────"
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    gcc-x86-64-linux-gnu \
    libc6-dev-amd64-cross \
    musl-tools \
    gcc-mingw-w64-x86-64 \
    wget xz-utils zip >/dev/null

mkdir -p /root/.cargo
cat > /root/.cargo/config.toml <<'CONF'
[target.x86_64-unknown-linux-gnu]
linker = "x86_64-linux-gnu-gcc"

[target.x86_64-unknown-linux-musl]
linker = "x86_64-linux-musl-gcc"

[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
ar = "x86_64-w64-mingw32-ar"
CONF

# Force cargo to use the cross-linkers via env vars (the most reliable mechanism
# — overrides any project-level .cargo/config.toml).
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=x86_64-linux-musl-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc

# cc-rs build scripts need explicit CC_<target> env vars.
export CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc
export CXX_x86_64_unknown_linux_gnu=x86_64-linux-gnu-g++
export AR_x86_64_unknown_linux_gnu=x86_64-linux-gnu-ar

export CC_x86_64_unknown_linux_musl=x86_64-linux-musl-gcc
export CXX_x86_64_unknown_linux_musl=x86_64-linux-musl-g++
export AR_x86_64_unknown_linux_musl=x86_64-linux-musl-ar

export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar

# x86_64-musl needs a static cross-toolchain (apt's musl-tools is for the host
# arch only). Pull a small precompiled one.
if [ ! -d /opt/x86_64-linux-musl-cross ]; then
    echo "──── fetching x86_64-linux-musl-cross ────"
    wget -q https://musl.cc/x86_64-linux-musl-cross.tgz -O /tmp/m.tgz
    tar -xzf /tmp/m.tgz -C /opt/
    rm /tmp/m.tgz
fi
export PATH="/opt/x86_64-linux-musl-cross/bin:$PATH"

build_for() {
    local target="$1" label="$2"
    echo
    echo "──── $target ($label) ────"
    rustup target add "$target"
    # CLI always.
    cargo build -p obscura-cli --release --target "$target"
    # napi cdylib: musl targets can't produce cdylib; Windows needs libnode.dll
    # which isn't shipped with the cross-toolchain. Skip both.
    if [[ "$target" != *musl* && "$target" != *windows* ]]; then
        cargo build -p obscura-napi --release --target "$target"
    fi
}

for target in "${ARM64_NATIVE[@]}"; do
    build_for "$target" "native arm64"
done

for target in "${CROSS_TARGETS[@]}"; do
    build_for "$target" "cross from arm64"
done

echo
echo "──── docker-side build complete ────"
