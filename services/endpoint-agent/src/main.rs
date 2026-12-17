//! Entry point.
//!
//! Two threads, split by what each one may never do to the other:
//!
//! - The **background thread** (`background::spawn`) owns a `tokio::
//!   Runtime` and runs the entire data plane — proxy, MITM, malware
//!   scan orchestration, policy/threat caching, activity reporting,
//!   heartbeat, app control, inventory. Nothing here may ever block
//!   waiting on the GUI.
//! - The **real OS main thread**, below, runs the desktop window
//!   (`eframe::run_native`, which blocks it) and the tray icon. This is
//!   not a style choice: `eframe`'s winit backend requires the platform
//!   event loop run on the actual main thread, and on macOS AppKit aborts
//!   the process outright if touched from anywhere else — the same
//!   constraint the Python original's tray/window code carries, for the
//!   same reason.
//!
//! They talk in one direction each way: the GUI sends `Command`s
//! (Connect/CancelConnect/Disconnect) down a channel, and reads `UiState`
//! (written by the background thread) once per frame. Neither ever calls
//! into the other directly.

// A windowed app on Windows, not a console one: started as a console app it
// opened a black terminal beside the agent, and closing that terminal
// killed protection. Logs go to a file there instead (see `init_logging`).
#![cfg_attr(windows, windows_subsystem = "windows")]

// SIGUSR1 (a second launch asking this instance to show itself) reaches
// the tray's ShowSignal through a self-pipe: the handler writes one byte,
// and a plain thread blocked on the read end turns that into
// `ShowSignal::request`. The handler can't call `request` itself —
// `request_repaint` takes locks, and `write(2)` is one of the few calls
// that is async-signal-safe — the same constraint Python's own SIGUSR1
// handler documents ("showing a window from inside a signal handler runs
// on whatever the interpreter was doing, which is not somewhere to be
// touching the GUI toolkit").
#[cfg(unix)]
static SIGUSR1_PIPE_WRITE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

#[cfg(unix)]
extern "C" fn handle_sigusr1(_signum: libc::c_int) {
    let fd = SIGUSR1_PIPE_WRITE.load(std::sync::atomic::Ordering::Relaxed);
    if fd >= 0 {
        let byte = 1u8;
        // Non-blocking write end: if the pipe is somehow full, a wake-up
        // is already pending and dropping this one loses nothing.
        // SAFETY: a valid one-byte buffer; write(2) is async-signal-safe.
        unsafe {
            libc::write(fd, &byte as *const u8 as *const libc::c_void, 1);
        }
    }
}

/// Creates the self-pipe, starts the thread that drains it into `show`,
/// then installs the SIGUSR1 handler — in that order, so a signal can never
/// arrive before there is somewhere for it to go.
#[cfg(unix)]
fn forward_sigusr1_to(show: aavishield_agent::tray::ShowSignal) {
    let mut fds = [0 as libc::c_int; 2];
    // SAFETY: `fds` is a two-element array, exactly what pipe(2) writes to.
    if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
        tracing::warn!(error = %std::io::Error::last_os_error(), "could not create SIGUSR1 pipe — re-launching won't reopen the window");
        return;
    }
    let (read_fd, write_fd) = (fds[0], fds[1]);
    // SAFETY: both fds were just returned by pipe(2) and are owned here.
    unsafe {
        // Close-on-exec so the pipe never leaks into child processes the
        // agent spawns; non-blocking on the write end for the handler.
        libc::fcntl(read_fd, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(write_fd, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(write_fd, libc::F_SETFL, libc::fcntl(write_fd, libc::F_GETFL) | libc::O_NONBLOCK);
    }

    std::thread::Builder::new()
        .name("sigusr1-show".into())
        .spawn(move || {
            let mut buf = [0u8; 16];
            loop {
                // SAFETY: `buf` is valid for `buf.len()` bytes.
                let n = unsafe { libc::read(read_fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len()) };
                if n > 0 {
                    show.request();
                } else if n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                } else {
                    break;
                }
            }
        })
        .expect("spawning the SIGUSR1 forwarding thread");

    SIGUSR1_PIPE_WRITE.store(write_fd, std::sync::atomic::Ordering::Relaxed);
    // SAFETY: installing a handler for a real signal number with an
    // `extern "C" fn(c_int)` of the exact signature `signal(2)` expects.
    // The handler itself only does a write(2) — see its own comment.
    unsafe {
        libc::signal(libc::SIGUSR1, handle_sigusr1 as *const () as libc::sighandler_t);
    }
}

/// Logs to stdout, which launchd and systemd capture. A Windows GUI app
/// has no stdout, so there it is %USERPROFILE%\.aavishield\agent.log,
/// restarted once it passes 5 MB.
fn init_logging() {
    let filter = || tracing_subscriber::EnvFilter::from_default_env().add_directive("aavishield_agent=info".parse().unwrap());
    #[cfg(windows)]
    {
        let dir = aavishield_agent::config::state_dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("agent.log");
        if std::fs::metadata(&path).map(|m| m.len() > 5 * 1024 * 1024).unwrap_or(false) {
            let _ = std::fs::rename(&path, dir.join("agent.old.log"));
        }
        if let Ok(file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            tracing_subscriber::fmt().with_ansi(false).with_writer(std::sync::Mutex::new(file)).with_env_filter(filter()).init();
            return;
        }
    }
    tracing_subscriber::fmt().with_env_filter(filter()).init();
}

/// Raises the open-file-descriptor limit to what a forward proxy actually
/// needs.
///
/// launchd hands a LaunchAgent a soft `RLIMIT_NOFILE` of 256 while the
/// hard limit is effectively unbounded, and 256 is not a proxy's budget:
/// every tunnelled connection holds two descriptors (browser side and
/// upstream side), and one ordinary page load opens dozens at once. A
/// real Mac hit the ceiling during normal browsing, `accept` started
/// returning EMFILE, and the device lost the internet — the failure this
/// exists to stop happening in the first place, with proxy.rs's retry and
/// background.rs's fail-open as the layers behind it.
///
/// Best-effort: a device where this fails is no worse off than before.
#[cfg(unix)]
fn raise_file_descriptor_limit() {
    const WANTED: libc::rlim_t = 16_384;

    let mut lim = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: `getrlimit`/`setrlimit` with a real resource constant and a
    // correctly-sized, owned `rlimit` for them to read and write.
    unsafe {
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut lim) != 0 {
            tracing::warn!(error = %std::io::Error::last_os_error(), "could not read the file-descriptor limit");
            return;
        }
        if lim.rlim_cur >= WANTED {
            return;
        }
        // Never above the hard limit — asking for more is an EINVAL that
        // would leave the soft limit at 256 rather than raising it as far
        // as this process is actually allowed to.
        let target = if lim.rlim_max == libc::RLIM_INFINITY { WANTED } else { WANTED.min(lim.rlim_max) };
        let previous = lim.rlim_cur;
        lim.rlim_cur = target;
        if libc::setrlimit(libc::RLIMIT_NOFILE, &lim) != 0 {
            tracing::warn!(error = %std::io::Error::last_os_error(), previous, target, "could not raise the file-descriptor limit");
        } else {
            tracing::info!(previous, target, "raised the file-descriptor limit");
        }
    }
}

fn main() {
    // The Windows service and the uninstaller's cleanup step are the same
    // binary, started by the Service Control Manager and by msiexec.
    #[cfg(windows)]
    match std::env::args().nth(1).as_deref() {
        Some("--service") => return aavishield_agent::service::run(),
        Some("--uninstall-cleanup") => return aavishield_agent::service::uninstall_cleanup(),
        _ => {}
    }

    // Linux: the hourly root updater (aavishield-updater.timer).
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("--system-update") {
        return aavishield_agent::linux_update::run();
    }

    init_logging();

    // Opening the app from Spotlight/Launchpad/the Dock while a
    // LaunchAgent-started instance is already running would otherwise
    // start a second copy — see single_instance.rs for the exact launchd
    // race this guards against. Checked before anything else touches the
    // network or the proxy port, so a losing instance never contends for
    // either. The sleep keeps KeepAlive from respawning a pointless loser
    // in a tight loop; it will keep losing the lock to the same winner
    // every time regardless, so there is nothing to retry for.
    // Before the proxy, the enrollment client, or anything else opens its
    // first descriptor, so nothing is holding one against the old ceiling
    // when it moves.
    #[cfg(unix)]
    raise_file_descriptor_limit();

    if !aavishield_agent::single_instance::acquire() {
        aavishield_agent::single_instance::signal_running_instance_to_show();
        tracing::debug!("another agent instance already holds the lock — exiting quietly");
        std::thread::sleep(std::time::Duration::from_secs(5));
        return;
    }

    let handles = aavishield_agent::background::spawn();
    let tray = aavishield_agent::tray::build(handles.ui.clone());

    // Unix only, matching Python's own `platform.system() != "Windows"`
    // guard — Windows has no SIGUSR1, and `single_instance::
    // signal_running_instance_to_show` is already a no-op there. Tied to
    // the tray specifically, not the window in general: a tray build
    // failure (no D-Bus session, no GTK) means there is nowhere for
    // "someone clicked the icon again" to be shown either way.
    #[cfg(unix)]
    if let Some(t) = &tray {
        forward_sigusr1_to(t.show.clone());
    }
    // Windows' equivalent: a named event the second launch sets.
    #[cfg(windows)]
    if let Some(t) = &tray {
        aavishield_agent::single_instance::listen_for_show(t.show.clone());
    }

    // Resizable, with the old fixed size kept as the size it opens at. The
    // minimum is what the layout can shrink to before it starts clipping
    // rather than merely being tight (see gui.rs's `layout_scale`); below
    // that a window is not small, it is broken, and letting someone drag
    // to it would be offering a state with nothing to recommend it. There
    // is deliberately no maximum: growing only adds margin around a
    // centred column, which costs nothing to allow.
    // 530 tall (was 460) to make room for the logo header above the status.
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Aavishield")
        // Matches the .desktop file's StartupWMClass on Linux, so the
        // window groups under the Aavishield launcher icon in the dock.
        .with_app_id("aavishield-agent")
        .with_inner_size([340.0, 530.0])
        .with_min_inner_size([300.0, 320.0])
        .with_resizable(true);
    // Title-bar and taskbar icon: the Aavishield mark. On macOS the Dock
    // icon comes from the bundle's .icns instead; this is harmless there.
    if let Some((rgba, width, height)) = aavishield_agent::brand::rgba(aavishield_agent::brand::MARK_PNG, Some(256)) {
        viewport = viewport.with_icon(eframe::egui::IconData { rgba, width, height });
    }

    // Handed to whichever attempt below actually opens the window.
    let parts = std::rc::Rc::new(std::cell::RefCell::new(Some((handles, tray))));
    let result = open_window(viewport.clone(), eframe::Renderer::Glow, parts.clone());

    // Windows without OpenGL 2.0 — Windows Server, most VMs and Remote
    // Desktop sessions, which only have Microsoft's basic display driver —
    // could not open the window at all, and the error ended the process:
    // no proxy, no protection, and on an enrolled PC a system proxy
    // pointing at nothing, so no internet either. Direct3D through wgpu
    // runs there on WARP, Windows' built-in software renderer.
    #[cfg(windows)]
    let result = match result {
        Err(e) if parts.borrow().is_some() => {
            tracing::warn!(error = %e, "the window could not use OpenGL — opening it with Direct3D instead");
            open_window(viewport, eframe::Renderer::Wgpu, parts.clone())
        }
        other => other,
    };
    #[cfg(not(windows))]
    drop(viewport);

    match result {
        // Quit from the app menu (Cmd+Q) ends the window loop and with it the
        // process; the LaunchAgent / systemd unit starts it again. Said out
        // loud so a restart in the log has a visible cause.
        Ok(()) => tracing::info!("window quit — exiting; the service manager restarts the agent"),
        Err(e) => {
            tracing::error!(error = %e, "desktop window exited with an error");
            // Windows: the window is the only thing that failed, so keep
            // protecting this PC without one rather than exiting. The
            // service would only start another copy that fails the same
            // way, and back off to once every five minutes in between.
            #[cfg(windows)]
            {
                tracing::warn!("no window could be opened — protection keeps running without one");
                loop {
                    std::thread::park();
                }
            }
        }
    }
}

type WindowParts = (aavishield_agent::background::Handles, Option<aavishield_agent::tray::Tray>);

/// Runs the agent's window with `renderer` until it is closed for good.
/// `parts` is taken only once the window exists, so an attempt that fails
/// before that leaves them for the next one.
fn open_window(
    viewport: eframe::egui::ViewportBuilder,
    renderer: eframe::Renderer,
    parts: std::rc::Rc<std::cell::RefCell<Option<WindowParts>>>,
) -> eframe::Result {
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut native_options = eframe::NativeOptions {
        viewport,
        renderer,
        // The window closing must not end the process — the background
        // thread (proxy, heartbeat, everything that matters) keeps running
        // regardless of whether anyone is looking at it. gui.rs turns an
        // OS close request into "hide" rather than "exit" for exactly this
        // reason.
        run_and_return: true,
        ..Default::default()
    };
    // On Wayland (Ubuntu's default session) the window goes through
    // XWayland instead. Wayland lets no app hide, un-minimize or raise its
    // own window, so "Run in background" and the close button did nothing,
    // and the tray's "Open" could never bring the window back. Under
    // XWayland all three behave as on X11. Only the window: screenshots,
    // activity and open apps still see the Wayland session.
    #[cfg(target_os = "linux")]
    if std::env::var_os("DISPLAY").is_some() {
        native_options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            builder.with_x11();
        }));
    }

    eframe::run_native(
        "Aavishield",
        native_options,
        // `_cc`, not `cc`: the only use of it is inside the macOS/Linux
        // blocks below, so on Windows the parameter is genuinely unused.
        Box::new(move |_cc| {
            // Only now does the window exist to be remembered. Anything
            // that asked for it before this point left `ShowSignal`'s flag
            // set, and the first frame picks that up. See mac_window.rs for
            // why macOS needs the window itself rather than the egui
            // context: the frame loop is not able to un-hide its own
            // window, so AppKit is asked to do it directly.
            #[cfg(target_os = "macos")]
            {
                use raw_window_handle::HasWindowHandle as _;
                match _cc.window_handle() {
                    Ok(h) => aavishield_agent::mac_window::remember(&h.as_raw()),
                    Err(e) => tracing::warn!(error = %e, "no window handle — the tray's Open will not reopen the window"),
                }
            }
            // Linux: a hidden window gets no frames, so the loop that pumps
            // GTK — and with it the tray — went to sleep, and the tray's
            // "Open" click was never delivered: once hidden, the window
            // could only come back by launching the app again. Waking the
            // loop from outside keeps the tray answering. A frame while
            // hidden draws nothing and costs next to nothing.
            #[cfg(target_os = "linux")]
            {
                let ctx = _cc.egui_ctx.clone();
                let _ = std::thread::Builder::new().name("gui-wake".into()).spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    ctx.request_repaint();
                });
            }
            let Some((handles, tray)) = parts.borrow_mut().take() else {
                return Err("the window was already started".into());
            };
            if let Some(t) = &tray {
                t.show.attach(_cc.egui_ctx.clone());
            }
            Ok(Box::new(aavishield_agent::gui::ConnectorApp::new(
                handles.ui,
                handles.client_slot,
                handles.commands,
                tray,
            )))
        }),
    )
}
