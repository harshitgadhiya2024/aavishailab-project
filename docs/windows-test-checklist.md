# Windows test checklist

Every bug we fix and every feature we change goes into this list, so all of
it can be tested together on a real Windows device. Until now, nothing in
the agent has been tested on real Windows hardware (see
[platform-verification.md](platform-verification.md)).

**How to use it:** test each entry on a real Windows 10/11 desktop with
Edge and Chrome, then tick it off and note the date, the Windows version
and what you saw. If an entry fails, keep it unticked and write what
happened under it.

**Adding to it:** every fix gets an entry here in the same PR. If a fix
doesn't touch Windows behaviour (for example, a macOS-only probe), say so
in one line so nobody spends time testing it.

---

## Versions right now

| Platform | Published | Notes |
|---|---|---|
| Windows | **2.9.12** | 2.9.12: fix 10 (upload scanning removed) |
| macOS | 2.9.12 | Signed by a new Apple team (YH332L2472); Macs on 2.9.9 or older need a manual reinstall |
| Linux | 2.9.13 | 2.9.13: fix 15 (Linux QA pass) |

Entries marked **Needs Windows ≥ 2.9.6** are agent changes, so they reach
Windows only after a Windows build is released: superadmin → Agent Versions
→ Trigger new build → Windows, or the "Agent — Windows" workflow. Server-side
entries already apply to Windows devices running 2.9.5.

---

## Fixes to test

### 1. Downloads looked like links that never opened
- [ ] Tested on Windows — date / Windows version / result:

**Needs Windows ≥ 2.9.6** · fixed 2026-10-28 · PR #13

**Problem:** the agent read every file into memory before the browser got
its first byte. A 250 MB installer showed nothing for minutes and often
timed out. Only the first 20 MB of any file was ever scanned for malware.

**Now:** a download starts immediately and streams. The whole file is
scanned, however big (up to 4 GB). The last chunk is held back until the
verdict arrives, so a malicious file never finishes downloading.

**Test on Windows:**
1. Download the installer from https://interviewsidekick.com/download
   (about 250 MB) in Edge, then in Chrome. **Expected:** progress starts
   within a few seconds and shows the total size; the file completes and
   opens.
2. Download https://secure.eicar.org/eicar.com (a harmless antivirus test
   file). **Expected:** the download fails in the browser, a Windows
   notification says "Download blocked", and the company dashboard shows a
   malware-blocked event for this device.
3. Download a ~10–50 MB zip that is unlikely to have been scanned before.
   **Expected:** it streams, pauses briefly at the very end, completes, and
   extracts without errors.
4. Download a VPN installer, for example the ProtonVPN or NordVPN `.exe`.
   **Expected:** blocked straight away with the block page, even though the
   file is large (large VPN installers used to slip through).
5. During and after the downloads, check `%TEMP%\aavishield-downloads`.
   **Expected:** files appear only while a download is being scanned and
   are deleted afterwards.

**Windows-specific risk:** the notification uses a PowerShell toast, which
has never run on real Windows. Check that a file name containing quotes or
`&` still shows a notification and doesn't throw an error.

### 1b. App traffic was treated as downloads (regression in 2.9.6)
- [ ] Tested on Windows — date / Windows version / result:

**Test it together with fix 1, on the first Windows build that includes
fix 1** · fixed 2026-10-28 · PR #16 · Windows 2.9.5 never had this bug

**Problem:** 2.9.6 scanned apps' background API calls as if they were
downloads: Cursor (`api2.cursor.sh`), Chrome Safe Browsing and
Optimization Guide. It held each response until a verdict came back, so
Cursor stalled and errored. The dashboard filled with "Download not
scanned" for traffic nobody downloaded.

**Now:** only real downloads are held and scanned. That means a response
with an `attachment` header, or a GET with a file extension or a file
content type. A bare binary response counts only when the browser
navigated to it, which is what happens when you click a download link.

**Test on Windows:**
1. Use Cursor (or VS Code with Copilot), Teams and Chrome normally for 30
   minutes. **Expected:** no stalls or errors in those apps, and no
   "Download not scanned" rows for their API hosts in Activity →
   Downloads.
2. Repeat fix 1, steps 1–2. **Expected:** real downloads are still
   scanned, and EICAR is still blocked.

### 2. Malware verdicts shared across devices (hash reputation)
- [ ] Tested on Windows — date / Windows version / result:

**Server-side, but the agent half needs Windows ≥ 2.9.6** · fixed 2026-10-28 · PR #13

**Now:** once any device has had a file scanned, every other device gets
the verdict instantly from the file's SHA-256 hash, without uploading the
file again.

**Test on Windows:** download the same file used in fix 1, step 3, again.
**Expected:** no pause at the end this time.

### 3. Each platform is released on its own
- [x] Tested on Windows — 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): the portal offered the Windows .msi with the Windows version (2.9.5, then 2.9.8) while macOS was 2.9.7; a 2.9.5 device was not offered an update.

**Server-side and CI** · fixed 2026-10-28 · PR #14

**Problem:** every release rebuilt and re-signed all three platforms. A
Windows release also changed the version that Macs saw.

**Now:**
- There are separate workflows: Agent — macOS, Agent — Windows, Agent — Linux.
- The server keeps a version per platform and offers each device only the
  release for its own OS.

**Test on Windows:**
1. In the employee portal on the Windows device, the download page offers
   the Windows `.msi` with **Windows'** version (2.9.5 today), not the
   macOS one.
2. With a Windows device enrolled on 2.9.5, the portal and dashboard must
   **not** say "update available" while Windows is still on 2.9.5, even
   though macOS and Linux are on 2.9.6.
3. After the next Windows release, the same device **does** show "update
   available".

### 4. Installer renamed: `aavishield-agent-<version>.msi`
- [x] Tested on Windows — 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): 2.9.5 (`-rust-` name) upgraded in place to 2.9.7/2.9.8. One "Aavishield Agent" entry, still enrolled, agent restarted by the service.

**Needs the next Windows build** · changed 2026-10-28 · PR #14

**Now:** the next Windows build is named `aavishield-agent-<version>.msi`,
without "rust". The MSI identity (UpgradeCode) is unchanged.

**Test on Windows:** with 2.9.5 (`aavishield-agent-rust-2.9.5.msi`)
installed, run the new `.msi`. **Expected:**
- it upgrades in place;
- Settings → Apps shows a single "Aavishield" entry with the new version;
- the device stays enrolled;
- the tray icon comes back.

### 5. "Could not determine" in Device security check (macOS)
- [x] Nothing to test on Windows. These were macOS-only probes (fixed
  2026-10-28, PR #12, verified on macOS 26). Windows has its own gap; see
  gap A below.

### 6. Mac auto-update
- [x] Nothing to test on Windows. This is macOS-only (PR #12, verified
  2.9.4 → 2.9.5 → 2.9.6 on a real Mac). Windows has no auto-update; see
  gap B below.

### 7. Windows end-to-end pass: nothing worked without manual steps
**Needs Windows ≥ 2.9.8**, plus admin-api and employee-portal deployed · found and fixed 2026-10-29 on a Windows 11 25H2 ARM64 VM (x64 build under emulation)

Tested 2.9.5 on Windows for the first time. Before these fixes, an employee
could not protect a Windows PC alone:

| # | What was broken | What changed | Tested in the VM (unsigned local 2.9.7) |
|---|---|---|---|
| a | The agent needed `VCRUNTIME140.dll`. On a PC without the Visual C++ runtime it exited before `main()` (0xC0000135): no window, no error. | The C runtime is linked statically (`services/endpoint-agent/.cargo/config.toml`). | The exe no longer imports VCRUNTIME (llvm-objdump) |
| b | Connect opened the browser through `cmd /C start`, which cut the URL at `&`. The portal never got the callback, so enrollment could never finish. | The URL opens through ShellExecute. | Full URL opened ✅ |
| c | The installer never started the agent. It ran only at the next sign-in, and never again after a crash or Disconnect. | A new **Aavishield service** (LocalSystem) starts the agent in every signed-in session within seconds and restarts it if it stops. It replaces the Run key. | ✅ |
| d | The org's SSL-inspection CA was never trusted on Windows. HTTPS was a blind tunnel: no download scanning, no block page. | The service fetches the org CA itself from the built-in admin API (with the device's credentials) and adds it to LocalMachine\Root. Uninstall or a change of org removes it. | CA trusted about 1s after start; malware block and HTTPS block page work ✅ |
| e | A black console window opened beside the agent, and closing it killed protection. | The agent is a windowed app and logs to `%USERPROFILE%\.aavishield\agent.log`. | ✅ |
| f | First launch showed "Not connected" until someone clicked Connect, although the portal says the browser opens on its own. | First launch after install goes straight into Connect. | ✅ |
| g | Chrome asked "employee.aavishield.com wants to access other apps and services on this device". | The portal submits the token as a form, a top-level navigation, instead of `fetch()` (needs the portal deploy). Older agents keep the old path. | Prompt gone once portal deployed |
| h | No auto-update on Windows. | The service checks hourly. A new release must match the SHA-256, carry the same Authenticode publisher as the installed build, and contain the advertised version. It then installs with `msiexec /qn`. A failed package is never retried. | Needs two signed releases |
| i | The installer was a 32-bit package: `Program Files (x86)`, a WOW6432Node Run key, and the folder writable by all Users. | x64 package in `Program Files`, writable only by administrators (the service runs it as SYSTEM). `ProgramData\Aavishield` is SYSTEM/Administrators-only, readable by Users. | Upgrade 2.9.5 → 2.9.7 left one entry, removed the x86 folder and Run key ✅ |
| j | Uninstall left the proxy pointing at the dead agent, so the PC had no internet. | Uninstall resets the proxy for every user (signed in or not), removes the CA, deletes per-user state and reports the removal. | All verified, and a `device_disconnect` event arrived ✅ |
| k | "Uninstall the connector", after an admin authorised it, only opened the download page. | It runs `msiexec /x` with a UAC prompt. | — |
| l | App control listed processes with PowerShell every 5s, and blocked apps took 8–9s to close. | Native process list plus the 300 ms launch guard that macOS and Linux already had. | Blocked app closed in 0.24–0.32s ✅ |
| m | Toast notifications never appeared: the app id was not registered. File names were pasted into PowerShell code, so a crafted download name could inject commands. | A registered `Aavishield.Agent` id; the text passes through environment variables. | "Download blocked" toast with the Aavishield name and icon ✅ |
| n | Posture: only the firewall was checked. | BitLocker, Windows Update (≤30 days), screen lock (≤15 min), antivirus (Security Center) and firewall (all profiles), all as a standard user and cached for 10 min. | — |
| o | `os_version` was empty for every device, Macs included. | Heartbeats now store it (admin-api). Windows reports e.g. "Windows 11 Pro 25H2 (26300.7019)". | — |
| p | A zip containing EICAR got through. Windows Security quarantined the agent's temp copy, the read failed, and the agent allowed the file as "not scanned". | "Virus infected" (225/226) from Windows is treated as a block and reported (`&detected=`, logged per device, not cached as hash reputation). | — |

| q | **All platforms:** after 4 scanned downloads in 30 minutes, every further download went through unscanned. The per-device cap counted finished and abandoned scan jobs, which linger for 30 minutes (720 "Download not scanned" rows on Macs). | admin-api counts only jobs in flight (stalled uploads stop counting after 2 min). The agent waits and retries on 429 instead of allowing, and checks its local copy before asking the server. | 2.9.9 |
| r | A browser retrying a download Windows Security had removed got it on the third try. | A vanished temp copy counts as removed by antivirus, and a hash flagged once on the device is blocked at once afterwards. | 2.9.9 |
| s | `Stop-Service` reported that stopping the service failed (it stopped about 2s later). | StopPending is reported immediately. | 2.9.9 |

- [ ] (Partly, 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): install → browser → enrolled with no prompt, in 24s. The VM has the VC++ runtime from the first test; the exe was shown not to import VCRUNTIME. Still worth one run on a truly clean PC.) Clean Windows 10/11 PC **without** the Visual C++ runtime: install the
  `.msi` from the portal. **Expected:** the agent window and a browser tab
  open on their own, and the device enrolls without any prompt from Chrome
  or Edge.
- [x] 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): tinder.com, bumble.com and hinge.co showed "Blocked by Aavishailab". Right after enrolling, open https://tinder.com (or any blocked site).
  **Expected:** the "Blocked by <company>" page.
- [x] 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): eicar.com was blocked (0 bytes, known-bad-hash) with a toast; eicar_com.zip was blocked as "Blocked by Windows Security" from 2.9.9. Download https://secure.eicar.org/eicar.com and eicar_com.zip.
  **Expected:** both blocked, plus a "Download blocked" notification.
- [x] 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): back in 2s; after a reboot the service started it at sign-in. Kill `aavishield-agent.exe` in Task Manager. **Expected:** it is back
  within about 5 seconds.
- [x] 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): 2.9.8 → 2.9.9 and 2.9.9 → 2.9.10 installed themselves (download, signature and version check, msiexec) and stayed enrolled. Publish a newer Windows version. **Expected:** within about an hour
  the device updates itself and stays enrolled, with no prompt.
- [x] 2026-10-29 / Windows 11 Pro 26H2 ARM64 (VM): proxy reset, CA, service, files and per-user state removed, device_disconnect reported. Uninstall from Settings → Apps. **Expected:** the internet still works,
  and certmgr.msc → Trusted Root has no "Aavishield SSL Inspection CA".

**Known limitation:** `curl.exe` (schannel) refuses inspected HTTPS unless
given `--ssl-no-revoke`. Our leaf certificates have no CRL distribution
point, and schannel's revocation check fails hard without one. Browsers,
Teams and .NET apps are not affected. The fix is a CRL endpoint in admin-api
plus a CDP in `mitm.IssueLeafCert`. That changes the certificates every Mac
receives too, so it is left for a separate, Mac-tested change.

### 8. SSL inspection broke sign-ins and apps (all platforms)
**Server part applies now; agent part needs Windows ≥ 2.9.10 (and the next macOS release)** · fixed 2026-10-29

**Problem:** with the agent connected, logins in apps failed (Outlook for Mac
with a Microsoft 365 account, the Parallels account setup) until the agent
was disconnected. SSL inspection itself got in the way:
- apps that pin certificates or use their own CA list rejected ours, every time;
- WebSockets were never relayed through an inspected connection;
- servers needing a client certificate (mTLS device sign-in), or an HTTP/2-only client, could not be reached;
- the bypass list covered only two Microsoft sign-in hosts.

**Now (the same principle as Zscaler/Cisco: inspection must never break traffic):**
- **Universal auto-bypass (agent):** if a client refuses our certificate (TLS
  alert or no common protocol), closes inspected connections without using
  them twice in 2 minutes, or the real server cannot be reached through
  inspection (mTLS, private CA, HTTP/2 only), that host is passed through
  untouched for 24 hours. The app's next attempt works. This uses no app
  list; browsers trust the CA, so their traffic stays inspected.
- **WebSockets** are relayed through inspected connections.
- **Bypass list (admin-api)** now includes Microsoft/Apple/Google/Okta/Duo/
  Auth0/OneLogin/Ping sign-in and device-identity hosts, Office licensing,
  Windows SmartScreen/Defender, Parallels and Zoom.
- **QUIC (UDP 443) is blocked on Windows** by the service's firewall rule,
  so HTTP/3 falls back to TCP. Measured: with the proxy set, Chrome already
  sent 31 connections through the agent, none direct to :443, and opened no
  QUIC socket.

Verified in the VM: a certificate-pinning client (`curl --pinnedpubkey`)
failed 3 times, then the agent passed the host through and it got 200 (the
limit is now 2). A WebSocket echo worked through an inspected host.
login.microsoftonline.com and login.live.com showed their real certificates.

- [ ] Mac, agent connected: sign in to Outlook for Mac with a Microsoft 365
  work account. **Expected:** it works.
- [ ] Parallels Desktop: sign in to the Parallels account. **Expected:** it works.
- [ ] Teams/Slack desktop chat stays live (WebSocket) with the agent on. (A WebSocket echo through an inspected host was verified on Windows 2.9.10 and macOS 2.9.8; 2.9.7 failed it.)

### 9. SSL inspection learns which platforms to leave alone
**Server: on deploy. Agent reporting: Windows ≥ 2.9.11, macOS ≥ 2.9.9** · added 2026-10-29

When an app refuses inspection, the device passes that host through for a
day (fix 8) and now also reports it (`POST /internal/agent/mitm-refusal`).
admin-api then decides for the whole company:

- The whole platform (the registrable domain, e.g.
  `parallels.com`) joins every device's bypass list. That happens right away
  for a categorised platform; an uncategorised one needs reports from two
  devices (or two organisations), so one device can never switch
  inspection off for an unknown domain. An "SSL inspection bypassed
  automatically" event is logged. Entries expire 30 days after the last
  report.

Also in the same agent release: upstream verification trusts the
operating system's roots as well as Mozilla's. Before, servers behind a root
only the OS trusts could not be inspected: Windows Update delivery
optimisation (`*.do.dsp.mp.microsoft.com`), telemetry, and any company
intranet on a private CA. In the VM, fix 8's auto-bypass had to step in for
six such hosts in 40 minutes. They are now inspected and answer 200.

- [ ] Use a pinned app on two devices. **Expected:** the second device's
  next start never sees the failure, and the dashboard shows the event.
- [ ] A Slack/Teams/Drive host reported (changed 2026-12-07: these are no
  longer kept inspected). **Expected:** bypassed for the whole company like
  any other platform, with an "SSL inspection bypassed automatically" event.

### 10. Upload scanning removed from the agent
- [ ] Tested on Windows — date / Windows version / result:

**Needs Windows ≥ 2.9.12** (released 2026-12-07) · changed 2026-12-07

**Now:** the data-protection feature is removed from the product. The agent
no longer sends upload bodies to the server for scanning (no more
`/internal/agent/scan-…` upload calls), and the unused CASB
upload check is gone. Uploads are relayed exactly as before. Web blocking,
malware download scanning, VPN Control and Application Control are
unchanged.

**Test on Windows:**
1. Upload a file in Edge and Chrome (e.g. a Gmail attachment or a Google
   Drive upload). **Expected:** it uploads normally, and the agent log shows
   no upload-scan calls.
2. Open a blocked domain. **Expected:** the block page appears.
3. Download https://secure.eicar.org/eicar.com. **Expected:** the download is
   blocked.
4. Download a VPN installer and start an installed VPN app. **Expected:** both
   are blocked.
5. Start an app blocked by Application Control. **Expected:** it is blocked.

### 11. SSL inspection broke Cloudflare / bot-challenge sign-ins
- [ ] Tested on Windows — date / Windows version / result:

**Needs Windows ≥ next build** · fixed 2026-12-11

Sites behind a Cloudflare "Verify you are human" (Turnstile) check — the
Cloudflare dashboard sign-up/login among them — could not be passed. The
challenge is scored partly on the TLS fingerprint the edge sees; under SSL
inspection that is the agent's upstream fingerprint, not the browser's, so
Cloudflare answered every attempt with a managed challenge (`cf-mitigated:
challenge`, a 403 "Request failed: Forbidden") that could never be cleared.
The page still loaded (the browser trusts our CA), so fix 8's pinning
detection never triggered — the failure is at the application layer, not the
handshake.

Two changes, both in the agent (extends fixes 8 and 9):

- The dedicated bot-challenge hosts `challenges.cloudflare.com` and
  `*.hcaptcha.com` are now in a built-in never-inspect list. They carry only
  fingerprinting scripts and tokens, never uploads, so inspecting them scans
  nothing — and interception makes their challenge unsolvable.
- When any inspected response carries `cf-mitigated: challenge`, the agent
  treats it like a refusal: it passes that host through for 24 hours and
  reports it (`mitm-refusal`, reason `bot_challenge`), so the browser's **next
  attempt reaches the site directly and succeeds**, and the fleet learns it
  centrally (fix 9's pipeline, unchanged). A plain upstream 403 and our own
  block pages never carry that header, so they do not trip it.

- [ ] On Windows with SSL Inspection on, open the Cloudflare dashboard
  (`dash.cloudflare.com`) and sign in. **Expected:** the first attempt may
  show the challenge, the next attempt signs in; the dashboard shows an "SSL
  inspection bypassed automatically" event for `cloudflare.com`.
- [ ] Open any site behind a Cloudflare Turnstile widget. **Expected:** the
  "Verify you are human" check completes instead of looping.
- [ ] Confirm ordinary inspected sites still show the block page when blocked
  and are still inspected (a plain 403 must not cause a bypass).

### 12. A trailing dot walked past every block rule (all platforms)
- [ ] Tested on Windows — date / Windows version / result:

**Needs Windows ≥ next build** · fixed 2026-12-16

`reddit.com.` is the fully-qualified spelling of `reddit.com`; browsers and
the OS resolver reach the same server with it, but the agent looked the host
up as typed, so it matched no rule. Found on macOS 2.9.11:
`https://open.spotify.com./` opened the whole Spotify web player while
`open.spotify.com` was blocked. Every policy, threat and inspection decision
now uses one canonical host (lowercase, trailing dots removed).

- [ ] Open `https://reddit.com./` and `https://open.spotify.com./` (any
  blocked site with a dot at the end). **Expected:** the company block page,
  same as without the dot.

### 13. A Cloudflare challenge now always closes its inspected connection
- [ ] Tested on Windows — date / Windows version / result:

**Needs Windows ≥ next build** · fixed 2026-12-16 · extends fix 11

Fix 11 relied on Cloudflare sending `Connection: close` with its challenge, so
the browser's retry opened a fresh (bypassed) tunnel. The agent now adds it
itself, so a keep-alive challenge can't leave the browser retrying the
sign-in on the same inspected socket.

- [ ] Same check as fix 11: sign in at `dash.cloudflare.com` with SSL
  Inspection on. **Expected:** signs in by the second attempt at most.

### 14. DNS failures were reported as SSL-inspection refusals
- [ ] Tested on Windows — date / Windows version / result:

**Needs Windows ≥ next build** · fixed 2026-12-16

When the agent could not resolve or connect to a host at all, it passed the
host through for 24 h and reported it to the server as `upstream_unreachable`,
feeding fleet learning with hosts that never refused anything (found with
`example.com` on a router that blackholes it). Only failures after the TCP
connection opened (TLS, HTTP) are learned now.

- [ ] Browse to a name that does not resolve (e.g. `https://no-such-host.invalid/`).
  **Expected:** the browser's normal "can't reach" error, and no "SSL
  inspection bypassed automatically" event for it on the dashboard.

### 15. Linux QA pass (Linux 2.9.13; items d and e need the admin-api deploy)

Found on a real Ubuntu 24.04 GNOME desktop with Chrome and Firefox.
Items a, b, c and f are Linux-only; d also affects Windows.

- [ ] **a. HTTPS blocks show the block page.** Before, the org CA was never
  trusted on Linux, so every HTTPS block was Chrome's "This site can't be
  reached" (Firefox: a bare 403) and nobody could request access. The agent
  now adds the CA to the user's NSS databases: `~/.pki/nssdb` (Chrome,
  Chromium, Edge, Brave) and every Firefox profile (deb, snap, flatpak).
  Browsers that were already open are closed once so they pick it up.
  **Expected:** the Aavishield block page with "Request access" on a
  blocked HTTPS site, in both Chrome and Firefox. Normal sites still load.
- [ ] **b. The proxy watchdog checks every setting.** Before, it only
  checked that the GNOME proxy mode was "manual". Changing the HTTPS port,
  or putting `*` in Ignore Hosts, turned filtering off for good.
  **Expected:** within about 10s the agent sets the port back to 6118 and
  Ignore Hosts back to `localhost, 127.0.0.0/8, ::1`.
- [ ] **c. `apt remove` no longer takes the internet away.** The agent kept
  running from the deleted binary. When it exited, the proxy stayed on
  127.0.0.1:6118 and browsers had no internet. Removal now stops each
  signed-in user's agent, turns the proxy off and removes the CA.
  **Expected:** after `sudo apt remove aavishield-agent`, no agent process
  is left, the proxy mode is "none" and browsing works.
- [ ] **d. Apps added from a Mac's inventory block on Windows and Linux too.**
  VLC, added from a Mac, carried only macOS identifiers, so blocking it did
  nothing anywhere else. A bundle like `VLC.app` now also gives the process
  names `vlc` and `vlc.exe`, and admin-api backfills existing entries on start.
  **Expected:** a blocked VLC closes on Linux (`/usr/bin/vlc`) and Windows.
- [ ] **e. The Linux package installs on Ubuntu 22.04 and Debian 12.** It used
  to need glibc 2.39, which only Ubuntu 24.04+ has. It is now built in an
  Ubuntu 22.04 container. **Expected:** `sudo apt install ./aavishield-agent-*.deb`
  works on 22.04 and on 24.04.
- [ ] **f. Devices page shows the distribution.** Linux used to report the
  kernel (`7.0.0-1013-oracle`); it now reports e.g. "Ubuntu 24.04.5 LTS".

### 16. Linux QA pass 2 (Linux 2.9.14; items a and g also affect macOS and Windows; g also needs the admin-api deploy)

- [ ] **a. A site blocked while its tab is open stops loading.** A browser keeps
  one connection per site open for minutes. That connection never asked the
  policy again, so a site that was revoked or newly blocked kept working in
  the tab that was already open. Open connections are now closed as soon as
  a policy change blocks their site. **Expected:** with Wikipedia open, block
  it in the dashboard; within about 10s the tab can't load anything more and a
  reload shows the block page. Same after revoking an approved access request.
- [ ] **b. Open apps are listed on Linux.** The window list comes from
  `wmctrl`, which Ubuntu doesn't install. The package now recommends it.
  **Expected:** a fresh `apt install` pulls in `wmctrl`, and screenshots on
  the dashboard list the open apps.
- [ ] **c. Wayland (Ubuntu's default session): screenshots ask once.** GNOME
  asks "Allow Applications to Take Screenshots?" the first time. The agent
  now asks as soon as it starts instead of minutes later, and logs it when
  capture is refused. **Expected:** the prompt appears right after sign-in;
  after Allow, screenshots arrive with no more prompts.
- [ ] **d. Wayland: activity is no longer 0%.** The input hook only sees
  XWayland windows on Wayland. Active seconds now also come from GNOME's idle
  monitor. **Expected:** typing in a native Wayland app (Firefox, Text Editor)
  gives a real activity %. Keyboard/mouse counts can still read low there.
- [ ] **e. Wayland: open apps are listed.** wmctrl only sees XWayland
  windows, and Chrome, Firefox and GTK4 apps are native Wayland there. On
  Wayland the agent now also lists running apps that have an app launcher.
  **Expected:** with Chrome, Text Editor and Files open, the screenshot shows
  "Google Chrome, Text Editor, Files".
- [ ] **f. Wayland: "Run in background", the close button and the tray's
  "Open" work.** Wayland lets no app hide, un-minimize or raise its own
  window, so the first two did nothing. The agent's window now runs through
  XWayland. Once hidden, the tray's "Open" also never reached the window on
  X11 or Wayland: a hidden window gets no frames, and the tray is serviced
  from the frame loop. The loop is now woken while hidden.
  **Expected:** "Run in background" and the close button hide the window;
  the tray's "Open Aavishield" brings it back.
- [ ] **g. A wrong password in "Uninstall the connector" no longer turns
  protection off (all platforms, and the server).** The server answered a
  wrong administrator password with 401. The agent read every 401/403 as "this
  device was revoked" and stopped filtering until someone clicked Reconnect,
  so typing any wrong password switched web filtering off. The server now
  answers 422 (and 409 for a screenshot sent after screenshots were turned
  off). The agent only treats a 401 as revocation, never a 403 (Cloudflare
  sends those too), and ignores the uninstall check's status for that.
  **Expected:** after a wrong password the dialog says the credentials were
  not accepted, the shield stays green and blocked sites stay blocked.

### 17. Windows QA on Windows Server 2025 (OCI VM, 2026-12-16)
- [ ] **a. The window opens with no OpenGL (a VM, Windows Server, Remote
  Desktop with the basic display driver).** Before, the agent exited with
  "egui_glow requires opengl 2.0+": no proxy, so no protection, and the
  service gave up after 3 tries. Now the window falls back to Direct3D
  (WARP) and logs "the window could not use OpenGL — opening it with
  Direct3D instead"; if even that fails, protection keeps running without
  a window. **Expected:** on a GPU-less VM the Aavishield window shows,
  Connect works, the shield goes green.
- [ ] **b. A site typed with a trailing dot (`https://www.wikipedia.org./`).**
  The inspected certificate named the host with the dot, which Windows
  refuses ("the target principal name is incorrect"), so allowed sites
  failed and a blocked site showed a TLS error instead of the block page.
  Certificates are now issued for the name without the dot (server side,
  so it works for agents already installed after the admin-api deploy).
  **Expected:** `curl.exe --ssl-no-revoke --proxy http://127.0.0.1:6118
  https://www.wikipedia.org./` → 200, and `https://www.reddit.com./` → the
  block page.
- [ ] **c. Windows Server is named as a server on the Devices page.** It
  showed "Windows 11 ServerStandard 24H2", because Server 2025 shares
  Windows 11's build number. **Expected:** "Windows Server 2025 Standard
  24H2 (26100.x)"; a Windows 11 PC still shows "Windows 11 Pro …".
- [ ] **d. Open apps on a screenshot use readable names.** Windows Terminal
  showed as "WindowsTerminal.exe" (its file description), and the
  Aavishield window itself was listed. **Expected:** "Windows Terminal",
  "Notepad", … and never Aavishield.
- [ ] **e. The tray menu shows the real status.** Its status line was set
  once, when the icon was created (before the agent had connected), so a
  protected PC's tray said "Not connected" (all platforms). **Expected:**
  "Protected" in the tray menu once the window says Protected; it follows
  later changes too.
- [ ] **f. Opening Aavishield again brings the hidden window back.** After
  "Run in background", launching the app from the Start menu did nothing
  (Windows had no equivalent of the Mac/Linux signal). **Expected:** the
  window comes back within a second, and no second agent stays running.
- [ ] **g. A hidden window costs almost no CPU.** On a PC without a GPU the
  window is drawn in software, and it was redrawn twice a second even when
  hidden: about a quarter of a CPU core all day. **Expected:** in Task
  Manager the agent sits near 0–4% with the window hidden; the tray's
  "Open" still brings it back at once.
- [ ] **h. A blocked app started "as administrator" is stopped too.** The
  agent runs as the signed-in person and could not kill an elevated
  process, or AnyDesk running as a service: it was only reported as
  "detected". The agent now asks the SYSTEM service, which checks the
  request against the block list it fetches from the server itself.
  **Expected:** right-click a blocked app (AnyDesk, Tor) → Run as
  administrator: it closes within about 4 seconds and the dashboard shows
  it blocked. Writing some other PID (Notepad, winlogon) into
  `%USERPROFILE%\.aavishield\stop-requests` stops nothing; the service log
  says "refused a request".
- [ ] **i. The open window costs almost no CPU either.** It was redrawn twice a
  second; on a PC without a GPU that was about a quarter of a core. It now
  redraws when something changes. **Expected:** with the window open and
  untouched, Task Manager shows the agent near 0–2%. Status changes
  (Protected → Not connected when the network drops) still show at once.
- [ ] **j. The uninstall and disconnect dialogs match the dark window.** They
  followed the Windows theme and opened light. **Expected:** a dark card over
  a dimmed window, both fields dark, Enter in the password field submits, a
  wrong password shows a red message box, Cancel closes it.
- [ ] **k. A renamed copy of a blocked app is still blocked.** Copy a blocked
  app's .exe to another name (e.g. `vlc.exe` → `player2.exe`) and run it.
  **Expected:** it closes like the original. Recognised by the name inside
  the file (OriginalFilename), and by its contents once the original has been
  blocked once.
- [ ] **l. Windows' own curl works through inspection.** `curl.exe
  https://www.wikipedia.org/` failed with `CRYPT_E_NO_REVOCATION_CHECK` (the
  inspected certificate named no CRL). **Expected:** 200 without
  `--ssl-no-revoke`; a blocked site gives 403. (Server-side, already live.)
- [ ] **m. OpenVPN is blocked like the other VPNs, and blocking Tor no longer
  closes Firefox.** **Expected:** `openvpn.exe` / OpenVPN GUI close; with Tor
  blocked, an ordinary Firefox stays open. (Catalog, already live.)
- [ ] **n. Keyboard in the uninstall dialog.** **Expected:** Enter in the
  email field moves to the password field; Escape closes the dialog (and the
  Disconnect confirmation) like Cancel. Found on macOS, same code on Windows.
- [ ] **o. A renamed copy is caught by its machine code too.** Mainly for
  macOS, where renaming an app means re-signing it (which changes the file);
  on Windows check nothing regressed: item k still passes, and an unrelated
  program (e.g. a copy of `notepad.exe`) is never closed.
- [ ] **p. A renamed app whose file carries only a product name is caught.**
  Some vendors (AnyDesk) leave the original-filename and internal-name
  fields empty. Copy a never-run `AnyDesk.exe` to `notes.exe` and start it.
  **Expected:** it closes; the agent log names the app.
- [ ] **q. A renamed blocked app started as administrator is stopped by the
  service.** Start the renamed copy from item p with "Run as administrator".
  **Expected:** it closes; the service log says "stopped a blocked
  application ... stopped=true". A copy of `notepad.exe` run the same way
  stays open.

### 18. Branded block page and app-blocked notification (2026-12-18)

- [ ] **a. Block page carries the Aavishield logo.** Open a blocked site over
  https and over plain http. **Expected:** the same page both times: the
  Aavishield logo and "Secure web gateway" (or the company's logo) at the
  top, an orange line above the card, "Blocked by <company>", and
  "Protected by Aavishield" in the footer. Nothing on the page is loaded
  from the internet.
- [ ] **b. The toast says which app and shows the logo.** Start a blocked
  app. **Expected:** a toast from Aavishield with the Aavishield mark,
  "<App> was blocked", then "<Company> does not allow <App> on this
  device…", and "Aavishield" underneath. Before this fix the body line was
  always empty: PowerShell's `$x[1]` on a WinRT node list is `$null`, so the
  body was never added (verified on the QA VM; now `.Item(1)`).

### Earlier fixes (2026-09-29 → 09-30)
- [ ] Run the full Windows checklist in [platform-verification.md](platform-verification.md#windows--not-yet-tested):
  - Web Gateway;
  - Application Control;
  - VPN Control;
  - a browser that was already open before install.

  The 16 fixes behind it are listed in [bug-fixes.md](bug-fixes.md). All
  were verified on macOS only.

---

## Known Windows gaps

Gaps A (posture), B (auto-update) and C (the `.msi` never tested) are
closed by fix 7 above. What is left:

- **Fast user switching / Remote Desktop with several people signed in at
  once:** each session's agent wants port 6118, so only the first one
  protects its user.
- **The `.msi` is x64.** On Windows on ARM it runs under emulation, which
  works (this is how it was tested). A native ARM64 build would be lighter.
