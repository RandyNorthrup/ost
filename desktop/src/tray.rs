// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST's tray icon and menu, as Teams' notification-area icon offers them:
//! the logo with your presence badge, and a menu with your name and
//! organisation, your status (and the statuses to set), Help › Collect
//! Support Files, and Quit OST — the only real quit. It is a freedesktop
//! StatusNotifierItem with a DBus menu (ksni), which Plasma, waybar and
//! GNOME's AppIndicator host all show.

use std::sync::Arc;
use std::time::Duration;

use ksni::menu::{StandardItem, SubMenu};
use ksni::{Icon, MenuItem, OfflineReason, ToolTip, Tray, TrayMethods};
use teams_cli::api::presence;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::{Notify, watch};
use tokio::time::Instant;

use crate::backend::tr;

/// What the tray asks the app to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Bring the window back (the icon's click, or the name row).
    Show,
    /// Set your status (Teams' availability key, or "Reset").
    Status(&'static str),
    CollectSupportFiles,
    Quit,
}

/// The tray icon per presence: the logo with Teams' badge (make.py).
fn tray_png(kind: &str) -> &'static [u8] {
    match kind {
        "available" => include_bytes!("../assets/tray/ost-available.png"),
        "away" => include_bytes!("../assets/tray/ost-away.png"),
        "busy" => include_bytes!("../assets/tray/ost-busy.png"),
        "dnd" => include_bytes!("../assets/tray/ost-dnd.png"),
        "oof" => include_bytes!("../assets/tray/ost-oof.png"),
        "offline" => include_bytes!("../assets/tray/ost-offline.png"),
        // Signed out: the logo alone, as Teams' icon has no badge then.
        SIGNED_OUT => include_bytes!("../assets/tray/ost-signedout.png"),
        _ => include_bytes!("../assets/tray/ost-unknown.png"),
    }
}

/// The tray's kind while no account is signed in (TASK-0839): Teams 26334
/// keeps its notification-area icon signed out (its logo, no badge), with
/// Open Teams, Help › and Quit Teams, and closing its window leaves it
/// running there, so Quit is always within reach.
pub const SIGNED_OUT: &str = "signedout";

/// The menu's presence icons (coloured; a DBus menu can't tint).
fn presence_png(kind: &str) -> &'static [u8] {
    match kind {
        "available" => include_bytes!("../assets/tray/presence-available-16.png"),
        "away" => include_bytes!("../assets/tray/presence-away-16.png"),
        "busy" => include_bytes!("../assets/tray/presence-busy-16.png"),
        "dnd" => include_bytes!("../assets/tray/presence-dnd-16.png"),
        "oof" => include_bytes!("../assets/tray/presence-oof-16.png"),
        "offline" => include_bytes!("../assets/tray/presence-offline-16.png"),
        _ => include_bytes!("../assets/tray/presence-unknown-16.png"),
    }
}

const RESET_PNG: &[u8] = include_bytes!("../assets/tray/reset-16.png");

/// A PNG as the StatusNotifierItem pixmap: ARGB32, big-endian.
fn pixmap(png_bytes: &[u8]) -> Option<Icon> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::Rgb => buf[..info.buffer_size()]
            .chunks(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        _ => return None,
    };
    let data = rgba
        .chunks(4)
        .flat_map(|p| [p[3], p[0], p[1], p[2]])
        .collect();
    Some(Icon {
        width: info.width as i32,
        height: info.height as i32,
        data,
    })
}

/// The tray's state.
pub struct OstTray {
    /// "Name | Organisation".
    pub name_line: String,
    /// Presence kind: available, away, busy, dnd, oof, offline, unknown.
    pub kind: String,
    /// Your status as the menu names it ("Available", "In a meeting"…).
    pub status_label: String,
    actions: UnboundedSender<Action>,
    /// This tray item is over ([`Tray::watcher_offline`]).
    over: Arc<Notify>,
}

/// What the tray shows ([`OstTray`]'s fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    pub name_line: String,
    pub kind: String,
    pub status_label: String,
}

impl OstTray {
    pub fn new(actions: UnboundedSender<Action>) -> Self {
        Self {
            name_line: String::new(),
            kind: "unknown".into(),
            status_label: String::new(),
            actions,
            over: Arc::default(),
        }
    }

    fn show(&mut self, shown: Shown) {
        self.name_line = shown.name_line;
        self.kind = shown.kind;
        self.status_label = shown.status_label;
    }

    fn send(&self, a: Action) {
        let _ = self.actions.send(a);
    }
}

/// A menu row that sends `action`.
fn item(label: &str, icon: &[u8], action: Action) -> MenuItem<OstTray> {
    StandardItem {
        label: label.replace('_', "__"),
        icon_data: icon.to_vec(),
        activate: Box::new(move |t: &mut OstTray| t.send(action.clone())),
        ..Default::default()
    }
    .into()
}

impl Tray for OstTray {
    fn id(&self) -> String {
        "ost-desktop".into()
    }

    fn title(&self) -> String {
        "OST".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        pixmap(tray_png(&self.kind)).into_iter().collect()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "OST".into(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(Action::Show);
    }

    /// The bar that shows the tray went away: this item waits for the next
    /// one. With an error (the connection to the message bus was lost, or a
    /// new bar refused the item) it's over, and [`keep`] starts another.
    fn watcher_offline(&self, reason: OfflineReason) -> bool {
        match reason {
            OfflineReason::Error(e) => {
                tracing::info!("The tray icon is gone ({e}), starting it again");
                self.over.notify_one();
                false
            }
            _ => true,
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let help = || -> MenuItem<Self> {
            SubMenu {
                label: tr("Help"),
                submenu: vec![item(
                    &tr("Collect Support Files"),
                    &[],
                    Action::CollectSupportFiles,
                )],
                ..Default::default()
            }
            .into()
        };
        // Signed out: Open, Help › and Quit (Teams 26334 on testpc1,
        // 2026-12-19: Open Teams | Help › | Quit Teams).
        if self.kind == SIGNED_OUT {
            return vec![
                item(&tr("Open OST"), &[], Action::Show),
                MenuItem::Separator,
                help(),
                item(&tr("Quit OST"), &[], Action::Quit),
            ];
        }
        let mut status_rows: Vec<MenuItem<Self>> = presence::statuses()
            .into_iter()
            .map(|(key, label)| {
                item(
                    &label,
                    presence_png(presence::Kind::of(key).as_str()),
                    Action::Status(key),
                )
            })
            .collect();
        status_rows.push(MenuItem::Separator);
        status_rows.push(item(
            &tr("Reset Status"),
            RESET_PNG,
            Action::Status("Reset"),
        ));
        vec![
            item(&self.name_line, tray_png(&self.kind), Action::Show),
            SubMenu {
                label: self.status_label.replace('_', "__"),
                icon_data: presence_png(&self.kind).to_vec(),
                submenu: status_rows,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            help(),
            item(&tr("Quit OST"), &[], Action::Quit),
        ]
    }
}

/// The pause before a lost tray is started again. It doubles up to the
/// longest one, while none comes up or each is soon lost again.
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);

/// Keeps the tray, showing what `shown` says, for as long as OST runs, also
/// over a restart of the message bus (TASK-1307). `missing` hears whether
/// there is one: without it, closing the window quits instead. With no tray
/// at the start (no bar that shows one) none is looked for later either.
pub async fn keep(
    mut shown: watch::Receiver<Shown>,
    actions: UnboundedSender<Action>,
    missing: impl Fn(bool),
) {
    let mut had_one = false;
    let mut pause = FIRST_PAUSE;
    loop {
        let mut tray = OstTray::new(actions.clone());
        tray.show(shown.borrow_and_update().clone());
        let over = tray.over.clone();
        let since = Instant::now();
        match spawn(tray).await {
            Ok(handle) => {
                if had_one {
                    tracing::info!("The tray icon is back");
                }
                had_one = true;
                missing(false);
                loop {
                    tokio::select! {
                        () = over.notified() => break,
                        changed = shown.changed() => {
                            if changed.is_err() {
                                return;
                            }
                            let now = shown.borrow_and_update().clone();
                            handle.update(|t| t.show(now)).await;
                        }
                    }
                }
                if since.elapsed() > LONGEST_PAUSE {
                    pause = FIRST_PAUSE;
                }
            }
            Err(e) if had_one => {
                tracing::debug!("No system tray: {e}");
                missing(true);
            }
            Err(e) => {
                tracing::warn!("No system tray: {e}");
                missing(true);
                return;
            }
        }
        tokio::time::sleep(pause).await;
        pause = (pause * 2).min(LONGEST_PAUSE);
    }
}

/// Start the tray item. Inside the Flatpak it
/// registers under its connection's unique name: the sandbox may not own
/// an `org.kde.StatusNotifierItem-<pid>-<n>` name (the request failed with
/// ServiceUnknown and OST had no tray there; TASK-0516).
async fn spawn(tray: OstTray) -> Result<ksni::Handle<OstTray>, ksni::Error> {
    tray.disable_dbus_name(crate::backend::in_flatpak())
        .spawn()
        .await
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn tray_icons_decode_to_argb() {
        let icon = pixmap(tray_png("busy")).expect("decodes");
        assert_eq!((icon.width, icon.height), (64, 64));
        assert_eq!(icon.data.len(), 64 * 64 * 4);
        assert!(pixmap(presence_png("available")).is_some());
    }

    #[test]
    fn the_menu_is_teams_tray_menu() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut t = OstTray::new(tx);
        t.name_line = "OST Test 1 | Secure Coast".into();
        t.kind = "busy".into();
        t.status_label = "In a meeting".into();
        let menu = t.menu();
        let label = |m: &MenuItem<OstTray>| match m {
            MenuItem::Standard(s) => s.label.clone(),
            MenuItem::SubMenu(s) => s.label.clone(),
            MenuItem::Separator => "-".into(),
            _ => "?".into(),
        };
        let labels: Vec<String> = menu.iter().map(label).collect();
        assert_eq!(
            labels,
            [
                "OST Test 1 | Secure Coast",
                "In a meeting",
                "-",
                "Help",
                "Quit OST"
            ]
        );
        if let MenuItem::SubMenu(s) = &menu[1] {
            let names: Vec<String> = s.submenu.iter().map(label).collect();
            assert_eq!(names.len(), 8);
            assert_eq!(names[2], "Do not disturb");
            if let MenuItem::Standard(dnd) = &s.submenu[2] {
                (dnd.activate)(&mut t);
            }
        }
        assert_eq!(rx.try_recv().unwrap(), Action::Status("DoNotDisturb"));
    }

    // Signed out (TASK-0839): the plain logo, and Open, Help › and Quit, as
    // Teams 26334's icon signed out; Open shows the window.
    #[test]
    fn signed_out_the_tray_offers_open_help_and_quit() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut t = OstTray::new(tx);
        t.kind = SIGNED_OUT.into();
        let menu = t.menu();
        let label = |m: &MenuItem<OstTray>| match m {
            MenuItem::Standard(s) => s.label.clone(),
            MenuItem::SubMenu(s) => s.label.clone(),
            MenuItem::Separator => "-".into(),
            _ => "?".into(),
        };
        let labels: Vec<String> = menu.iter().map(label).collect();
        assert_eq!(labels, ["Open OST", "-", "Help", "Quit OST"]);
        if let MenuItem::Standard(open) = &menu[0] {
            (open.activate)(&mut t);
        }
        assert_eq!(rx.try_recv().unwrap(), Action::Show);
        if let MenuItem::Standard(quit) = &menu[3] {
            (quit.activate)(&mut t);
        }
        assert_eq!(rx.try_recv().unwrap(), Action::Quit);
        let icon = pixmap(tray_png(SIGNED_OUT)).expect("decodes");
        assert_eq!((icon.width, icon.height), (64, 64));
        assert_ne!(tray_png(SIGNED_OUT), tray_png("unknown"));
    }
}

#[cfg(test)]
#[path = "tray_more_tests.rs"]
mod more_tests;

#[cfg(test)]
#[path = "tray_bus_tests.rs"]
mod bus_tests;
