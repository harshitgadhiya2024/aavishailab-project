# Bug fix history — 2026-09-29 → 2026-09-30 verification cycle

Chronological. Every entry: what was found (and how), the root cause, the
fix, and the commit. Entries for features that no longer exist were
removed; the rest keep their original numbers so existing cross-references
still resolve. All commits are on `main` and deployed to production
unless noted otherwise.

---

### 5. AWS VPN Client wasn't blocked by default
**Found:** live testing — the app opened and connected freely despite the
"VPNs blocked by default" policy.
**Root cause:** missing from the built-in VPN/anonymizer catalog.
**Fix:** added (macOS app + bundled OpenVPN binary, Windows/Linux clients).
**Commit:** `123cc93`.

### 9. Web Gateway logged pages that were never opened
**Found:** `r.stripe.com` appearing repeatedly in the Web Gateway log on a
device where Stripe's checkout was never opened — the person had opened a
page that merely *embeds* Stripe.
**Fix:** a block is only recorded as a "visit" when the request itself was
a page navigation (`Sec-Fetch-Dest: document`); an embedded resource
(script, iframe, background fetch) is still blocked, just not logged as if
the person opened it.
**Commit:** `4700820`.

### 10. A device re-enrolled for a new employee duplicated in Application
Control
**Found:** on a second Mac, every app was listed twice under Application
Control, and blocks set there did nothing.
**Root cause:** the agent sent no stable hardware identity at enrollment,
so re-enrolling the same laptop for a different employee matched on
hostname + employee, missed, and created a second device row. The original
device kept all installed-app history; the new (empty) device is what
controls were actually toggled against, which never reached the running
agent.
**Fix:** the agent now sends a hashed hardware identity (macOS
IOPlatformUUID / Windows MachineGuid / Linux `/etc/machine-id`) at
enrollment; the server matches on it first, so a reinstall reuses the same
device row. The app list also only shows software from devices that still
exist and belong to a current employee.
**Commit:** `de48127`.

### 11. Already-open browsers bypassed protection entirely
**Found:** while diagnosing #9/#10's device — Gmail/Outlook/Teams tabs open
before the agent was installed were never filtered or scanned, and reload
didn't fix it; only quitting and reopening the browser did.
**Root cause:** a browser keeps its already-open HTTPS connections and
reuses them on reload; pointing the system proxy at the agent doesn't move
connections that already exist.
**Fix:** the agent closes every running browser the moment it turns the
system proxy on from fully off (install, login, working hours starting, a
Disconnect ending), and notifies the person why. See
[features/browser-protection.md](features/browser-protection.md).
**Commit:** `c90999d`.

### 13. One `null` field from the server froze all later Application
Control blocks
**Found:** live testing — MongoDB Compass, MySQLWorkbench and Telegram were
all blocked in the UI and kept opening anyway; WhatsApp, blocked seconds
earlier, closed correctly.
**Root cause:** MongoDB Compass was added to the catalog from the
installed-software inventory — it's matched by bundle ID and path, so it
has no process names, and the server sent `"process_names": null`. The
agent's JSON parser rejected the **entire** rules response on that one
null field, and silently kept enforcing whatever rules it had parsed
before — so nothing blocked after that app in the list was ever enforced
on the device.
**Fix:** the server's `AppControlMatcher` always marshals its three list
fields as `[]`, never `null` — this alone fixes every already-installed
agent, no update needed. The agent additionally reads a null list as empty
(belt and braces) and now warns instead of silently keeping stale rules if
parsing ever fails for another reason.
**Commits:** `3162def` (server + agent), `f0589aa` (a related agent-only
fix: log why the process exits when the window is Quit, which had been
showing up in logs as an unexplained restart that looked like a crash
during this same testing session).

### 14. Production database moved to Neon, then reverted
**What happened:** production's Postgres was pointed at a Neon-hosted
database (Singapore region) to evaluate it; all client data (organizations,
employees, devices, activity) was removed from the bundled container
database, keeping only the superadmin login, per instruction. Neon's
Mumbai↔Singapore round-trip measured ~58ms per query (vs. sub-1ms local),
and Neon has no Mumbai region — Singapore is already the closest available.
Given the latency, production was **reverted to the bundled Postgres
container** (`ADMIN_API_DATABASE_URL` unset again), and the bundled
database's own client data (all organizations, employees, devices,
policies, activity, screenshots, tokens — full list in the commit/session
log) was then wiped the same way, keeping only the superadmin login. A full
`pg_dump` backup was taken before that deletion.
**Commit:** `1bf7529` (the `ADMIN_API_DATABASE_URL` override itself, which
stays — it's what made the revert a one-line `.env` change rather than a
code change).

### 15. One employee's app block reached the whole company; App Block also turned on Network Block
**What happened:** an admin blocked Microsoft Teams for one employee
(Harshit Patel), and Teams was also killed on a teammate's Mac (Riya
Patel). There were two causes:
1. The per-employee switch saved the rule's targets as
   `{"employee_ids":[…]}` with no `scope`. The matcher read a missing
   scope as "whole company", so every employee in the org matched. There
   was also only one rule per (company, app), so a second employee's
   switch rewrote the first employee's rule.
2. `block_network` and `block_process` carry GORM `default:` tags. GORM
   leaves a false field out of the INSERT, so the column default (network
   on) won. On Postgres it also reads the defaults back into the struct
   after the INSERT. The result was that every rule created with only
   App Block on came out with Network Block on too.

**Fix (admin-api):**
- A rule can now belong to one employee (`app_control_rules.employee_id`).
- The unique index is on (org, app, employee).
- The dashboard switch writes only that employee's own row.
- Targets with no `scope` are inferred from their lists: an employee list
  means only those employees, a team list means only those teams, and
  nothing at all means the whole company. This also protects Web Gateway
  policies saved without a scope.
- The switches are written explicitly after the row is created, from the
  values the admin asked for.
- A boot migration converts existing single-employee rules to the new shape.

**Tested:** end to end against a local stack with two companies, two teams
and four employees (30/30 checks). The tests covered:
- per-employee App Block and Network Block
- unblocking one employee while a teammate stays blocked
- a company admin getting 404 on another company's rows
- Web Gateway policies scoped to the company, a team, one employee, and
  an employee list with no scope

### 16. SSL Inspection broke WhatsApp file uploads and macOS Software Update
**What happened:**
- **WhatsApp desktop:** text messages sent, but every photo and document
  failed to send.
- **System Settings › Software Update:** the check failed with
  `NSURLErrorDomain error -1012`.

**Cause:** both apps reject any certificate except the real one
(certificate pinning). Their hosts were not on the SSL Inspection bypass
list, so the agent intercepted the traffic and the apps dropped the
connection:
- WhatsApp: `mmg.whatsapp.net` and `media.*.whatsapp.net`
- Software Update: `swscan.apple.com`

**Fix (admin-api only; no agent update needed):** added `whatsapp.net`
and the Software Update hosts to `defaultMITMBypassDomains`. Agents pick up
the new list within 5 minutes.
- **Application Control:** blocking WhatsApp by host still works.

**Verified:** `softwareupdate -l` returned `-1012` until the enrolled Mac
refreshed its bypass list, then listed the available updates.
**Commits:** `4b30d04`, `fd6edbd`.
