#!/usr/bin/env bash
#
# Builds a Linux .deb (and a portable .tar.gz) for the Rust Aavishield
# connector (services/endpoint-agent). It replaced build.sh, the removed
# Python connector's builder — every "build.sh" mention below points at that
# script in git history.
#
#   ./packaging/linux/build-rust.sh [version]
#
# Needs a real Rust toolchain plus the desktop-UI system headers the
# connector's GUI/tray/screen-capture link against — the same set
# Dockerfile.build and CI's rust-test-endpoint-agent job install. Easiest
# run inside that image:
#
#   docker build -f services/endpoint-agent/Dockerfile.build \
#     -t aavishield-agent-build services/endpoint-agent
#   docker run --rm -v "$PWD":/repo -w /repo aavishield-agent-build \
#     ./packaging/linux/build-rust.sh
#
set -euo pipefail

VERSION="${1:-1.0.0}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
AGENT_DIR="$REPO_ROOT/services/endpoint-agent"
BUILD_DIR="$REPO_ROOT/build/linux-rust"
ROOT_DIR="$BUILD_DIR/root"
OUT_DIR="$REPO_ROOT/dist"

ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
INSTALL_PREFIX="/opt/aavishield"

ADMIN_URL="${AAVISHIELD_ADMIN_URL:-https://api.aavishield.com}"
PORTAL_URL="${AAVISHIELD_PORTAL_URL:-https://employee.aavishield.com}"

echo "==> Building Aavishield Rust connector $VERSION for Linux ($ARCH)"
echo "    admin:  $ADMIN_URL"
echo "    portal: $PORTAL_URL"

rm -rf "$BUILD_DIR"
mkdir -p "$ROOT_DIR$INSTALL_PREFIX" "$ROOT_DIR/DEBIAN" "$ROOT_DIR/usr/lib/systemd/user" "$ROOT_DIR/usr/lib/systemd/system" "$OUT_DIR"

# ─── 1. Build the agent ───────────────────────────────────────────────────────
# AAVISHIELD_VERSION stamps into the binary via build.rs (see its own doc
# comment) — without this, config::AGENT_VERSION falls back to a fixed dev
# string that would make update.rs think an update is *always* available
# and loop forever redownloading itself, since the fallback never equals
# whatever version the manifest actually advertises.
echo "==> cargo build --release"
(cd "$AGENT_DIR" && AAVISHIELD_VERSION="$VERSION" cargo build --release)
AGENT_BUILD_BIN="$AGENT_DIR/target/release/aavishield-agent"
[[ -x "$AGENT_BUILD_BIN" ]] || { echo "!! build did not produce $AGENT_BUILD_BIN" >&2; exit 1; }
cp "$AGENT_BUILD_BIN" "$ROOT_DIR$INSTALL_PREFIX/aavishield-agent"
chmod 755 "$ROOT_DIR$INSTALL_PREFIX/aavishield-agent"

# ─── 2. systemd user unit ─────────────────────────────────────────────────────
# A user unit, not a system one — same reasoning as build.sh: the agent edits
# the desktop session's proxy settings. Environment= carries the deployment
# URLs; config::resolved_admin_url()/resolved_portal_url() already check
# these exact env var names before falling back to the compiled-in defaults,
# so — unlike build.sh's Python source-stamping step — nothing about the
# binary itself needs to change per deployment.
cat > "$ROOT_DIR/usr/lib/systemd/user/aavishield-agent.service" <<UNIT
[Unit]
Description=Aavishield security agent (Rust)
After=network-online.target

[Service]
Type=simple
Environment=AAVISHIELD_ADMIN_URL=$ADMIN_URL
Environment=AAVISHIELD_PORTAL_URL=$PORTAL_URL
ExecStart=$INSTALL_PREFIX/aavishield-agent
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
UNIT

# ─── 2b. Icons and app-menu launcher ──────────────────────────────────────────
# The Aavishield mark (packaging/icons/aavishield-<n>.png, generated from the
# brand favicon by packaging/make-icons.py) in the freedesktop hicolor theme,
# plus a .desktop entry so "Aavishield" appears in the app menu with that
# icon. Launching it while the agent already runs just brings its window to
# the front (single_instance.rs) — it never starts a second agent.
# StartupWMClass matches the window's app id set in main.rs, so the open
# window groups under this icon in the dock/taskbar.
# Auto-update: the agent runs as the signed-in person and can't install a
# .deb, so a root timer does (see src/linux_update.rs). Hourly, spread over
# 15 minutes so a fleet doesn't download together.
cat > "$ROOT_DIR/usr/lib/systemd/system/aavishield-updater.service" <<UNIT
[Unit]
Description=Aavishield agent update check
After=network-online.target
Wants=network-online.target

[Service]
Type=oneshot
ExecStart=$INSTALL_PREFIX/aavishield-agent --system-update
UNIT
cat > "$ROOT_DIR/usr/lib/systemd/system/aavishield-updater.timer" <<'UNIT'
[Unit]
Description=Hourly Aavishield agent update check

[Timer]
# Not Persistent: that fires a never-run timer the moment it is enabled,
# which is inside the very dpkg run that installed it, while apt holds its
# lock. The first check is 10 minutes after the timer starts instead.
OnActiveSec=10min
OnBootSec=5min
OnUnitActiveSec=1h
RandomizedDelaySec=15min

[Install]
WantedBy=timers.target
UNIT

for size in 48 128 256 512; do
    install -Dm644 "$REPO_ROOT/packaging/icons/aavishield-$size.png" \
        "$ROOT_DIR/usr/share/icons/hicolor/${size}x${size}/apps/aavishield-agent.png"
done
install -Dm644 /dev/stdin "$ROOT_DIR/usr/share/applications/aavishield-agent.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Aavishield
GenericName=Security agent
Comment=Secure today. Enable tomorrow.
Exec=$INSTALL_PREFIX/aavishield-agent
Icon=aavishield-agent
Terminal=false
Categories=Network;Security;
StartupWMClass=aavishield-agent
DESKTOP

# No CA-trust system unit here — see this script's header comment and
# packaging/macos/build-rust.sh's: the Rust connector doesn't install the CA
# into the system trust store yet (README's Scope section), so shipping a
# unit that claims to would be actively misleading.

# ─── 3. Debian metadata ───────────────────────────────────────────────────────
# Depends: is computed, not hand-listed. The connector's GUI/tray/screen-
# capture stack (eframe, tray-icon, xcap) dynamically links against the
# better part of GTK3 — `ldd` on the built binary runs to ~80 lines of
# transitive libraries. Hand-writing that list is exactly the kind of thing
# that silently goes stale the next time a dependency bump changes what's
# linked, and a Depends: line that's merely *incomplete* fails at install
# time on a clean machine in a way that never shows up on a dev box where
# every library already happens to be present — which is exactly how this
# was found: the first real `dpkg -i` into an actual clean Debian container
# failed with "libgbm.so.1: cannot open shared object file", because
# nothing in this script had ever told dpkg the package needed it.
# dpkg-shlibdeps resolves this correctly and minimally — it already
# collapses libgtk-3-0's own enormous transitive chain down to the ~10
# packages actually worth declaring, since apt pulls in the rest when it
# installs those. It needs a debian/control to run at all (a packaging-
# script-only quirk — it was written assuming a full `debian/` source
# tree, which this flat DEBIAN/ layout deliberately isn't), so a throwaway
# one is created just to satisfy that check.
echo "==> dpkg-shlibdeps (computing runtime library dependencies)"
SHLIBS_SCRATCH="$BUILD_DIR/shlibdeps-scratch"
mkdir -p "$SHLIBS_SCRATCH/debian"
cp "$ROOT_DIR$INSTALL_PREFIX/aavishield-agent" "$SHLIBS_SCRATCH/aavishield-agent"
cat > "$SHLIBS_SCRATCH/debian/control" <<'SCRATCH_CONTROL'
Source: aavishield-agent
Section: net
Priority: optional
Maintainer: Aavishield <support@aavishield.com>

Package: aavishield-agent
Architecture: any
Depends: ${shlibs:Depends}
Description: scratch control file — dpkg-shlibdeps needs one to run at all
SCRATCH_CONTROL
RUNTIME_DEPENDS=$(cd "$SHLIBS_SCRATCH" && dpkg-shlibdeps -O ./aavishield-agent 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
if [[ -z "$RUNTIME_DEPENDS" ]]; then
    echo "!! dpkg-shlibdeps produced no output — refusing to build a .deb with no Depends:" >&2
    echo "   (this would fail to link on a machine that doesn't happen to already have" >&2
    echo "   every library this binary needs, the exact bug this step exists to catch)" >&2
    exit 1
fi
echo "    Depends: $RUNTIME_DEPENDS"

INSTALLED_SIZE=$(du -sk "$ROOT_DIR$INSTALL_PREFIX" | cut -f1)
cat > "$ROOT_DIR/DEBIAN/control" <<CONTROL
Package: aavishield-agent
Version: $VERSION
Section: net
Priority: optional
Architecture: $ARCH
Maintainer: Aavishield <info@aavishailab.com>
Homepage: https://aavishield.com
Installed-Size: $INSTALLED_SIZE
Depends: $RUNTIME_DEPENDS, libnss3-tools
Recommends: wmctrl
Conflicts: aavishield-agent-rust
Replaces: aavishield-agent-rust
Description: Aavishield security agent. Secure today. Enable tomorrow.
 Local enforcement proxy that applies your organisation's web and
 malware policy to this device. Native binary, no bundled runtime.
CONTROL

# Enrollment for unattended installs — identical contract to build.sh's, so
# an existing MDM/provisioning script that already sets these two env vars
# before `dpkg -i` works unchanged against either package:
#   sudo AAVISHIELD_ENROLL_TOKEN=dse_... AAVISHIELD_ADMIN_URL=https://... \
#        dpkg -i aavishield-agent.deb
cat > "$ROOT_DIR/DEBIAN/postinst" <<'POSTINST'
#!/bin/bash
set -e
if [[ -n "${AAVISHIELD_ENROLL_TOKEN:-}" ]]; then
    mkdir -p /etc/aavishield
    printf '{"token":"%s","admin_url":"%s"}\n' \
        "$AAVISHIELD_ENROLL_TOKEN" "${AAVISHIELD_ADMIN_URL:-}" > /etc/aavishield/enroll.json
    chmod 644 /etc/aavishield/enroll.json
fi

# dpkg installs this root-owned, but the agent runs as the unprivileged
# desktop user via the --user unit below, and update.rs's
# download_and_swap() replaces its own binary in place — without this it
# would silently fail to write and auto-update would never actually apply,
# the identical failure mode build.sh's own postinst documents for Python.
if [[ -n "${SUDO_USER:-}" ]]; then
    chown -R "$SUDO_USER" /opt/aavishield 2>/dev/null || true
fi

systemctl --global enable aavishield-agent.service 2>/dev/null || true
systemctl daemon-reload 2>/dev/null || true
systemctl enable --now aavishield-updater.timer 2>/dev/null || true

# On an upgrade ($2 is the version being replaced), every signed-in person's
# agent is still the old program in memory: restart it into the new one.
if [[ -n "${2:-}" ]]; then
    for uid in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $1}'); do
        user=$(id -nu "$uid" 2>/dev/null) || continue
        runuser -u "$user" -- env XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" \
            sh -c 'systemctl --user daemon-reload; systemctl --user try-restart aavishield-agent.service' 2>/dev/null || true
    done
fi
gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || true
update-desktop-database -q /usr/share/applications 2>/dev/null || true
echo "Aavishield Rust connector installed. Start it with: systemctl --user start aavishield-agent"
exit 0
POSTINST
chmod 755 "$ROOT_DIR/DEBIAN/postinst"

cat > "$ROOT_DIR/DEBIAN/prerm" <<'PRERM'
#!/bin/bash
set -e
systemctl --global disable aavishield-agent.service 2>/dev/null || true
if [[ "${1:-}" == "remove" ]]; then
    systemctl disable --now aavishield-updater.timer 2>/dev/null || true
fi

# On removal (not on upgrade): the agent runs as each signed-in person's
# own --user service, so dpkg removing the files never stopped it. It
# kept running from the deleted binary with the desktop proxy still on
# 127.0.0.1:6118, and the moment it exited every browser lost the
# internet. Stop it, give the proxy back, and take the inspection CA out
# of the browsers' trust stores, for every signed-in user.
if [[ "${1:-}" == "remove" ]]; then
    for uid in $(loginctl list-users --no-legend 2>/dev/null | awk '{print $1}'); do
        user=$(id -nu "$uid" 2>/dev/null) || continue
        home=$(getent passwd "$user" | cut -d: -f6)
        bus="unix:path=/run/user/$uid/bus"
        as_user() { runuser -u "$user" -- env HOME="$home" XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="$bus" "$@"; }
        as_user systemctl --user stop aavishield-agent.service 2>/dev/null || true
        if [[ "$(as_user gsettings get org.gnome.system.proxy.https port 2>/dev/null)" == "6118" ]]; then
            as_user gsettings set org.gnome.system.proxy mode none 2>/dev/null || true
        fi
        if command -v certutil >/dev/null 2>&1; then
            for db in "$home/.pki/nssdb" "$home/snap/chromium/current/.pki/nssdb" \
                      "$home"/.mozilla/firefox/*/ "$home"/snap/firefox/common/.mozilla/firefox/*/ \
                      "$home"/.var/app/org.mozilla.firefox/.mozilla/firefox/*/; do
                [[ -f "$db/cert9.db" ]] || continue
                as_user certutil -D -d "sql:$db" -n "Aavishield Inspection CA" 2>/dev/null || true
            done
        fi
    done
fi
exit 0
PRERM
chmod 755 "$ROOT_DIR/DEBIAN/prerm"

cat > "$ROOT_DIR/DEBIAN/postrm" <<'POSTRM'
#!/bin/bash
set -e
if [[ "${1:-}" == "remove" || "${1:-}" == "purge" ]]; then
    rm -rf /etc/aavishield
    # ~/.aavishield holds config.json (this device's saved enrollment) —
    # nothing else here touches it, so a purge that skips it leaves a
    # reinstall able to "automatically connect" again using the old
    # credentials instead of enrolling fresh. dpkg runs postrm as root
    # with no desktop session, so there is no real $HOME/$SUDO_USER to
    # trust here (unlike postinst, which only runs during install, when
    # the invoking sudo session is still live) — walk every real home
    # directory under /home instead of guessing one.
    for home_dir in /home/*; do
        [[ -d "$home_dir/.aavishield" ]] && rm -rf "$home_dir/.aavishield"
    done
    systemctl daemon-reload 2>/dev/null || true
fi
exit 0
POSTRM
chmod 755 "$ROOT_DIR/DEBIAN/postrm"

# ─── 4. Build ─────────────────────────────────────────────────────────────────
DEB_OUT="$OUT_DIR/aavishield-agent-$VERSION-$ARCH.deb"
TGZ_OUT="$OUT_DIR/aavishield-agent-$VERSION-$ARCH.tar.gz"

if command -v dpkg-deb >/dev/null 2>&1; then
    echo "==> dpkg-deb"
    dpkg-deb --build --root-owner-group "$ROOT_DIR" "$DEB_OUT"
    echo "Built: $DEB_OUT"
    sha256sum "$DEB_OUT"
else
    echo "==> dpkg-deb unavailable — skipping .deb"
fi

tar -czf "$TGZ_OUT" -C "$ROOT_DIR$INSTALL_PREFIX" aavishield-agent
echo "Built: $TGZ_OUT"
sha256sum "$TGZ_OUT" 2>/dev/null || shasum -a 256 "$TGZ_OUT"
