// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The tray item's own properties, as a StatusNotifierItem host reads them.

use super::*;

#[test]
fn the_item_names_itself_and_shows_the_presence_icon() {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let mut t = OstTray::new(tx);
    assert_eq!(t.id(), "ost-desktop");
    assert_eq!(t.title(), "OST");
    assert_eq!(t.tool_tip().title, "OST");
    assert_eq!(t.kind, "unknown");
    for kind in [
        "available",
        "away",
        "busy",
        "dnd",
        "oof",
        "offline",
        "unknown",
        "other",
    ] {
        t.kind = kind.into();
        let icons = t.icon_pixmap();
        assert_eq!(icons.len(), 1, "{kind}");
        assert_eq!(icons[0].data.len(), 64 * 64 * 4, "{kind}");
        assert!(pixmap(presence_png(kind)).is_some(), "{kind}");
    }
    // Each presence has its own picture.
    assert_ne!(tray_png("busy"), tray_png("available"));
    assert_eq!(tray_png("nonsense"), tray_png("unknown"));
    // Clicking the icon brings the window back.
    t.activate(0, 0);
    assert_eq!(rx.try_recv().unwrap(), Action::Show);
}

/// The menu's last rows quit and collect support files; underscores in a
/// name aren't taken as mnemonics.
#[test]
fn the_menu_rows_send_their_actions() {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let mut t = OstTray::new(tx);
    t.name_line = "A_B | Org".into();
    t.status_label = "Out_of office".into();
    let menu = t.menu();
    match &menu[0] {
        MenuItem::Standard(s) => assert_eq!(s.label, "A__B | Org"),
        _ => panic!("the name row"),
    }
    match &menu[1] {
        MenuItem::SubMenu(s) => {
            assert_eq!(s.label, "Out__of office");
            // Reset Status, after a separator.
            assert!(matches!(s.submenu[6], MenuItem::Separator));
            if let MenuItem::Standard(reset) = &s.submenu[7] {
                assert_eq!(reset.label, "Reset Status");
                (reset.activate)(&mut t);
            }
        }
        _ => panic!("the status row"),
    }
    assert_eq!(rx.try_recv().unwrap(), Action::Status("Reset"));
    if let MenuItem::SubMenu(help) = &menu[3]
        && let MenuItem::Standard(collect) = &help.submenu[0]
    {
        assert_eq!(collect.label, "Collect Support Files");
        (collect.activate)(&mut t);
    }
    assert_eq!(rx.try_recv().unwrap(), Action::CollectSupportFiles);
    if let MenuItem::Standard(quit) = &menu[4] {
        (quit.activate)(&mut t);
    }
    assert_eq!(rx.try_recv().unwrap(), Action::Quit);
    // Not a PNG: no icon.
    assert!(pixmap(b"not a png").is_none());
}
