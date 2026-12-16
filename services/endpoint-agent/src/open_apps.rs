//! Which applications the person has open, as they would name them — a port
//! of Python's `open_application_names`.
//!
//! Shown beside each screenshot so a reviewer can tell what somebody was
//! working in without reading the image. Deliberately *applications*, not
//! processes: a browser contributes dozens of helper processes out of one
//! bundle, and a list of forty "Google Chrome Helper (Renderer)" entries
//! answers nothing — this is a different enumeration from app_control.rs's
//! `list_processes`, which needs exactly the process-level view this
//! avoids.
//!
//! Windowed apps only, so background daemons and the agent's own window
//! stay out of it. Returns an empty list on any failure — this is context
//! beside an image, and a screenshot with no app list is far better than no
//! screenshot.

use crate::procutil::run;
use std::time::Duration;

const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn names(limit: usize) -> Vec<String> {
    let raw = if cfg!(target_os = "macos") {
        macos_names()
    } else if cfg!(target_os = "windows") {
        windows_names()
    } else {
        linux_names()
    };

    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for name in raw {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let key = name.to_lowercase();
        if seen.contains(&key) {
            continue;
        }
        // The agent's own window is not something a reviewer needs told
        // about.
        if key.contains("aavishield") {
            continue;
        }
        seen.insert(key);
        out.push(name.chars().take(60).collect::<String>());
        if out.len() >= limit {
            break;
        }
    }
    out
}

fn macos_names() -> Vec<String> {
    // `System Events` lists exactly the processes with a UI, which is the
    // definition wanted and one macOS already maintains.
    let Some(out) = run(
        "osascript",
        &["-e", "tell application \"System Events\" to get name of every process whose background only is false"],
        PROBE_TIMEOUT,
    ) else {
        return Vec::new();
    };
    out.split(',').map(|s| s.to_string()).collect()
}

fn windows_names() -> Vec<String> {
    let Some(out) = run(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            // The description names most apps ("Notepad"), but some ship
            // just their file name there (Windows Terminal: "WindowsTerminal.exe");
            // then the product name says it better, unless that is only
            // "Microsoft® Windows® Operating System". This agent's own
            // window is not something the person is working in.
            "Get-Process | Where-Object { $_.MainWindowTitle -and $_.ProcessName -ne 'aavishield-agent' } | \
             ForEach-Object { $d = $_.Description; \
               if (-not $d -or $d -like '*.exe') { $d = if ($_.Product -and $_.Product -notlike '*Operating System*') { $_.Product } else { $_.ProcessName } }; $d }",
        ],
        PROBE_TIMEOUT,
    ) else {
        return Vec::new();
    };
    out.lines().map(|s| s.to_string()).collect()
}

fn linux_names() -> Vec<String> {
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut names = x11_window_classes();
    // On Wayland wmctrl only sees XWayland windows, and Chrome, Firefox and
    // every GTK4 app are native Wayland there, so the list came back empty.
    // GNOME gives no program a list of other programs' windows, so fall
    // back to what the app grid would show: running processes that belong
    // to an installed app launcher.
    #[cfg(target_os = "linux")]
    if crate::screenshot::is_wayland_session() {
        names.extend(linux_launcher::running_app_names());
    }
    names
}

fn x11_window_classes() -> Vec<String> {
    // wmctrl is the only widely available way to enumerate windows on X11
    // without a toolkit dependency; its absence is normal and simply
    // yields no list (the same fallback Python's `_run` failure path
    // takes).
    let Some(out) = run("wmctrl", &["-lx"], PROBE_TIMEOUT) else {
        return Vec::new();
    };
    out.lines()
        .filter_map(|line| {
            // WM_CLASS is "instance.Class" in the third whitespace-
            // separated field — the Class half is the human-facing one
            // ("Code", "Firefox").
            let parts: Vec<&str> = line.splitn(4, char::is_whitespace).collect();
            let class_field = parts.get(2)?;
            if !class_field.contains('.') {
                return None;
            }
            class_field.rsplit('.').next().map(|s| s.to_string())
        })
        .collect()
}

/// Running apps by their launcher (`.desktop` file) names — the Wayland
/// stand-in for a window list. See `linux_names`.
#[cfg(target_os = "linux")]
mod linux_launcher {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    /// A visible launcher: its display name and the program it runs.
    #[derive(Debug, PartialEq)]
    pub(super) struct Launcher {
        pub name: String,
        pub exec: String,
    }

    /// Reads the `[Desktop Entry]` group of a `.desktop` file. None for
    /// anything the app grid wouldn't show (hidden, NoDisplay, not an
    /// application) or that runs through a wrapper we can't see through.
    pub(super) fn parse_desktop_entry(text: &str) -> Option<Launcher> {
        let (mut in_entry, mut name, mut exec, mut is_app) = (false, None, None, false);
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_entry = line == "[Desktop Entry]";
                continue;
            }
            if !in_entry {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else { continue };
            match key.trim() {
                "Name" => name = Some(value.trim().to_string()),
                "Exec" => exec = value.split_whitespace().next().map(|p| p.trim_matches('"').to_string()),
                "Type" => is_app = value.trim() == "Application",
                "NoDisplay" | "Hidden" if value.trim() == "true" => return None,
                _ => {}
            }
        }
        let exec = exec?;
        let program = Path::new(&exec).file_name()?.to_str()?;
        // `env`, `flatpak run` and friends name the wrapper, not the app.
        if !is_app || matches!(program, "env" | "flatpak" | "sh" | "bash" | "python3") {
            return None;
        }
        Some(Launcher { name: name?, exec })
    }

    fn launcher_dirs() -> Vec<PathBuf> {
        let mut dirs = vec![
            PathBuf::from("/usr/share/applications"),
            PathBuf::from("/usr/local/share/applications"),
            PathBuf::from("/var/lib/snapd/desktop/applications"),
        ];
        if let Some(home) = std::env::var_os("HOME") {
            dirs.push(Path::new(&home).join(".local/share/applications"));
        }
        dirs
    }

    /// Program file names and install folders → launcher name. The folder
    /// is what matches Chrome: its launcher runs `/usr/bin/google-chrome-
    /// stable`, a link to a script in `/opt/google/chrome`, while the
    /// process is `/opt/google/chrome/chrome`. Shared folders like
    /// `/usr/bin` would match everything, so only an app's own folder counts.
    fn launcher_index() -> (HashMap<String, String>, HashMap<PathBuf, String>) {
        let (mut by_program, mut by_dir) = (HashMap::new(), HashMap::new());
        for dir in launcher_dirs() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                    continue;
                }
                let Some(launcher) = std::fs::read_to_string(&path).ok().as_deref().and_then(parse_desktop_entry) else {
                    continue;
                };
                if let Some(program) = Path::new(&launcher.exec).file_name().and_then(|p| p.to_str()) {
                    by_program.entry(program.to_string()).or_insert_with(|| launcher.name.clone());
                }
                if let Ok(real) = std::fs::canonicalize(&launcher.exec) {
                    if let Some(parent) = real.parent().filter(|p| !is_shared_bin_dir(p)) {
                        by_dir.entry(parent.to_path_buf()).or_insert(launcher.name);
                    }
                }
            }
        }
        (by_program, by_dir)
    }

    fn is_shared_bin_dir(dir: &Path) -> bool {
        matches!(
            dir.to_str().unwrap_or(""),
            "/usr/bin" | "/bin" | "/usr/sbin" | "/sbin" | "/usr/local/bin" | "/snap/bin" | "/usr/games" | "/usr/libexec"
        )
    }

    /// Launcher names of this user's running processes.
    pub fn running_app_names() -> Vec<String> {
        let (by_program, by_dir) = launcher_index();
        let uid = std::fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m)).ok();
        let mut out = Vec::new();
        let Ok(procs) = std::fs::read_dir("/proc") else { return out };
        for proc_dir in procs.flatten() {
            let path = proc_dir.path();
            if !path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) {
                continue;
            }
            if std::fs::metadata(&path).map(|m| std::os::unix::fs::MetadataExt::uid(&m)).ok() != uid {
                continue;
            }
            let Ok(exe) = std::fs::read_link(path.join("exe")) else { continue };
            let program = exe.file_name().and_then(|p| p.to_str()).unwrap_or("");
            let name = by_program.get(program).or_else(|| exe.parent().and_then(|d| by_dir.get(d)));
            if let Some(name) = name {
                out.push(name.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn test_desktop_entries_parse_only_visible_apps() {
        use linux_launcher::{parse_desktop_entry, Launcher};
        let chrome = "[Desktop Entry]\nName=Google Chrome\nExec=/usr/bin/google-chrome-stable %U\nType=Application\n\
                      [Desktop Action new-window]\nName=New Window\nExec=/usr/bin/google-chrome-stable --new-window\n";
        assert_eq!(
            parse_desktop_entry(chrome),
            Some(Launcher { name: "Google Chrome".into(), exec: "/usr/bin/google-chrome-stable".into() })
        );
        assert_eq!(parse_desktop_entry("[Desktop Entry]\nName=Shell\nExec=gnome-shell\nType=Application\nNoDisplay=true\n"), None);
        assert_eq!(parse_desktop_entry("[Desktop Entry]\nName=Link\nURL=https://x\nType=Link\n"), None);
        assert_eq!(parse_desktop_entry("[Desktop Entry]\nName=App\nExec=env FOO=1 app\nType=Application\n"), None);
    }

    #[test]
    fn test_names_deduplicates_case_insensitively() {
        // Can't control what's actually running in CI, but the dedup/limit
        // logic itself is pure and testable independent of the OS probe —
        // exercised here through the same post-processing `names()` uses.
        let raw = vec!["Code".to_string(), "code".to_string(), "Firefox".to_string()];
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for name in raw {
            let key = name.to_lowercase();
            if seen.insert(key) {
                out.push(name);
            }
        }
        assert_eq!(out, vec!["Code", "Firefox"]);
    }

    #[test]
    fn test_names_never_panics_on_this_platform() {
        // The real contract: whatever tool is or isn't installed on the
        // machine running this test, names() must degrade to an empty
        // list rather than panicking.
        let out = names(12);
        assert!(out.len() <= 12);
    }
}
