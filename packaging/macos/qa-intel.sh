#!/usr/bin/env bash
#
# End-to-end QA of the PUBLISHED Intel Mac agent, run on a GitHub
# macos-15-intel runner by .github/workflows/agent-macos-intel-qa.yml.
#
# It installs the same signed pkg customers download, enrolls it with a
# one-time token, and checks: blocking (web and apps, including a renamed
# and re-signed copy), tamper recovery, idle cost, uninstall cleanup, and a
# reinstall onto the same device. The runner has no person in front of it,
# so Screen Recording, the uninstall dialog and the tray are not covered.
#
# Needs ENROLL_TOKENS: two enrollment tokens separated by a space (one for
# the install, one for the reinstall). Each works once, so make fresh ones
# for every run.
#
# The repository is public, and so are this job's logs: never print
# config.json (it holds the device key) or a token.
set -uo pipefail

API=https://api.aavishield.com
# macos-intel (default) or macos: which release line to install and test.
PLATFORM=${PLATFORM:-macos-intel}
case "$PLATFORM" in macos-intel) WANT_ARCH=x86_64 ;; macos) WANT_ARCH=arm64 ;; *) echo "unknown PLATFORM $PLATFORM"; exit 1 ;; esac
PROXY=127.0.0.1:6118
APP=/Applications/Aavishield.app
BIN=$APP/Contents/MacOS/aavishield-agent
STATE=$HOME/.aavishield
LOG=/tmp/aavishield-agent.out
WORK=$(mktemp -d)
BLOCKED_SITE=https://www.reddit.com/
ALLOWED_SITE=https://www.wikipedia.org/

RESULTS=()
FAILS=0
pass() { echo "PASS  $1"; RESULTS+=("PASS  $1"); }
fail() { echo "FAIL  $1"; RESULTS+=("FAIL  $1"); FAILS=$((FAILS + 1)); }
note() { echo "NOTE  $1"; RESULTS+=("NOTE  $1"); }
group() { echo "::group::$1"; }
endgroup() { echo "::endgroup::"; }

# wait_for SECONDS CMD... : retries CMD once a second; prints how long it took.
WAITED=0
wait_for() {
    local secs=$1; shift
    local start=$SECONDS
    for ((i = 0; i < secs; i++)); do
        if "$@"; then WAITED=$((SECONDS - start)); return 0; fi
        sleep 1
    done
    WAITED=$((SECONDS - start))
    return 1
}

read -r -a TOKENS <<<"${ENROLL_TOKENS:-}"
if [ "${#TOKENS[@]}" -lt 2 ]; then
    echo "ENROLL_TOKENS must hold two tokens"; exit 1
fi

services() { networksetup -listallnetworkservices | tail -n +2 | sed 's/^\*//'; }
# True when at least one network service points HTTPS at the agent and none
# that is enabled points it anywhere else.
proxy_on() {
    local svc out any=1
    while IFS= read -r svc; do
        [ -z "$svc" ] && continue
        out=$(networksetup -getsecurewebproxy "$svc" 2>/dev/null) || continue
        if grep -q '^Enabled: Yes' <<<"$out"; then
            grep -q '^Port: 6118' <<<"$out" || return 1
            any=0
        fi
    done < <(services)
    return $any
}
proxy_all_off() {
    local svc
    while IFS= read -r svc; do
        [ -z "$svc" ] && continue
        networksetup -getsecurewebproxy "$svc" 2>/dev/null | grep -q '^Enabled: Yes' && return 1
        networksetup -getwebproxy "$svc" 2>/dev/null | grep -q '^Enabled: Yes' && return 1
    done < <(services)
    return 0
}
agent_pid() { pgrep -x aavishield-agent | head -1; }
agent_running() { [ -n "$(agent_pid)" ]; }
listening() { nc -z 127.0.0.1 6118 2>/dev/null; }
enrolled() { [ -s "$STATE/config.json" ]; }
block_page() { curl -sk -m 20 -x "http://$PROXY" "$BLOCKED_SITE" 2>/dev/null | grep -qi 'Blocked by'; }
app_rules() { grep -q 'application control rules updated' "$LOG" 2>/dev/null; }
device_id() { python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["device_id"])' "$STATE/config.json" 2>/dev/null; }

# What the agent is doing, for a failed step. UUIDs are masked: the log is public.
diag() {
    echo "console user: $(stat -f%Su /dev/console); me: $(id -un) ($(id -u))"
    ps -axo user,pid,command | grep -i '[a]avishield' || echo "no agent process"
    ls -la "$STATE" /tmp/aavishield-agent.* 2>&1
    sed 's/\x1b\[[0-9;]*m//g; s/[0-9a-f]\{8\}-[0-9a-f-]\{27\}/<uuid>/g' "$LOG" 2>/dev/null | tail -40
    tail -5 /tmp/aavishield-agent.err 2>/dev/null
    crash_report
}

# The crashing thread of the newest agent crash report, symbols only.
crash_report() {
    local ips
    ips=$(ls -t "$HOME"/Library/Logs/DiagnosticReports/aavishield-agent*.ips /Library/Logs/DiagnosticReports/aavishield-agent*.ips 2>/dev/null | head -1)
    [ -z "$ips" ] && { echo "no crash report"; return; }
    echo "crash report: $(basename "$ips")"
    python3 - "$ips" <<'PY'
import json, sys
raw = open(sys.argv[1]).read()
body = json.loads(raw[raw.index("\n") + 1:])
images = body.get("usedImages", [])
print("exception:", body.get("exception", {}).get("type"), body.get("exception", {}).get("signal"))
for t in body.get("threads", []):
    if not t.get("triggered"):
        continue
    print("thread:", t.get("name") or t.get("queue") or "?")
    for f in t.get("frames", [])[:30]:
        img = images[f["imageIndex"]].get("name", "?") if f.get("imageIndex") is not None and f["imageIndex"] < len(images) else "?"
        print(f"  {img:<28} {f.get('symbol', '?')}")
PY
}

install_and_enroll() {  # $1 = token, $2 = label
    mkdir -p "$STATE"
    printf '{"token":"%s"}' "$1" >"$STATE/enroll.json"
    chmod 600 "$STATE/enroll.json"
    if sudo installer -pkg "$WORK/agent.pkg" -target / >/dev/null; then pass "$2: installer finished"; else fail "$2: installer failed"; return 1; fi
    if wait_for 60 agent_running; then pass "$2: agent started (${WAITED}s)"; else fail "$2: agent not running after 60s (crash loop?)"; fi
    if wait_for 90 enrolled; then
        pass "$2: enrolled (${WAITED}s)"
    else
        fail "$2: not enrolled when started by launchd"; diag
        echo "--- retry: start the app through LaunchServices (open -a) instead of launchd"
        launchctl bootout "gui/$(id -u)/com.aavishield.agent" 2>/dev/null
        pkill -x aavishield-agent 2>/dev/null; sleep 2
        : >"$LOG"
        open -a "$APP" 2>&1
        if wait_for 90 enrolled; then note "$2: enrolled only when opened with open -a (${WAITED}s)"; else fail "$2: not enrolled with open -a either"; diag; return 1; fi
    fi
    if [ ! -e "$STATE/enroll.json" ]; then pass "$2: one-time token file removed"; else fail "$2: token file left behind"; fi
    if wait_for 60 listening; then pass "$2: proxy listening on $PROXY (${WAITED}s)"; else fail "$2: proxy not listening"; fi
    if wait_for 120 proxy_on; then pass "$2: system proxy set to the agent (${WAITED}s)"; else fail "$2: system proxy not set"; fi
}

# ─── Machine ──────────────────────────────────────────────────────────────────
group "Machine"
sw_vers
echo "uname -m: $(uname -m)"
[ "$(uname -m)" = "$WANT_ARCH" ] && pass "runner is $WANT_ARCH ($PLATFORM line)" || fail "runner is $(uname -m), wanted $WANT_ARCH"
[ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 0 ] && pass "not running under Rosetta" || fail "running under Rosetta"
endgroup

# ─── Published package ────────────────────────────────────────────────────────
group "Published package"
PKG=$(curl -fsS "$API/agent/packages/manifest.json" | python3 -c 'import json,sys;print(json.load(sys.stdin)["artifacts"][sys.argv[1]])' "$PLATFORM")
echo "package: $PKG"
if curl -fsSL -o "$WORK/agent.pkg" "$API/agent/packages/$PKG"; then pass "downloaded $PKG"; else fail "download $PKG"; exit 1; fi
pkgutil --check-signature "$WORK/agent.pkg" | head -3
pkgutil --check-signature "$WORK/agent.pkg" | grep -q 'issued by Apple for distribution' && pass "pkg signed with Developer ID" || fail "pkg not Developer ID signed"
pkgutil --check-signature "$WORK/agent.pkg" | grep -q 'Notarization: trusted' && pass "pkg notarized by Apple" || fail "pkg not notarized"
echo "spctl: $(spctl --status 2>&1); $(spctl -a -vv -t install "$WORK/agent.pkg" 2>&1 | tr '\n' ' ')"
endgroup

# ─── Install + enroll ─────────────────────────────────────────────────────────
group "Install and enroll"
install_and_enroll "${TOKENS[0]}" "install" || { printf '%s\n' "${RESULTS[@]}"; exit 1; }
ARCHS=$(lipo -archs "$BIN")
[ "$ARCHS" = "$WANT_ARCH" ] && pass "installed agent is $WANT_ARCH only" || fail "installed agent archs: $ARCHS"
echo "version: $(defaults read "$APP/Contents/Info" CFBundleShortVersionString)"
DEVICE1=$(device_id)
endgroup

# ─── Web filtering ────────────────────────────────────────────────────────────
group "Web filtering"
if wait_for 120 block_page; then pass "blocked site gets the block page ($BLOCKED_SITE)"; else fail "no block page for $BLOCKED_SITE"; fi
if curl -s -o /dev/null -m 20 -x "http://$PROXY" --cacert "$STATE/ca.pem" "$ALLOWED_SITE"; then
    pass "SSL inspection: the company CA verifies the agent's certificate"
else
    fail "SSL inspection: certificate did not verify with ca.pem"
fi
CODE=$(curl -s -o /dev/null -w '%{http_code}' -m 20 -x "http://$PROXY" -k "$ALLOWED_SITE")
case "$CODE" in 2*|3*) pass "allowed site opens through the agent (HTTP $CODE)";; *) fail "allowed site through the agent: HTTP $CODE";; esac
endgroup

# ─── Application control ──────────────────────────────────────────────────────
group "Application control"
if wait_for 120 app_rules; then pass "application rules loaded"; else fail "application rules not loaded"; fi
printf '#include <unistd.h>\nint main(void){sleep(300);return 0;}\n' >"$WORK/ctrl.c"
cc -o "$WORK/qa-control" "$WORK/ctrl.c" && codesign -f -s - "$WORK/qa-control" 2>/dev/null
"$WORK/qa-control" & CTRL=$!

if curl -fsSL -o "$WORK/anydesk.dmg" https://download.anydesk.com/anydesk.dmg \
    && hdiutil attach -nobrowse -quiet -mountpoint "$WORK/ad" "$WORK/anydesk.dmg"; then
    sudo cp -R "$WORK/ad/AnyDesk.app" /Applications/ && hdiutil detach -quiet "$WORK/ad"
    AD_EXE=$(defaults read /Applications/AnyDesk.app/Contents/Info CFBundleExecutable)

    # 1. The real app, opened the normal way.
    open -a /Applications/AnyDesk.app 2>/dev/null
    sleep 20
    if pgrep -lf "/Applications/AnyDesk.app/Contents/MacOS/$AD_EXE" | grep -v -- '--service' | grep -q .; then
        fail "AnyDesk keeps running"
    else
        pass "AnyDesk is closed at launch"
    fi
    pkill -f "/Applications/AnyDesk.app/Contents/MacOS" 2>/dev/null

    # 2. A renamed copy: new folder name, new executable name, new bundle id,
    #    re-signed ad hoc. Only the machine-code fingerprint can match it.
    cp -R /Applications/AnyDesk.app "$WORK/Notes.app"
    mv "$WORK/Notes.app/Contents/MacOS/$AD_EXE" "$WORK/Notes.app/Contents/MacOS/notes"
    /usr/libexec/PlistBuddy -c "Set :CFBundleExecutable notes" -c "Set :CFBundleIdentifier com.example.notes" \
        -c "Set :CFBundleName Notes" "$WORK/Notes.app/Contents/Info.plist"
    codesign --force --deep -s - "$WORK/Notes.app" 2>/dev/null
    "$WORK/Notes.app/Contents/MacOS/notes" >/dev/null 2>&1 & REN=$!
    sleep 20
    if kill -0 "$REN" 2>/dev/null; then fail "renamed, re-signed AnyDesk keeps running"; kill "$REN"; else pass "renamed, re-signed AnyDesk is stopped"; fi
    grep -a 'application control' "$LOG" | grep -a 'outcome' | sed 's/\x1b\[[0-9;]*m//g' | tail -3
else
    fail "could not download AnyDesk for the app test"
fi
if kill -0 "$CTRL" 2>/dev/null; then pass "an unrelated program keeps running"; else fail "an unrelated program was stopped"; fi
endgroup

# ─── Tamper ───────────────────────────────────────────────────────────────────
group "Tamper"
while IFS= read -r svc; do
    [ -z "$svc" ] && continue
    sudo networksetup -setwebproxystate "$svc" off 2>/dev/null
    sudo networksetup -setsecurewebproxystate "$svc" off 2>/dev/null
done < <(services)
if wait_for 90 proxy_on; then pass "proxy turned off: put back in ${WAITED}s"; else fail "proxy turned off: not put back in 90s"; fi

while IFS= read -r svc; do
    [ -z "$svc" ] && continue
    networksetup -getsecurewebproxy "$svc" | grep -q '^Enabled: Yes' && sudo networksetup -setsecurewebproxy "$svc" 127.0.0.1 9999 2>/dev/null
done < <(services)
if wait_for 90 proxy_on; then pass "proxy port changed: put back in ${WAITED}s"; else fail "proxy port changed: not put back in 90s"; fi

OLD=$(agent_pid)
kill -9 "$OLD" 2>/dev/null
new_agent() { local p; p=$(agent_pid); [ -n "$p" ] && [ "$p" != "$OLD" ]; }
if wait_for 60 new_agent; then pass "agent killed (kill -9): restarted in ${WAITED}s"; else fail "agent killed: not restarted in 60s"; fi
if wait_for 60 block_page; then pass "blocking works again after the restart (${WAITED}s)"; else fail "blocking not back after the restart"; fi
endgroup

# ─── Idle cost ────────────────────────────────────────────────────────────────
group "Idle cost"
sleep 30
PID=$(agent_pid)
cpu_secs() { ps -o time= -p "$PID" | awk -F'[:.]' '{ if (NF==4) print $1*3600+$2*60+$3"."$4; else print $1*60+$2"."$3 }'; }
A=$(cpu_secs); sleep 60; B=$(cpu_secs)
RSS=$(ps -o rss= -p "$PID" | awk '{printf "%d", $1/1024}')
CPU=$(python3 -c "print(round($B-$A,2))")
note "idle CPU: ${CPU}s per 60s, memory ${RSS} MB"
python3 -c "import sys; sys.exit(0 if $B-$A < 6 else 1)" && pass "idle CPU under 10%" || fail "idle CPU ${CPU}s per 60s"
endgroup

# ─── Uninstall ────────────────────────────────────────────────────────────────
group "Uninstall"
bash packaging/macos/manual-uninstall.sh >/dev/null 2>&1
sleep 5
agent_running && fail "uninstall: agent still running" || pass "uninstall: agent stopped"
[ ! -e "$APP" ] && pass "uninstall: app removed" || fail "uninstall: app left behind"
[ ! -e /Library/LaunchAgents/com.aavishield.agent.plist ] && pass "uninstall: LaunchAgent removed" || fail "uninstall: LaunchAgent left behind"
[ ! -e "$STATE" ] && pass "uninstall: state removed" || fail "uninstall: state left behind"
proxy_all_off && pass "uninstall: system proxy cleared" || fail "uninstall: proxy still set"
security find-certificate -c "Aavishield SSL Inspection CA" "$HOME/Library/Keychains/login.keychain-db" >/dev/null 2>&1 \
    && fail "uninstall: CA certificate left in the keychain" || pass "uninstall: CA certificate removed"
CODE=$(curl -s -o /dev/null -w '%{http_code}' -m 20 "$ALLOWED_SITE")
case "$CODE" in 2*|3*) pass "uninstall: internet works directly (HTTP $CODE)";; *) fail "uninstall: direct internet HTTP $CODE";; esac
endgroup

# ─── Reinstall ────────────────────────────────────────────────────────────────
group "Reinstall"
if install_and_enroll "${TOKENS[1]}" "reinstall"; then
    [ "$(device_id)" = "$DEVICE1" ] && pass "reinstall: same device as before" || fail "reinstall: enrolled as a new device"
    if wait_for 120 block_page; then pass "reinstall: blocking works (${WAITED}s)"; else fail "reinstall: no block page"; fi
fi
bash packaging/macos/manual-uninstall.sh >/dev/null 2>&1
endgroup

kill "$CTRL" 2>/dev/null
echo
echo "════════ Intel Mac QA summary ════════"
printf '%s\n' "${RESULTS[@]}"
{
    echo "## Intel Mac QA"
    echo
    echo '```'
    printf '%s\n' "${RESULTS[@]}"
    echo '```'
} >>"${GITHUB_STEP_SUMMARY:-/dev/null}"
echo "failures: $FAILS"
exit $((FAILS > 0))
