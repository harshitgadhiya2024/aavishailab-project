//! Recognising a blocked application that was renamed.
//!
//! Application control matches a process by its executable's name and path.
//! Copying `AnyDesk.exe` to `notes.exe`, or `/usr/bin/openvpn` to
//! `/tmp/x`, got past that. Two things survive a rename:
//!
//! - **Windows:** the name a program gives itself in its version resource
//!   (OriginalFilename / InternalName), read from the file itself.
//! - **Every platform:** the file's contents. The SHA-256 of a blocked
//!   application's executable is learned when it is first stopped by name,
//!   and on Linux also read from where the app is installed. A process whose
//!   executable has the same contents is that application, whatever it is
//!   called. To keep this cheap only a file of a known size is hashed.
//!
//! Not fingerprinted: Electron and Chromium shells. Their executable is the
//! same stock binary in many unrelated apps (the app is in its resources),
//! so its hash would catch other apps too.

use crate::app_control::Matcher;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

/// Bigger than any real app's executable is hashed only when its size matches
/// exactly, but nothing past this is hashed at all.
const MAX_HASH_BYTES: u64 = 400 * 1024 * 1024;
/// Smaller than this is a launcher stub, not an application.
const MIN_HASH_BYTES: u64 = 64 * 1024;
const MAX_FINGERPRINTS: usize = 512;
const FINGERPRINTS_FILE: &str = "app-fingerprints.json";

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq, Debug)]
struct Fingerprint {
    size: u64,
    sha256: String,
    app_id: String,
}

fn fingerprints() -> &'static Mutex<Vec<Fingerprint>> {
    static FP: OnceLock<Mutex<Vec<Fingerprint>>> = OnceLock::new();
    FP.get_or_init(|| {
        let saved = std::fs::read(crate::config::state_dir().join(FINGERPRINTS_FILE))
            .ok()
            .and_then(|b| serde_json::from_slice::<Vec<Fingerprint>>(&b).ok())
            .unwrap_or_default();
        Mutex::new(saved)
    })
}

/// The controlled application a renamed executable really is, if any.
pub fn identify(matchers: &[Matcher], exe_path: &str) -> Option<Matcher> {
    if let Some(m) = by_embedded_name(matchers, exe_path) {
        return Some(m);
    }
    let app_id = by_contents(exe_path)?;
    matchers.iter().find(|m| m.app_id == app_id).cloned()
}

#[cfg(target_os = "windows")]
fn by_embedded_name(matchers: &[Matcher], exe_path: &str) -> Option<Matcher> {
    let names = embedded_names(exe_path);
    if names.is_empty() {
        return None;
    }
    matchers
        .iter()
        .find(|m| m.process_names.iter().any(|p| names.iter().any(|n| same_program(n, p))))
        .cloned()
}

#[cfg(not(target_os = "windows"))]
fn by_embedded_name(_matchers: &[Matcher], _exe_path: &str) -> Option<Matcher> {
    None
}

/// `anydesk.exe` is `AnyDesk` and `anydesk.exe`; a name with no extension
/// in a version resource ("AnyDesk") is the program too.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn same_program(embedded: &str, catalog: &str) -> bool {
    let strip = |s: &str| {
        let s = s.trim().to_lowercase();
        s.strip_suffix(".exe").map(str::to_string).unwrap_or(s)
    };
    let (e, c) = (strip(embedded), strip(catalog));
    !e.is_empty() && e == c
}

/// Cached per file (path, size and modification time), so a program run
/// over and over is read once.
#[cfg(target_os = "windows")]
fn embedded_names(exe_path: &str) -> Vec<String> {
    type FileKey = (String, u64, Option<std::time::SystemTime>);
    static CACHE: OnceLock<Mutex<std::collections::HashMap<FileKey, Vec<String>>>> = OnceLock::new();
    let meta = std::fs::metadata(exe_path).ok();
    let key = (exe_path.to_lowercase(), meta.as_ref().map_or(0, |m| m.len()), meta.and_then(|m| m.modified().ok()));
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().unwrap().get(&key) {
        return hit.clone();
    }
    let names = crate::win::version_names(exe_path);
    let mut cache = cache.lock().unwrap();
    if cache.len() > 4096 {
        cache.clear();
    }
    cache.insert(key, names.clone());
    names
}

fn by_contents(exe_path: &str) -> Option<String> {
    let size = regular_file_size(Path::new(exe_path))?;
    let candidates: Vec<Fingerprint> = fingerprints().lock().unwrap().iter().filter(|f| f.size == size).cloned().collect();
    if candidates.is_empty() {
        return None;
    }
    let sha = sha256_file(Path::new(exe_path))?;
    candidates.into_iter().find(|f| f.sha256 == sha).map(|f| f.app_id)
}

/// Remembers the contents of an executable that was just stopped as
/// `app_id`, so a renamed copy of it is stopped too.
pub fn learn(exe_path: &str, app_id: &str) {
    let path = Path::new(exe_path);
    let Some(size) = regular_file_size(path) else { return };
    if is_shell_runtime(path) {
        return;
    }
    {
        let fps = fingerprints().lock().unwrap();
        if fps.iter().any(|f| f.size == size && f.app_id == app_id) {
            // The same app at the same size is almost surely already known;
            // hashing again on every block would be waste.
            return;
        }
    }
    let Some(sha256) = sha256_file(path) else { return };
    let fp = Fingerprint { size, sha256, app_id: app_id.to_string() };
    let mut fps = fingerprints().lock().unwrap();
    if fps.contains(&fp) {
        return;
    }
    fps.push(fp);
    if fps.len() > MAX_FINGERPRINTS {
        let excess = fps.len() - MAX_FINGERPRINTS;
        fps.drain(..excess);
    }
    if cfg!(test) {
        return;
    }
    if let Ok(json) = serde_json::to_vec(&*fps) {
        let _ = std::fs::write(crate::config::state_dir().join(FINGERPRINTS_FILE), json);
    }
}

/// Linux: learns the installed executables of every blocked application up
/// front, so a renamed copy is caught even if the original never ran here.
#[cfg(target_os = "linux")]
pub fn learn_installed(matchers: &[Matcher]) {
    const BIN_DIRS: &[&str] = &["/usr/bin", "/usr/sbin", "/bin", "/sbin", "/usr/local/bin", "/usr/local/sbin"];
    for m in matchers.iter().filter(|m| m.action != "alert") {
        for name in &m.process_names {
            if name.is_empty() || name.contains(['/', ' ']) {
                continue;
            }
            for dir in BIN_DIRS {
                let p = Path::new(dir).join(name);
                if let Some(s) = p.to_str() {
                    learn(s, &m.app_id);
                }
            }
            // Vendor installs under /opt: /opt/<app>/<name>, one level deeper too.
            if let Ok(entries) = std::fs::read_dir("/opt") {
                for e in entries.flatten() {
                    for p in [e.path().join(name), e.path().join("bin").join(name)] {
                        if let Some(s) = p.to_str() {
                            learn(s, &m.app_id);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn learn_installed(_matchers: &[Matcher]) {}

/// The size of a real file (never through a symlink — /snap/bin/* all point
/// at the same snap launcher), if it is in the range worth hashing.
fn regular_file_size(path: &Path) -> Option<u64> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let size = meta.len();
    (MIN_HASH_BYTES..=MAX_HASH_BYTES).contains(&size).then_some(size)
}

/// An Electron or Chromium shell: the app is in its resources, and the
/// executable itself is shared with unrelated apps.
fn is_shell_runtime(path: &Path) -> bool {
    let Some(dir) = path.parent() else { return false };
    if ["resources.pak", "chrome_100_percent.pak", "icudtl.dat", "v8_context_snapshot.bin"].iter().any(|f| dir.join(f).exists()) {
        return true;
    }
    // macOS: <App>.app/Contents/MacOS/<exe> next to Contents/Frameworks/Electron Framework.framework.
    dir.parent().is_some_and(|contents| contents.join("Frameworks/Electron Framework.framework").exists())
}

fn sha256_file(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matcher(app_id: &str, names: &[&str]) -> Matcher {
        serde_json::from_value(serde_json::json!({
            "app_id": app_id, "name": app_id, "action": "block", "process_names": names,
        }))
        .unwrap()
    }

    #[test]
    fn test_embedded_names_match_with_or_without_exe() {
        assert!(same_program("anydesk.exe", "AnyDesk"));
        assert!(same_program("AnyDesk", "anydesk.exe"));
        assert!(!same_program("ping.exe", "anydesk.exe"));
        assert!(!same_program("", ""));
    }

    #[test]
    fn test_a_renamed_copy_is_recognised_by_its_contents() {
        let dir = std::env::temp_dir().join(format!("aavi-ident-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("vpnclient");
        let renamed = dir.join("notes");
        let other = dir.join("other");
        let body: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&original, &body).unwrap();
        std::fs::write(&renamed, &body).unwrap();
        let mut different = body.clone();
        different[1000] ^= 1;
        std::fs::write(&other, &different).unwrap();

        learn(original.to_str().unwrap(), "app-vpn");
        let matchers = vec![matcher("app-vpn", &["vpnclient"])];
        assert_eq!(identify(&matchers, renamed.to_str().unwrap()).map(|m| m.app_id), Some("app-vpn".into()));
        assert!(identify(&matchers, other.to_str().unwrap()).is_none(), "same size, different contents");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_electron_shells_are_never_fingerprinted() {
        let dir = std::env::temp_dir().join(format!("aavi-electron-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("someapp");
        std::fs::write(&exe, vec![7u8; 100_000]).unwrap();
        std::fs::write(dir.join("resources.pak"), b"x").unwrap();
        assert!(is_shell_runtime(&exe));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
