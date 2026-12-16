//! System tray icon — a port of Python's `TrayUI`. Optional in the same
//! sense: on a headless box or a Linux desktop with no notification-area
//! host running, `TrayIcon::new` fails and the agent runs exactly as it
//! would otherwise, just without a way back once the window is hidden
//! (see gui.rs's "Run in background" handling — the window can still be
//! reached by re-launching the binary).

use crate::ui_state::UiState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder};

/// "Someone wants the window shown" — raised from outside the GUI (the tray
/// menu, a second launch of the app) and honoured by whatever can actually
/// put the window back on screen.
///
/// Who that is differs by platform, which is the whole reason this is a
/// type and not a bare `AtomicBool`:
///
/// - **macOS** cannot use the frame loop at all. A window that has been
///   ordered out is never drawn, so the loop that would read a flag and
///   answer it with `ViewportCommand::Visible(true)` is precisely the loop
///   that is not running — see mac_window.rs, which orders the window in
///   through AppKit instead and lets the resulting `drawRect:` restart
///   painting on its own.
/// - **Windows and Linux** do keep servicing the 500ms repaint timer while
///   the window is hidden, so there the flag below is read once per frame
///   by `ConnectorApp::update` and answered there.
///
/// `pending` is set on every platform regardless: on macOS it costs one
/// store and keeps the GUI's own bookkeeping (which flips the window back
/// out of its background state) on the same path everywhere.
///
/// A plain bool rather than a channel, because the tenth request while the
/// window is already visible means exactly the same thing as the first.
#[derive(Clone, Default)]
pub struct ShowSignal {
    inner: Arc<ShowSignalInner>,
}

#[derive(Default)]
struct ShowSignalInner {
    pending: AtomicBool,
    /// The window's context, once it exists: a request wakes the frame loop
    /// straight away, so a hidden window can repaint rarely (see gui.rs)
    /// and still come back the moment it is asked for.
    ctx: std::sync::OnceLock<eframe::egui::Context>,
}

impl ShowSignal {
    pub fn request(&self) {
        self.inner.pending.store(true, Ordering::SeqCst);
        #[cfg(target_os = "macos")]
        crate::mac_window::show();
        if let Some(ctx) = self.inner.ctx.get() {
            ctx.request_repaint();
        }
    }

    /// Gives the signal the window's context to wake. Called once, when the
    /// window is created.
    pub fn attach(&self, ctx: eframe::egui::Context) {
        let _ = self.inner.ctx.set(ctx);
    }

    /// True (once) if a show was requested since the last call.
    pub fn take(&self) -> bool {
        self.inner.pending.swap(false, Ordering::SeqCst)
    }
}

/// Owns the tray icon and the signal the GUI checks to un-hide the window.
pub struct Tray {
    _icon: TrayIcon,
    pub show: ShowSignal,
    status_item: MenuItem,
    status_text: std::cell::Cell<&'static str>,
}

impl Tray {
    /// Keeps the menu's status line in step with the connection. It was
    /// written once, when the icon was built — usually before the agent had
    /// connected — so a protected PC's tray said "Not connected".
    pub fn show_status(&self, text: &'static str) {
        if self.status_text.get() != text {
            self.status_item.set_text(text);
            self.status_text.set(text);
        }
    }
}

/// Builds and shows the tray icon. Returns None on any failure — a missing
/// notification-area host (some minimal Linux desktops, some CI/test
/// environments) must degrade to "no tray", never to a crash.
pub fn build(ui_state: UiState) -> Option<Tray> {
    // Linux only: tray-icon's Linux backend goes through GTK, which —
    // unlike winit — does not initialize itself. Skipping this is what
    // "GTK has not been initialized" (a hard panic, not a graceful
    // failure) looks like, caught by actually running the binary under
    // Xvfb rather than by it merely compiling. See gui.rs's per-frame
    // `pump_platform_events` for the other half: GTK's main loop still
    // needs pumping alongside winit's, or the tray icon never repaints.
    #[cfg(target_os = "linux")]
    if gtk::init().is_err() {
        tracing::info!("GTK could not initialize — running without a tray icon");
        return None;
    }

    let menu = Menu::new();
    let open_item = MenuItem::new("Open Aavishield", true, None);
    // Disabled, text-only — the same "read the status, don't act on it"
    // item Python's tray shows via `enabled=False`.
    let status_text = crate::gui::tray_status_text(ui_state.snapshot().state);
    let status_item = MenuItem::new(status_text, false, None);
    menu.append(&open_item).ok()?;
    menu.append(&status_item).ok()?;

    // The Aavishield mark — the same artwork as the app and installer icons.
    let (rgba, w, h) = crate::brand::rgba(crate::brand::MARK_PNG, Some(64))?;
    let icon = tray_icon::Icon::from_rgba(rgba, w, h).ok()?;

    let show = ShowSignal::default();
    let tray = TrayIconBuilder::new()
        .with_tooltip("Aavishield")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .build()
        .ok()?;

    let open_id = open_item.id().clone();
    let on_open = show.clone();
    // tray-icon delivers clicks on a global channel rather than a per-item
    // callback; matching on the id we stashed above is how this tells "Open"
    // apart from any other item added later.
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == open_id {
            on_open.request();
        }
    }));

    Some(Tray { _icon: tray, show, status_item, status_text: std::cell::Cell::new(status_text) })
}
