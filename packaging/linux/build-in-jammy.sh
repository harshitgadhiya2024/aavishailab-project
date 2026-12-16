#!/usr/bin/env bash
#
# Builds the Linux .deb on Ubuntu 22.04 (glibc 2.35), so it installs on
# Ubuntu 22.04+, Debian 12+ and the other distributions of that age.
# Built on 24.04 the package required glibc 2.39 and refused to install
# anywhere older than Ubuntu 24.04.
#
#   ./packaging/linux/build-in-jammy.sh <version>
#
# Run it on an Ubuntu 24.04 machine with Docker (the CI runner, or any
# 24.04 desktop). The one thing 22.04 can't supply is new enough PipeWire
# *headers*: the libspa crate (via xcap's Wayland capture) is written
# against PipeWire >= 0.3.65 and doesn't compile against jammy's 0.3.48
# ("no field `flags` on type `spa_video_info_raw`"). So the headers come
# from this 24.04 host and everything else, including the library the
# binary links to (same soname, libpipewire-0.3.so.0), from 22.04.
set -euo pipefail

VERSION="${1:?usage: build-in-jammy.sh <version>}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
HEADERS="$REPO_ROOT/build/pipewire-headers"

echo "==> PipeWire headers from this host ($(. /etc/os-release && echo "$PRETTY_NAME"))"
rm -rf "$HEADERS" && mkdir -p "$HEADERS/debs"
(cd "$HEADERS/debs" && { apt-get download libpipewire-0.3-dev libspa-0.2-dev 2>/dev/null ||
    { sudo apt-get update -qq && apt-get download libpipewire-0.3-dev libspa-0.2-dev; }; })
for deb in "$HEADERS"/debs/*.deb; do dpkg-deb -x "$deb" "$HEADERS/root"; done

docker run --rm \
    -v "$REPO_ROOT":/repo -w /repo \
    -e AAVISHIELD_ADMIN_URL -e AAVISHIELD_PORTAL_URL \
    -e CARGO_HOME=/repo/build/cargo-home \
    ubuntu:22.04 bash -euo pipefail -c '
        export DEBIAN_FRONTEND=noninteractive
        apt-get update -qq
        apt-get install -y -qq --no-install-recommends \
            ca-certificates curl build-essential pkg-config libssl-dev \
            libgtk-3-dev libayatana-appindicator3-dev libxkbcommon-dev \
            libxkbcommon-x11-dev libxcb1-dev libxcb-render0-dev \
            libxcb-shape0-dev libxcb-xfixes0-dev libwayland-dev libxdo-dev \
            libpipewire-0.3-dev libdbus-1-dev libclang-dev clang libgbm-dev \
            libegl1-mesa-dev dpkg-dev fakeroot >/dev/null

        # Newer headers, jammy library: pkg-config files that point the
        # include path at the 24.04 headers and the library path at the
        # system one.
        H=/repo/build/pipewire-headers/root/usr
        PC=/repo/build/pipewire-headers/pkgconfig
        mkdir -p "$PC"
        for pc in libpipewire-0.3 libspa-0.2; do
            sed -e "s|^includedir=.*|includedir=$H/include|" \
                -e "s|^libdir=.*|libdir=/usr/lib/x86_64-linux-gnu|" \
                "$H/lib/x86_64-linux-gnu/pkgconfig/$pc.pc" > "$PC/$pc.pc"
        done
        export PKG_CONFIG_PATH="$PC"

        curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal >/dev/null
        . "$CARGO_HOME/env"
        ./packaging/linux/build-rust.sh "'"$VERSION"'"
        chown -R '"$(id -u):$(id -g)"' /repo/dist /repo/build
    '

echo "==> glibc the binary needs (must be <= 2.35):"
if command -v objdump >/dev/null; then
    objdump -T "$REPO_ROOT/build/linux-rust/root/opt/aavishield/aavishield-agent" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1
fi
