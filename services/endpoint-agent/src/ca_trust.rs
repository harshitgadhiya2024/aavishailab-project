//! Installs this org's MITM root CA into the OS trust store — the one
//! piece of the SSL-inspection story `config::mitm_ca_trusted`'s own doc
//! comment marked out of scope, and the reason HTTPS blocks never showed
//! the branded page: `mitm.rs`'s `MitmEngine` already gates interception
//! on `mitm_ca_trusted()` — `state.enabled = body.enabled &&
//! (self.ca_trusted)()` — and `/internal/agent/ca-cert` already exists
//! server-side to hand out the certificate. Nothing was missing from the
//! interception path itself; nothing had ever fetched the certificate and
//! flipped that marker.
//!
//! macOS trusts it in the login keychain, Linux in the user's NSS
//! databases (both without root), Windows through the SYSTEM service.

use crate::http_client::AgentClient;

/// Just the one field this module needs from `/internal/agent/mitm-config`
/// — a small, deliberate duplication of `mitm.rs`'s own (private) response
/// shape rather than making that struct or its field `pub` just to share
/// it. This module only ever asks "does the org's policy want inspection
/// at all", never the bypass list `mitm.rs` itself owns and refreshes on
/// its own loop.
///
/// `#[cfg(target_os = "macos")]`, matching its one call site: the non-macOS
/// `install_if_needed` below never reaches it, so on Linux/Windows CI this
/// would otherwise be a real, if harmless, dead-code warning — caught by
/// `cargo clippy -D warnings` failing every push while this was ungated.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[derive(serde::Deserialize, Default)]
struct MitmConfigResponse {
    #[serde(default)]
    enabled: bool,
}

/// Fetches the org's CA and installs it into the current user's own login
/// keychain trust settings, then writes the marker `mitm_ca_trusted()`
/// checks for.
///
/// The login keychain, not the System one, and deliberately so — this was
/// the second design here, not the first. The first tried
/// `security add-trusted-cert -d` into `/Library/Keychains/System.keychain`
/// via `osascript ... with administrator privileges`, the same elevation
/// `uninstall.rs` already uses for removing this exact certificate. It
/// failed every time, from a real LaunchAgent, with `SecTrustSettingsSet
/// TrustSettings: The authorization was denied since no user interaction
/// was possible` — confirmed (not guessed) live: `LimitLoadToSessionType:
/// Aqua` on the job didn't change it, and neither did making the app's own
/// window frontmost and on-screen first. macOS does not consider a hidden,
/// `LSUIElement` background agent — which is what this is, by design —
/// eligible to own a modal admin-authorization sheet, no matter which
/// session it's attached to.
///
/// The login keychain needs no such escalation, because it doesn't need
/// root: it's a trust decision the logged-in user is already allowed to
/// make about their own keychain, evaluated the same as any other user
/// or admin trust-settings domain macOS walks when a browser or curl
/// checks a certificate chain — Safari, Chrome and this agent's own
/// terminated connections all honour it. That's the whole requirement:
/// this proxy only ever needs *this user's* traffic trusted, never the
/// whole machine's every account. Confirmed on the same box: the same
/// `security add-trusted-cert` command against the login keychain (no
/// `-d`, no osascript) surfaced a real, answerable confirmation dialog —
/// "authorization was canceled" rather than "no interaction was possible"
/// — proving the dialog is genuinely reachable here.
///
/// Idempotent and safe to call on every start: it checks the marker first,
/// so a device that already trusts the CA never sees the prompt again.
/// Only runs when the org's policy has SSL inspection turned on at all
/// (checked via `/internal/agent/mitm-config`, the same source mitm.rs's
/// own refresh loop reads) — a device whose org never asked for HTTPS
/// inspection is never shown this dialog.
#[cfg(target_os = "macos")]
pub async fn install_if_needed(client: &AgentClient) {
    if crate::config::mitm_ca_trusted() {
        return;
    }

    match client.get("/internal/agent/mitm-config").await {
        Ok(resp) if resp.status().is_success() => match resp.json::<MitmConfigResponse>().await {
            Ok(cfg) if cfg.enabled => {}
            Ok(_) => return, // org's policy doesn't want SSL inspection — never prompt for it
            Err(e) => {
                tracing::debug!(error = %e, "could not parse MITM config — skipping CA install for now");
                return;
            }
        },
        Ok(resp) => {
            tracing::debug!(status = %resp.status(), "could not fetch MITM config — skipping CA install for now");
            return;
        }
        Err(e) => {
            tracing::debug!(error = %e, "could not reach admin-api for MITM config — skipping CA install for now");
            return;
        }
    }

    let cert_pem = match client.get("/internal/agent/ca-cert").await {
        Ok(resp) if resp.status().is_success() => match resp.text().await {
            Ok(pem) => pem,
            Err(e) => {
                tracing::warn!(error = %e, "could not read the CA certificate response");
                return;
            }
        },
        Ok(resp) => {
            tracing::debug!(status = %resp.status(), "CA certificate not available yet");
            return;
        }
        Err(e) => {
            tracing::debug!(error = %e, "could not fetch the CA certificate");
            return;
        }
    };
    if cert_pem.is_empty() {
        return;
    }

    // Kept in state_dir, not a throwaway temp file: `security` needs a
    // real path to read from inside the elevated shell script below, and
    // leaving it here (world-readable, like the marker) means a support
    // engineer can verify which certificate got installed without asking
    // the agent to fetch it again.
    let cert_path = crate::config::state_dir().join("ca.pem");
    if let Some(dir) = cert_path.parent() {
        if let Err(e) = tokio::fs::create_dir_all(dir).await {
            tracing::warn!(error = %e, "could not create the state directory for the CA certificate");
            return;
        }
    }
    if let Err(e) = tokio::fs::write(&cert_path, &cert_pem).await {
        tracing::warn!(error = %e, "could not write the CA certificate to disk");
        return;
    }

    let cert_path_str = cert_path.to_string_lossy().into_owned();
    let result = tokio::task::spawn_blocking(move || install_into_login_keychain(&cert_path_str)).await;

    let installed = matches!(result, Ok(Ok(())));
    match &result {
        Ok(Ok(())) => tracing::info!("MITM root CA installed and trusted — HTTPS inspection is now active"),
        Ok(Err(e)) => tracing::warn!(error = %e, "could not install the MITM root CA — HTTPS traffic stays in blind-tunnel mode"),
        Err(e) => tracing::warn!(error = %e, "CA installation task panicked"),
    }

    if installed {
        let marker = crate::config::state_dir().join("ca-trusted");
        if let Err(e) = tokio::fs::write(&marker, b"").await {
            tracing::warn!(error = %e, "CA is trusted but the marker file could not be written — will retry the (harmless, already-trusted) install next cycle");
        }
    }
}

/// Linux: no root needed either. Chrome, Chromium, Edge and Brave read
/// trust from the user's own NSS database (`~/.pki/nssdb`), and Firefox
/// from each profile's `cert9.db`; `certutil` (libnss3-tools, a package
/// dependency) adds the org CA to every one of them. Until this existed,
/// every HTTPS block on Linux showed the browser's "site can't be reached"
/// error instead of the block page, with no way to ask for access.
///
/// A Firefox profile created later is picked up on the next cycle, which
/// is why this keeps running after the marker exists.
#[cfg(target_os = "linux")]
pub async fn install_if_needed(client: &AgentClient) {
    let marker = crate::config::state_dir().join("ca-trusted");
    let cert_path = crate::config::state_dir().join("ca.pem");
    if crate::config::mitm_ca_trusted() {
        if cert_path.exists() {
            let path = cert_path.clone();
            let _ = tokio::task::spawn_blocking(move || linux::trust_in_all(&path, false)).await;
        }
        return;
    }
    if !org_wants_inspection(client).await {
        return;
    }
    let Some(pem) = fetch_ca_pem(client).await else { return };
    if let Err(e) = tokio::fs::create_dir_all(crate::config::state_dir()).await {
        tracing::warn!(error = %e, "could not create the state directory for the CA certificate");
        return;
    }
    if let Err(e) = tokio::fs::write(&cert_path, &pem).await {
        tracing::warn!(error = %e, "could not write the CA certificate to disk");
        return;
    }
    let path = cert_path.clone();
    let result = tokio::task::spawn_blocking(move || linux::trust_in_all(&path, true)).await;
    match result {
        Ok(Ok(())) => {
            tracing::info!("MITM root CA trusted for this user's browsers — HTTPS inspection is now active");
            if let Err(e) = tokio::fs::write(&marker, b"").await {
                tracing::warn!(error = %e, "CA is trusted but the marker file could not be written");
                return;
            }
            // Browsers read their trust stores at start-up: one already
            // open would reject every inspected site. Same restart the
            // proxy itself gets when protection turns on.
            tokio::spawn(crate::app_control::close_running_browsers());
        }
        Ok(Err(e)) => tracing::warn!(error = %e, "could not trust the MITM root CA — HTTPS traffic stays in blind-tunnel mode"),
        Err(e) => tracing::warn!(error = %e, "CA installation task panicked"),
    }
}

#[cfg(target_os = "linux")]
async fn org_wants_inspection(client: &AgentClient) -> bool {
    match client.get("/internal/agent/mitm-config").await {
        Ok(resp) if resp.status().is_success() => {
            resp.json::<MitmConfigResponse>().await.map(|c| c.enabled).unwrap_or(false)
        }
        _ => false,
    }
}

#[cfg(target_os = "linux")]
async fn fetch_ca_pem(client: &AgentClient) -> Option<String> {
    match client.get("/internal/agent/ca-cert").await {
        Ok(resp) if resp.status().is_success() => resp.text().await.ok().filter(|p| !p.is_empty()),
        Ok(resp) => {
            tracing::debug!(status = %resp.status(), "CA certificate not available yet");
            None
        }
        Err(e) => {
            tracing::debug!(error = %e, "could not fetch the CA certificate");
            None
        }
    }
}

#[cfg(target_os = "linux")]
pub mod linux {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// The name the certificate is filed under in every NSS database —
    /// also what the package's prerm deletes by.
    pub const NSS_NICKNAME: &str = "Aavishield Inspection CA";

    /// Every NSS database this user's browsers read trust from.
    /// The first is Chrome's own and is created if missing; the rest
    /// (snap Chromium, Firefox profiles of every packaging) only where a
    /// browser already made one.
    pub fn nss_databases(home: &Path) -> Vec<PathBuf> {
        let mut dbs = vec![home.join(".pki/nssdb")];
        let chromium_snap = home.join("snap/chromium/current/.pki/nssdb");
        if chromium_snap.join("cert9.db").exists() {
            dbs.push(chromium_snap);
        }
        for root in [".mozilla/firefox", "snap/firefox/common/.mozilla/firefox", ".var/app/org.mozilla.firefox/.mozilla/firefox"] {
            let Ok(entries) = std::fs::read_dir(home.join(root)) else { continue };
            for e in entries.flatten() {
                if e.path().join("cert9.db").exists() {
                    dbs.push(e.path());
                }
            }
        }
        dbs
    }

    /// Adds the CA to every database that doesn't have it yet. Succeeds
    /// when Chrome's database trusts it; a Firefox profile that fails is
    /// logged and retried next cycle.
    pub fn trust_in_all(cert: &Path, log_each: bool) -> Result<(), String> {
        let home = PathBuf::from(std::env::var("HOME").map_err(|_| "HOME is not set".to_string())?);
        let mut chrome_ok = false;
        for (i, db) in nss_databases(&home).into_iter().enumerate() {
            let result = trust_in(&db, cert, i == 0);
            if i == 0 {
                chrome_ok = result.is_ok();
            }
            match result {
                Ok(true) if log_each || i > 0 => tracing::info!(db = %db.display(), "organisation CA added to NSS database"),
                Ok(_) => {}
                Err(e) => tracing::warn!(db = %db.display(), error = %e, "could not add the organisation CA to an NSS database"),
            }
        }
        if chrome_ok { Ok(()) } else { Err("the browser certificate database could not be updated (is libnss3-tools installed?)".into()) }
    }

    /// Ok(true) when the certificate was added, Ok(false) when it was
    /// already there.
    fn trust_in(db: &Path, cert: &Path, create: bool) -> Result<bool, String> {
        let dir = format!("sql:{}", db.display());
        if create && !db.join("cert9.db").exists() {
            std::fs::create_dir_all(db).map_err(|e| e.to_string())?;
            run(&["-N", "-d", &dir, "--empty-password"])?;
        }
        if run(&["-L", "-d", &dir, "-n", NSS_NICKNAME]).is_ok() {
            return Ok(false);
        }
        let cert = cert.to_string_lossy();
        run(&["-A", "-d", &dir, "-n", NSS_NICKNAME, "-t", "C,,", "-i", &cert])?;
        Ok(true)
    }

    fn run(args: &[&str]) -> Result<(), String> {
        let out = Command::new("certutil").args(args).output().map_err(|e| format!("certutil: {e}"))?;
        if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn finds_chrome_and_every_firefox_profile() {
            let home = std::env::temp_dir().join(format!("aavi-nss-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&home);
            for p in [".mozilla/firefox/abc.default-release", "snap/firefox/common/.mozilla/firefox/x.default"] {
                std::fs::create_dir_all(home.join(p)).unwrap();
                std::fs::write(home.join(p).join("cert9.db"), b"").unwrap();
            }
            // A profile folder Firefox hasn't initialised yet is skipped.
            std::fs::create_dir_all(home.join(".mozilla/firefox/empty")).unwrap();
            let dbs = nss_databases(&home);
            assert_eq!(dbs[0], home.join(".pki/nssdb"), "Chrome's database always comes first");
            assert_eq!(dbs.len(), 3);
            let _ = std::fs::remove_dir_all(&home);
        }
    }
}

/// Windows: the agent runs as the signed-in person, who cannot add a root
/// to the machine store, and the per-user store would ask them to click
/// through a security warning. The Aavishield service (service.rs, running
/// as SYSTEM) installs the org CA into LocalMachine\Root instead. All this
/// side does is learn which certificate is this org's, so `windows_trusted`
/// can tell whether the service has put it there yet.
#[cfg(target_os = "windows")]
pub async fn install_if_needed(client: &AgentClient) {
    if windows_trusted() {
        return;
    }
    let pem = match client.get("/internal/agent/ca-cert").await {
        Ok(resp) if resp.status().is_success() => resp.text().await.unwrap_or_default(),
        Ok(resp) => {
            tracing::debug!(status = %resp.status(), "CA certificate not available yet");
            return;
        }
        Err(e) => {
            tracing::debug!(error = %e, "could not fetch the CA certificate");
            return;
        }
    };
    match thumbprint(&pem) {
        Some(t) => *ORG_CA_THUMBPRINT.lock().unwrap() = Some(t),
        None => tracing::warn!("the server's CA certificate could not be parsed"),
    }
}

#[cfg(target_os = "windows")]
static ORG_CA_THUMBPRINT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// True once this org's CA is a trusted root for the whole machine. Read
/// from HKLM, which only an administrator or SYSTEM can write, so nothing
/// the signed-in person does can make this lie.
#[cfg(target_os = "windows")]
pub fn windows_trusted() -> bool {
    let Some(thumb) = ORG_CA_THUMBPRINT.lock().unwrap().clone() else { return false };
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(format!("SOFTWARE\\Microsoft\\SystemCertificates\\ROOT\\Certificates\\{thumb}"))
        .is_ok()
}

/// SHA-1 of the first certificate's DER, upper-case hex — the name Windows
/// files a certificate under in its stores.
#[cfg(target_os = "windows")]
pub fn thumbprint(pem: &str) -> Option<String> {
    use sha1::{Digest, Sha1};
    let der = rustls_pemfile::certs(&mut pem.as_bytes()).next()?.ok()?;
    Some(hex::encode_upper(Sha1::digest(der.as_ref())))
}

/// Adds the certificate as a trusted root to the current user's login
/// keychain — no elevation, no `osascript`, just `security` run directly.
/// macOS still surfaces its own confirmation dialog for changing trust
/// settings (this is a real, user-visible security decision — installing
/// a root CA — and macOS is right to always ask), but it's the keychain's
/// own access-control prompt, not `AuthorizationExecuteWithPrivileges`,
/// and it does not require this process to be an elevated, foreground, or
/// even visible one to reach the person.
///
/// `-r trustRoot` is what makes this a CA trust anchor rather than a
/// single leaf certificate — carried over from the System-keychain
/// attempt this replaced, which itself carried it over from Python's
/// original `_install_ca_darwin`. No `-d`: that flag targets the System
/// (not per-keychain) trust store specifically, which is the one thing
/// this version deliberately does not do.
#[cfg(target_os = "macos")]
fn install_into_login_keychain(cert_path: &str) -> Result<(), String> {
    let keychain = std::env::var("HOME").unwrap_or_default() + "/Library/Keychains/login.keychain-db";
    let output = std::process::Command::new("/usr/bin/security")
        .args(["add-trusted-cert", "-r", "trustRoot", "-k", &keychain, cert_path])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        // User-cancelled looks identical to a real failure here; both
        // leave the marker absent and MITM off, which is the correct,
        // safe outcome either way — nothing to distinguish for a retry
        // that will just ask again next cycle.
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
