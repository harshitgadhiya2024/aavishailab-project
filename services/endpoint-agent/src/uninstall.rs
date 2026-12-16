//! Removes the connector — a port of Python's `begin_uninstall` +
//! `_uninstall_darwin`.
//!
//! Removal is a company decision, not the employee's: the server verifies
//! a company administrator's credentials before anything is deleted (see
//! `AuthorizeUninstall` in admin-api), and this module's job is entirely
//! downstream of that — ask the server, then, only on success, remove the
//! connector from this machine.

use crate::http_client::AgentClient;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct AuthorizeRequest<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize, Default)]
struct ErrorBody {
    #[serde(default)]
    error: String,
}

/// Verifies the administrator's credentials with the server, and — only on
/// success — kicks off the platform uninstaller as its own detached task
/// (matching Python's background thread: this returns as soon as
/// authorization is settled, not after removal finishes).
pub async fn authorize_and_run(client: &AgentClient, email: &str, password: &str) -> Result<(), String> {
    let body = AuthorizeRequest { email, password };
    // Unchecked: older servers answer a wrong administrator password with
    // 401, which must not read as this device's key being revoked.
    let resp = match client.post_json_unchecked("/internal/agent/lifecycle/authorize-uninstall", &body).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(error = %e, "uninstall authorization failed");
            return Err("Could not reach the server to check those credentials.".to_string());
        }
    };

    let status = resp.status();
    if status.is_success() {
        let portal_url = client.config().portal_url.clone();
        // "Let the window paint its confirmation first" — same one-second
        // grace Python's `_run_uninstaller` gives, so the person sees the
        // success state land before their screen starts changing under
        // them (a system-proxy reset, an admin prompt on macOS, a new
        // browser tab on Windows/Linux).
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            let _ = crate::system_proxy::clear_system_proxy().await;
            run_platform_uninstaller(&portal_url);
        });
        return Ok(());
    }

    if status.as_u16() == 429 {
        return Err("Too many attempts. Wait a minute and try again.".to_string());
    }

    let detail: ErrorBody = resp.json().await.unwrap_or_default();
    Err(if detail.error.is_empty() { "Those administrator credentials were not accepted.".to_string() } else { detail.error })
}

/// Runs the OS-appropriate removal. Best-effort throughout, matching the
/// Python original: a failed removal step is logged, never panics, and
/// never blocks anything else in the process (there is nothing else left
/// running by the time this is worth calling anyway — enforcement already
/// stopped mattering the moment a company administrator approved removal).
///
/// Two platform-gated definitions, not one function with a `#[cfg]`
/// branch inside it: macOS needs nothing from `portal_url` and Windows/
/// Linux need nothing else, and a single shared signature would leave
/// whichever half is compiled out with an unused-parameter warning on the
/// other platform.
#[cfg(target_os = "macos")]
fn run_platform_uninstaller(_portal_url: &str) {
    uninstall_macos();
}

/// Windows/Linux removal is the OS package manager's job (MSI/dpkg
/// already know how to remove what they installed); the portal serves a
/// script/uninstaller for the rare manual-install case.
#[cfg(target_os = "linux")]
fn run_platform_uninstaller(portal_url: &str) {
    crate::enroll_interactive::open_in_browser(&format!("{}/dashboard/download", portal_url.trim_end_matches('/')));
}

/// Windows: removes the .msi through Windows Installer, which asks for
/// administrator rights (UAC) — the administrator who just authorised this
/// is the person at the keyboard. The installer's own cleanup step then
/// restores the proxy and removes the trusted CA.
#[cfg(target_os = "windows")]
fn run_platform_uninstaller(portal_url: &str) {
    match installed_product_code() {
        Some(code) if crate::win::run_elevated("msiexec.exe", &format!("/x {code} /qb")) => {
            tracing::info!(product = %code, "uninstall started");
        }
        found => {
            tracing::warn!(?found, "could not start the Windows uninstaller — opening Settings > Apps instead");
            if !crate::win::open_url("ms-settings:appsfeatures") {
                crate::enroll_interactive::open_in_browser(&format!("{}/dashboard/download", portal_url.trim_end_matches('/')));
            }
        }
    }
}

/// The {GUID} Windows Installer registered this agent under. It changes
/// with every version (MajorUpgrade), so it is looked up, not hardcoded.
#[cfg(target_os = "windows")]
fn installed_product_code() -> Option<String> {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
    let root = winreg::RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall", KEY_READ | KEY_WOW64_64KEY)
        .ok()?;
    root.enum_keys().flatten().find(|code| {
        code.starts_with('{')
            && root.open_subkey(code).ok().and_then(|k| k.get_value::<String, _>("DisplayName").ok()).is_some_and(|n| n == "Aavishield Agent")
    })
}

/// Removes the connector from this Mac.
///
/// Needs root (LaunchAgent/LaunchDaemon plists, /Applications, the trusted
/// CA), so it goes through the same osascript admin prompt CA installation
/// uses. Authorization to *do* this was already granted by a company
/// administrator server-side (see `authorize_and_run`); this prompt is
/// macOS's own requirement for touching those locations, not a second
/// approval — the same distinction the Python original's own comment
/// draws.
///
/// The exact paths mirror the Python original's packaging layout
/// (`/Applications/Aavishield.app`, the LaunchAgent/LaunchDaemon plists,
/// `/etc/aavishield`) so this is ready the moment Rust packaging lands —
/// today there is nothing at those paths yet, since the Rust connector
/// has no packaging of its own (see REQUIREMENT_AUDIT_AND_PLAN.md, Phase
/// 4), so every step below is a correctly-targeted no-op on this build
/// until then.
/// Clears this app's Screen Recording and Input Monitoring grants from the
/// system Privacy list on uninstall, so a later reinstall starts from a
/// single clean, ungranted entry instead of a stale one.
///
/// Why it is needed: both permissions are keyed to the app's signing
/// identity, which for ad-hoc signing (no Developer ID) is the cdhash —
/// and the cdhash changes with every build. So each new version is a
/// different app to TCC, its grant does not carry over, and the previous
/// build's row is left in Settings › Privacy switched on but pointing at
/// an identity nothing on disk has any more. Uninstalling without this
/// leaves that row behind; reinstalling then adds another beside it, and
/// the list fills with entries that read "granted" next to an agent that
/// cannot use any of them — observed exactly that way, two live rows for
/// one working install.
///
/// Run here in the connector's own process, which is the console user's,
/// not in the root osascript block below: `tccutil` acts on the invoking
/// user's TCC context and root's is not the logged-in user's — the same
/// reason `state_dir` is resolved out here rather than inside that block.
/// It matches on the bundle identifier the build now signs with
/// (com.aavishield.agent); a legacy build signed under the linker's
/// hash-based identifier cannot be addressed this way, but those could
/// not hold a usable grant in the first place, so there is nothing to
/// clear for them.
#[cfg(target_os = "macos")]
fn reset_tcc_permissions() {
    // "ScreenCapture" = Screen Recording, "ListenEvent" = Input
    // Monitoring — the TCC service names, not the Settings labels.
    for service in ["ScreenCapture", "ListenEvent"] {
        let _ = std::process::Command::new("/usr/bin/tccutil")
            .args(["reset", service, "com.aavishield.agent"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

#[cfg(target_os = "macos")]
fn uninstall_macos() {
    // Must match mitm/ca.go's actual Subject.CommonName exactly — this
    // used to say "Aavishield Root CA", a name the server-issued
    // certificate has never had (it has always been "...SSL Inspection
    // CA"), so this step deleted nothing, on any machine, ever.
    const CA_COMMON_NAME: &str = "Aavishield SSL Inspection CA";

    // Before the elevated block removes the app: clear the Privacy grants
    // while still running as the console user (see this function's doc).
    reset_tcc_permissions();
    // Resolved here, in the connector's own (non-elevated) process, not
    // inside the shell string below: that whole string runs as root via
    // osascript's "with administrator privileges", where $HOME resolves to
    // root's home rather than the actual logged-in user's — the same
    // reason build-rust.sh's postinstall looks up the console user
    // explicitly instead of trusting $HOME.
    let state_dir = shell_quote(&crate::config::state_dir().to_string_lossy());
    let rm_state_dir = format!("/bin/rm -rf {state_dir}");
    // Resolved here, the same way and for the same reason as state_dir
    // just above: the shell string below runs as root via osascript's
    // admin prompt, where `$HOME` would resolve to root's home, not the
    // logged-in user's — whose keychain (see ca_trust.rs: the CA is
    // installed into the login keychain, not System) this actually needs
    // to reach.
    let login_keychain = directories::BaseDirs::new().map(|d| d.home_dir().join("Library/Keychains/login.keychain-db"));
    let login_keychain_quoted = login_keychain.as_deref().map(|p| shell_quote(&p.to_string_lossy()));
    let steps = [
        "/bin/launchctl bootout system /Library/LaunchDaemons/com.aavishield.catrust.plist 2>/dev/null",
        &format!("/bin/launchctl bootout gui/{}/com.aavishield.agent 2>/dev/null", unsafe { libc::getuid() }),
        "/bin/rm -f /Library/LaunchDaemons/com.aavishield.catrust.plist /Library/LaunchAgents/com.aavishield.agent.plist",
        "/bin/rm -rf /Applications/Aavishield.app /etc/aavishield /usr/local/aavishield",
        // ~/.aavishield holds config.json (this device's saved enrollment)
        // and enroll.json (a dropped token, if one was ever left). Leaving
        // either behind is exactly why a reinstall on the same machine
        // "automatically connects" again — config::load()/find_enroll_token()
        // find it before the GUI ever shows a Connect button, silently
        // reusing (or re-consuming) a token instead of enrolling fresh.
        &rm_state_dir,
        "/usr/sbin/pkgutil --forget com.aavishield.agent 2>/dev/null",
        // ca_trust.rs installs into the *login* keychain, not System — see
        // its own doc comment for why (a System-keychain install needs a
        // root prompt this hidden, LSUIElement agent could never actually
        // get answered; the login keychain needs no elevation and covers
        // exactly the scope this proxy needs, this user's own traffic).
        // Deleted here from both keychains regardless: the login one for
        // every real install, the System one only ever matters for a
        // machine that carries a leftover cert from an earlier build that
        // tried the System-keychain approach — harmless to also attempt
        // and skip silently where there's nothing to remove.
        &login_keychain_quoted
            .as_deref()
            .map(|kc| format!("/usr/bin/security delete-certificate -c {} {kc} 2>/dev/null", shell_quote(CA_COMMON_NAME)))
            .unwrap_or_else(|| "true".to_string()),
        &format!(
            "/usr/bin/security delete-certificate -c {} /Library/Keychains/System.keychain 2>/dev/null",
            shell_quote(CA_COMMON_NAME)
        ),
        "true", // keeps the whole chain's exit status 0 so osascript doesn't error
    ]
    .join(" ; ");

    let escaped = steps.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "do shell script \"{escaped}\" with administrator privileges with prompt \"Aavishield needs your permission to remove the connector.\""
    );

    let result = std::process::Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(&script)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    if let Err(e) = result {
        tracing::warn!(error = %e, "uninstall command failed");
    }
}

/// Single-quotes a value for embedding in the shell string above — the CA
/// common name is a fixed constant here, not user input, but quoting it
/// properly costs nothing and matches the Python original's `shlex.quote`.
#[cfg(target_os = "macos")]
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn test_shell_quote_wraps_in_single_quotes() {
        assert_eq!(shell_quote("Aavishield Root CA"), "'Aavishield Root CA'");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_shell_quote_escapes_embedded_single_quotes() {
        assert_eq!(shell_quote("O'Brien"), r"'O'\''Brien'");
    }

    #[test]
    fn test_error_body_defaults_to_empty_on_missing_field() {
        let parsed: ErrorBody = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.error, "");
    }
}
