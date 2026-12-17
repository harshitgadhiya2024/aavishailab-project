//! Recognising a blocked application that was renamed.
//!
//! Application control matches a process by its executable's name and path.
//! Copying `AnyDesk.exe` to `notes.exe`, or `/usr/bin/openvpn` to
//! `/tmp/x`, got past that. Two things survive a rename:
//!
//! - **Windows:** the name a program gives itself in its version resource
//!   (OriginalFilename / InternalName / ProductName), read from the file
//!   itself. ProductName matters: AnyDesk ships with the other two empty. It
//!   counts only when it is exactly the app's catalog name or one of its
//!   process names, so "Microsoft® Windows® Operating System" and the like
//!   never match anything.
//! - **Every platform:** the file's contents. The SHA-256 of a blocked
//!   application's executable is learned when it is first stopped by name,
//!   and on Linux and macOS also read from where the app is installed. A
//!   process whose executable has the same contents is that application,
//!   whatever it is called. To keep this cheap only a file of a known size
//!   is hashed.
//! - **macOS:** the machine code alone. Renaming a bundle's executable means
//!   editing its Info.plist, and that means signing it again — which rewrites
//!   the code signature inside the file, so the whole-file hash no longer
//!   matches. The `__TEXT,__text` section of every architecture in the file is
//!   untouched by that, so its hash is learned too (for any Mach-O file) and a
//!   re-signed copy is recognised by it. Only a file whose code is the size of
//!   a known one is hashed.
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
/// Less machine code than this is a stub or a shim, not an application.
const MIN_CODE_BYTES: u64 = 16 * 1024;
const FINGERPRINTS_FILE: &str = "app-fingerprints.json";

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq, Debug)]
struct Fingerprint {
    size: u64,
    sha256: String,
    app_id: String,
    /// Mach-O only: how many bytes of machine code the file carries, and
    /// their SHA-256 — see the module doc. Absent in fingerprints saved by
    /// an older agent, and for anything that is not Mach-O.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    code_size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    code_sha256: Option<String>,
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
    matchers.iter().find(|m| names_match(m, &names)).cloned()
}

/// Whether any name a file gives itself is this app's catalog name or one of
/// its process names.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn names_match(m: &Matcher, names: &[String]) -> bool {
    names.iter().any(|n| same_program(n, &m.name) || m.process_names.iter().any(|p| same_program(n, p)))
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
    let path = Path::new(exe_path);
    let size = regular_file_size(path)?;
    let (same_size, any_code): (Vec<Fingerprint>, bool) = {
        let fps = fingerprints().lock().unwrap();
        (fps.iter().filter(|f| f.size == size).cloned().collect(), fps.iter().any(|f| f.code_size.is_some()))
    };
    if !same_size.is_empty() {
        if let Some(sha) = sha256_file(path) {
            if let Some(f) = same_size.into_iter().find(|f| f.sha256 == sha) {
                return Some(f.app_id);
            }
        }
    }
    if !any_code {
        return None;
    }
    let (code_size, ranges) = code_ranges(path)?;
    let candidates: Vec<Fingerprint> =
        fingerprints().lock().unwrap().iter().filter(|f| f.code_size == Some(code_size)).cloned().collect();
    if candidates.is_empty() {
        return None;
    }
    let code_sha = sha256_ranges(path, &ranges)?;
    candidates.into_iter().find(|f| f.code_sha256.as_deref() == Some(code_sha.as_str())).map(|f| f.app_id)
}

/// Remembers the contents of an executable that was just stopped as
/// `app_id`, so a renamed copy of it is stopped too.
pub fn learn(exe_path: &str, app_id: &str) {
    let path = Path::new(exe_path);
    let Some(size) = regular_file_size(path) else { return };
    if is_shell_runtime(path) {
        return;
    }
    let code = code_ranges(path);
    {
        let fps = fingerprints().lock().unwrap();
        // The same app at the same size is almost surely already known;
        // hashing again on every block would be waste. Unless it was learned
        // by an agent that did not record the code hash yet.
        if fps.iter().any(|f| f.size == size && f.app_id == app_id && (code.is_none() || f.code_size.is_some())) {
            return;
        }
    }
    let Some(sha256) = sha256_file(path) else { return };
    let (code_size, code_sha256) = match &code {
        Some((n, ranges)) => match sha256_ranges(path, ranges) {
            Some(h) => (Some(*n), Some(h)),
            None => (None, None),
        },
        None => (None, None),
    };
    let fp = Fingerprint { size, sha256, app_id: app_id.to_string(), code_size, code_sha256 };
    let mut fps = fingerprints().lock().unwrap();
    if fps.contains(&fp) {
        return;
    }
    // An older entry for the same file is replaced, not kept beside it.
    fps.retain(|f| !(f.size == fp.size && f.sha256 == fp.sha256));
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

/// macOS: learns the installed copy of every blocked application whose
/// catalog entry names its bundle (`/AnyDesk.app/`), from /Applications and
/// ~/Applications, so a renamed copy is caught even if the original never ran.
#[cfg(target_os = "macos")]
pub fn learn_installed(matchers: &[Matcher]) {
    let mut roots = vec![std::path::PathBuf::from("/Applications")];
    if let Some(dirs) = directories::BaseDirs::new() {
        roots.push(dirs.home_dir().join("Applications"));
    }
    for m in matchers.iter().filter(|m| m.action != "alert") {
        for pattern in &m.path_patterns {
            let name = pattern.trim_matches('/');
            if !name.ends_with(".app") || name.contains('/') {
                continue;
            }
            for root in &roots {
                let bundle = root.join(name);
                let Some(exe) = bundle_executable(&bundle) else { continue };
                if let Some(s) = bundle.join("Contents/MacOS").join(exe).to_str() {
                    learn(s, &m.app_id);
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn bundle_executable(bundle: &Path) -> Option<String> {
    let info = bundle.join("Contents/Info.plist");
    if !info.is_file() {
        return None;
    }
    let out = std::process::Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", "Print :CFBundleExecutable"])
        .arg(&info)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let exe = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!exe.is_empty() && !exe.contains('/')).then_some(exe)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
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

/// SHA-256 over the given byte ranges of a file, in order.
fn sha256_ranges(path: &Path, ranges: &[(u64, u64)]) -> Option<String> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    for &(start, len) in ranges {
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut left = len;
        while left > 0 {
            let want = left.min(buf.len() as u64) as usize;
            file.read_exact(&mut buf[..want]).ok()?;
            hasher.update(&buf[..want]);
            left -= want as u64;
        }
    }
    Some(hex::encode(hasher.finalize()))
}

/// The machine code of a Mach-O file: total size and where it is. Cached
/// per file (path, size and modification time), since every new process
/// whose name matched nothing comes through here.
fn code_ranges(path: &Path) -> Option<(u64, Vec<(u64, u64)>)> {
    type FileKey = (std::path::PathBuf, u64, Option<std::time::SystemTime>);
    type Code = Option<(u64, Vec<(u64, u64)>)>;
    static CACHE: OnceLock<Mutex<std::collections::HashMap<FileKey, Code>>> = OnceLock::new();
    let meta = std::fs::metadata(path).ok()?;
    let key = (path.to_path_buf(), meta.len(), meta.modified().ok());
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().unwrap().get(&key) {
        return hit.clone();
    }
    let code = macho_text_ranges(path).and_then(|ranges| {
        let total: u64 = ranges.iter().map(|r| r.1).sum();
        (total >= MIN_CODE_BYTES).then_some((total, ranges))
    });
    let mut cache = cache.lock().unwrap();
    if cache.len() > 4096 {
        cache.clear();
    }
    cache.insert(key, code.clone());
    code
}

fn read_at(file: &mut std::fs::File, offset: u64, len: usize) -> Option<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0u8; len];
    file.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
fn u64_le(b: &[u8]) -> u64 {
    u64::from_le_bytes(b[..8].try_into().unwrap())
}
fn u32_be(b: &[u8]) -> u32 {
    u32::from_be_bytes(b[..4].try_into().unwrap())
}

/// File ranges of the `__TEXT,__text` section of every architecture in a
/// Mach-O file (thin or universal), ordered by CPU type so the order does
/// not depend on how a universal file lays its slices out. None for
/// anything that is not Mach-O.
fn macho_text_ranges(path: &Path) -> Option<Vec<(u64, u64)>> {
    let mut file = std::fs::File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    let head = read_at(&mut file, 0, 8)?;
    let mut slices: Vec<(u32, u64)> = Vec::new();
    match u32_be(&head) {
        magic @ (0xcafe_babe | 0xcafe_babf) => {
            // Also the magic of a Java class file, whose next word is a
            // version far above any real architecture count.
            let count = u32_be(&head[4..]) as usize;
            if count == 0 || count > 16 {
                return None;
            }
            let wide = magic == 0xcafe_babf;
            let entry = if wide { 32 } else { 20 };
            let table = read_at(&mut file, 8, count * entry)?;
            for i in 0..count {
                let e = &table[i * entry..];
                let cpu = u32_be(e);
                let offset = if wide { u64::from_be_bytes(e[8..16].try_into().unwrap()) } else { u32_be(&e[8..]) as u64 };
                slices.push((cpu, offset));
            }
        }
        _ => slices.push((0, 0)),
    }
    let mut found: Vec<(u32, (u64, u64))> =
        slices.into_iter().filter_map(|(cpu, base)| slice_text(&mut file, base, file_len).map(|r| (cpu, r))).collect();
    if found.is_empty() {
        return None;
    }
    found.sort_by_key(|(cpu, _)| *cpu);
    Some(found.into_iter().map(|(_, r)| r).collect())
}

/// `__TEXT,__text` of one thin Mach-O image starting at `base`.
fn slice_text(file: &mut std::fs::File, base: u64, file_len: u64) -> Option<(u64, u64)> {
    let header = read_at(file, base, 28)?;
    let (is64, header_len) = match u32_le(&header) {
        0xfeed_facf => (true, 32u64),
        0xfeed_face => (false, 28u64),
        _ => return None,
    };
    let ncmds = u32_le(&header[16..]);
    let sizeofcmds = u32_le(&header[20..]) as usize;
    if sizeofcmds > 8 * 1024 * 1024 {
        return None;
    }
    let cmds = read_at(file, base + header_len, sizeofcmds)?;
    // (LC_SEGMENT(_64), offset of nsects, size of the command header, size of one section)
    let (segment_cmd, nsects_at, sections_at, section_len) = if is64 { (0x19, 64, 72, 80) } else { (0x1, 48, 56, 68) };
    let mut at = 0usize;
    for _ in 0..ncmds {
        if at + 8 > cmds.len() {
            break;
        }
        let cmd = u32_le(&cmds[at..]);
        let len = u32_le(&cmds[at + 4..]) as usize;
        if len < 8 || at + len > cmds.len() {
            break;
        }
        let c = &cmds[at..at + len];
        if cmd == segment_cmd && len >= sections_at && &c[8..14] == b"__TEXT" && c[14] == 0 {
            let nsects = u32_le(&c[nsects_at..]) as usize;
            for i in 0..nsects {
                let s = sections_at + i * section_len;
                if s + section_len > c.len() {
                    break;
                }
                let sect = &c[s..s + section_len];
                if &sect[..6] == b"__text" && sect[6] == 0 {
                    let (size, offset) =
                        if is64 { (u64_le(&sect[40..]), u32_le(&sect[48..]) as u64) } else { (u32_le(&sect[36..]) as u64, u32_le(&sect[40..]) as u64) };
                    let start = base + offset;
                    if offset == 0 || size == 0 || start.checked_add(size)? > file_len {
                        return None;
                    }
                    return Some((start, size));
                }
            }
        }
        at += len;
    }
    None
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
    fn test_product_name_identifies_an_app_without_an_original_filename() {
        // AnyDesk.exe: OriginalFilename and InternalName empty, ProductName "AnyDesk".
        let anydesk = matcher("app-anydesk", &["anydesk.exe", "AnyDesk"]);
        assert!(names_match(&anydesk, &["anydesk".to_string()]));
        let mut by_display_name = matcher("app-x", &["x.exe"]);
        by_display_name.name = "Hola VPN".into();
        assert!(names_match(&by_display_name, &["hola vpn".to_string()]));
        assert!(!names_match(&anydesk, &["microsoft® windows® operating system".to_string()]));
        assert!(!names_match(&anydesk, &["anydesk helper".to_string()]), "only an exact name counts");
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

    /// A minimal 64-bit Mach-O: header, one __TEXT segment with a __text
    /// section of `code` at offset 4096, then `tail` (where a code signature
    /// would be).
    fn macho(code: &[u8], tail: &[u8]) -> Vec<u8> {
        let mut f = vec![0u8; 4096];
        f[0..4].copy_from_slice(&0xfeed_facfu32.to_le_bytes());
        f[16..20].copy_from_slice(&1u32.to_le_bytes()); // ncmds
        f[20..24].copy_from_slice(&152u32.to_le_bytes()); // sizeofcmds
        let c = 32;
        f[c..c + 4].copy_from_slice(&0x19u32.to_le_bytes());
        f[c + 4..c + 8].copy_from_slice(&152u32.to_le_bytes());
        f[c + 8..c + 14].copy_from_slice(b"__TEXT");
        f[c + 64..c + 68].copy_from_slice(&1u32.to_le_bytes()); // nsects
        let s = c + 72;
        f[s..s + 6].copy_from_slice(b"__text");
        f[s + 16..s + 22].copy_from_slice(b"__TEXT");
        f[s + 40..s + 48].copy_from_slice(&(code.len() as u64).to_le_bytes());
        f[s + 48..s + 52].copy_from_slice(&4096u32.to_le_bytes());
        f.extend_from_slice(code);
        f.extend_from_slice(tail);
        f
    }

    #[test]
    fn test_a_resigned_macos_copy_is_recognised_by_its_code() {
        let dir = std::env::temp_dir().join(format!("aavi-macho-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let code: Vec<u8> = (0..70_000u32).map(|i| (i % 241) as u8).collect();
        let original = dir.join("RemoteDesk");
        let resigned = dir.join("Notes");
        let unrelated = dir.join("Other");
        std::fs::write(&original, macho(&code, &[1u8; 9000])).unwrap();
        // Signed again: a different signature, of a different length.
        std::fs::write(&resigned, macho(&code, &[2u8; 7321])).unwrap();
        let mut other_code = code.clone();
        other_code[500] ^= 1;
        std::fs::write(&unrelated, macho(&other_code, &[2u8; 7321])).unwrap();

        assert_eq!(macho_text_ranges(&original), Some(vec![(4096, 70_000)]));
        learn(original.to_str().unwrap(), "app-remote");
        let matchers = vec![matcher("app-remote", &["RemoteDesk"])];
        assert_eq!(identify(&matchers, resigned.to_str().unwrap()).map(|m| m.app_id), Some("app-remote".into()));
        assert!(identify(&matchers, unrelated.to_str().unwrap()).is_none(), "same code size, different code");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_non_macho_files_have_no_code_ranges() {
        let dir = std::env::temp_dir().join(format!("aavi-notmacho-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let elf = dir.join("elf");
        let mut body = b"\x7fELF".to_vec();
        body.resize(100_000, 3);
        std::fs::write(&elf, &body).unwrap();
        // A Java class file shares the universal-binary magic.
        let class = dir.join("A.class");
        let mut body = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52];
        body.resize(100_000, 0);
        std::fs::write(&class, &body).unwrap();
        assert!(macho_text_ranges(&elf).is_none());
        assert!(macho_text_ranges(&class).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The real thing: this test binary, its signature replaced the way
    /// `codesign --force` does when a renamed bundle is signed again.
    #[cfg(target_os = "macos")]
    #[test]
    fn test_real_binary_resigned_is_recognised() {
        let exe = std::env::current_exe().unwrap();
        let dir = std::env::temp_dir().join(format!("aavi-resign-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("orig");
        let copy = dir.join("renamed");
        std::fs::copy(&exe, &original).unwrap();
        std::fs::copy(&exe, &copy).unwrap();
        assert!(macho_text_ranges(&original).is_some(), "a macOS test binary is Mach-O");
        let st = std::process::Command::new("codesign").args(["--force", "-s", "-", "-i", "com.example.renamed"]).arg(&copy).status().unwrap();
        assert!(st.success());
        assert_ne!(sha256_file(&original), sha256_file(&copy), "re-signing changes the file");
        learn(original.to_str().unwrap(), "app-real");
        let matchers = vec![matcher("app-real", &["orig"])];
        assert_eq!(identify(&matchers, copy.to_str().unwrap()).map(|m| m.app_id), Some("app-real".into()));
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
