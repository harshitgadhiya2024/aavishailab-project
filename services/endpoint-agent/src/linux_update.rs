//! Linux auto-update — the root half, run hourly by a systemd timer
//! (`aavishield-agent --system-update`, from aavishield-updater.timer).
//!
//! The agent itself runs as the signed-in person and can't install a .deb.
//! This mirrors the Windows service's update step instead:
//!
//! - The device's credentials come from an enrolled person's
//!   `~/.aavishield/config.json`, but the server is always the one built into
//!   this binary, never one named in that (user-editable) file.
//! - The package must be served by that same server, match the SHA-256 the
//!   authenticated version endpoint advertised, and say inside it that it is
//!   `aavishield-agent` at exactly the advertised version.
//! - It is installed with apt (which pulls in any new dependency); the
//!   package's postinst then restarts every signed-in person's agent.
//! - A package that failed to install is not tried again; the next release is.

use std::path::{Path, PathBuf};
use std::time::Duration;

const STATE_DIR: &str = "/var/lib/aavishield";
const FAILED_FILE: &str = "update-failed-sha256";

#[derive(serde::Deserialize)]
struct Manifest {
    version: String,
    #[serde(default)]
    artifacts: std::collections::HashMap<String, Artifact>,
}

#[derive(serde::Deserialize)]
struct Artifact {
    url: String,
    sha256: String,
}

/// Entry point for `--system-update`. Exits non-zero only when an install
/// was attempted and failed, so `systemctl status` shows it.
pub fn run() {
    if cfg!(debug_assertions) {
        println!("debug build — never updates itself");
        return;
    }
    if !is_root() {
        eprintln!("--system-update must run as root");
        std::process::exit(2);
    }
    let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("no runtime: {e}");
            std::process::exit(1);
        }
    };
    match rt.block_on(check_and_install()) {
        Ok(msg) => println!("{msg}"),
        Err(e) => {
            eprintln!("update failed: {e}");
            std::process::exit(1);
        }
    }
}

fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() == 0 }
}

/// (device_id, agent_key) of the first enrolled person on this machine whose
/// config points at the built-in server.
fn enrolled_credentials() -> Option<(String, String)> {
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    passwd.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        let uid: u32 = fields.get(2)?.parse().ok()?;
        if uid < 1000 || uid == 65534 {
            return None;
        }
        let home = fields.get(5)?;
        let raw = std::fs::read(Path::new(home).join(".aavishield/config.json")).ok()?;
        let config: crate::config::Config = serde_json::from_slice(&raw).ok()?;
        if origin(&config.admin_url) != origin(crate::config::DEFAULT_ADMIN_URL) {
            return None;
        }
        Some((config.device_id, config.agent_key))
    })
}

pub(crate) fn origin(url: &str) -> String {
    let url = url.trim().trim_end_matches('/').to_ascii_lowercase();
    match url.find("://") {
        Some(i) => {
            let rest = &url[i + 3..];
            format!("{}{}", &url[..i + 3], &rest[..rest.find('/').unwrap_or(rest.len())])
        }
        None => url,
    }
}

fn http() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .user_agent(concat!("AavishieldUpdater/", env!("AAVISHIELD_VERSION")))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())
}

async fn check_and_install() -> Result<String, String> {
    let Some((device_id, agent_key)) = enrolled_credentials() else {
        return Ok("no enrolled agent on this machine — nothing to update".into());
    };
    let url = format!("{}/internal/agent/version", crate::config::DEFAULT_ADMIN_URL);
    let resp = http()?.get(url).bearer_auth(format!("{device_id}:{agent_key}")).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() || resp.status() == reqwest::StatusCode::NO_CONTENT {
        return Ok(format!("no release offered (HTTP {})", resp.status()));
    }
    let manifest: Manifest = resp.json().await.map_err(|e| e.to_string())?;
    if !crate::update::version_gt(&manifest.version, crate::config::AGENT_VERSION) {
        return Ok(format!("up to date ({})", crate::config::AGENT_VERSION));
    }
    let Some(artifact) = manifest.artifacts.get("linux") else {
        return Ok(format!("{} has no Linux package", manifest.version));
    };
    let state = PathBuf::from(STATE_DIR);
    let failures = failures_for(&std::fs::read_to_string(state.join(FAILED_FILE)).unwrap_or_default(), &artifact.sha256);
    if failures >= MAX_ATTEMPTS {
        return Ok(format!("{} failed to install {failures} times — waiting for the next release", manifest.version));
    }
    if origin(&artifact.url) != origin(crate::config::DEFAULT_ADMIN_URL) {
        return Err(format!("refusing a package hosted at {}", artifact.url));
    }

    let bytes = http()?.get(&artifact.url).send().await.map_err(|e| e.to_string())?.bytes().await.map_err(|e| e.to_string())?;
    let actual = {
        use sha2::{Digest, Sha256};
        hex::encode(Sha256::digest(&bytes))
    };
    if !actual.eq_ignore_ascii_case(&artifact.sha256) {
        return Err(format!("sha256 {actual} != expected {}", artifact.sha256));
    }

    // A fresh root-only directory, so nobody can swap the file between the
    // checks below and apt.
    let dir = state.join("updates");
    let _ = std::fs::remove_dir_all(&dir);
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(|e| e.to_string())?;
    }
    let deb = dir.join(format!("aavishield-agent-{}.deb", manifest.version));
    std::fs::write(&deb, &bytes).map_err(|e| e.to_string())?;
    check_package(&deb, &manifest.version)?;

    println!("installing {} over {}", manifest.version, crate::config::AGENT_VERSION);
    let deb_arg = deb.to_string_lossy().to_string();
    let ok = if Path::new("/usr/bin/apt-get").exists() {
        std::process::Command::new("apt-get")
            // Another apt run (unattended-upgrades, a person) holds the lock
            // for a while; wait for it rather than fail.
            .args(["-o", "DPkg::Lock::Timeout=300", "install", "-y", "--no-install-recommends", &deb_arg])
            .env("DEBIAN_FRONTEND", "noninteractive")
            .status()
    } else {
        std::process::Command::new("dpkg").args(["-i", &deb_arg]).status()
    }
    .map(|s| s.success())
    .unwrap_or(false);
    let _ = std::fs::remove_dir_all(&dir);
    if !ok {
        let failures = failures + 1;
        let _ = std::fs::write(state.join(FAILED_FILE), format!("{} {failures}", artifact.sha256));
        return Err(format!("installing {} failed (attempt {failures} of {MAX_ATTEMPTS})", manifest.version));
    }
    let _ = std::fs::remove_file(state.join(FAILED_FILE));
    Ok(format!("updated to {}", manifest.version))
}

/// A package is tried this many times, an hour apart, before it is given up
/// on until the next release.
const MAX_ATTEMPTS: u32 = 3;

/// How many times this package (by sha256) has already failed, from
/// "<sha256> <count>".
fn failures_for(record: &str, sha256: &str) -> u32 {
    let mut parts = record.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some(sha), count) if sha.eq_ignore_ascii_case(sha256) => count.and_then(|c| c.parse().ok()).unwrap_or(1),
        _ => 0,
    }
}

/// The package must say it is this agent, at the advertised version.
fn check_package(deb: &Path, version: &str) -> Result<(), String> {
    let out = std::process::Command::new("dpkg-deb")
        .arg("-f")
        .arg(deb)
        .args(["Package", "Version"])
        .output()
        .map_err(|e| format!("dpkg-deb: {e}"))?;
    if !out.status.success() {
        return Err("dpkg-deb could not read the package".into());
    }
    check_fields(&String::from_utf8_lossy(&out.stdout), version)
}

fn check_fields(fields: &str, version: &str) -> Result<(), String> {
    let field = |name: &str| fields.lines().find_map(|l| l.strip_prefix(name).map(|v| v.trim().to_string()));
    match (field("Package:"), field("Version:")) {
        (Some(p), Some(v)) if p == "aavishield-agent" && v == version => Ok(()),
        (p, v) => Err(format!("package says {p:?} {v:?}, expected aavishield-agent {version}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_must_be_this_agent_at_the_advertised_version() {
        assert!(check_fields("Package: aavishield-agent\nVersion: 2.9.16\n", "2.9.16").is_ok());
        assert!(check_fields("Package: aavishield-agent\nVersion: 2.9.15\n", "2.9.16").is_err());
        assert!(check_fields("Package: evil\nVersion: 2.9.16\n", "2.9.16").is_err());
        assert!(check_fields("", "2.9.16").is_err());
    }

    #[test]
    fn test_a_failed_package_is_retried_a_few_times() {
        assert_eq!(failures_for("", "abc"), 0);
        assert_eq!(failures_for("abc 2", "ABC"), 2);
        assert_eq!(failures_for("abc", "abc"), 1);
        assert_eq!(failures_for("other 3", "abc"), 0, "a new release starts over");
    }

    #[test]
    fn test_origin_is_scheme_and_host() {
        assert_eq!(origin("https://API.aavishield.com/agent/packages/x.deb"), "https://api.aavishield.com");
        assert_ne!(origin("https://api.aavishield.com.evil.io/x"), origin("https://api.aavishield.com"));
    }
}
