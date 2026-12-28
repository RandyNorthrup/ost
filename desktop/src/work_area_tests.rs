// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! work_area.rs on property values as panels and window managers set them.
//! The banner's gap is what's left between it and the area computed here.

use super::*;

const HD: Rect = Rect::new(0, 0, 1920, 1080);

/// A panel at `rect` with `_NET_WM_STRUT_PARTIAL`.
fn panel(rect: Rect, partial: [u32; 12]) -> Dock {
    Dock {
        rect,
        desktop: ALL_DESKTOPS,
        partial,
        partial_len: 12,
        ..Dock::default()
    }
}

/// An X11 session at scale 1 whose Qt found nothing reserved.
fn desktop<'a>(root: (i32, i32), monitors: &'a [Rect], docks: &'a [Dock]) -> Desktop<'a> {
    Desktop {
        root,
        monitors,
        monitor: 0,
        current: 0,
        gtk: &[],
        docks,
        xwayland: false,
        geometry: monitors[0],
        available: monitors[0],
        scale: 1.0,
    }
}

/// The work area of each monitor, at scale 1.
fn areas(d: &Desktop) -> Vec<Rect> {
    (0..d.monitors.len())
        .map(|i| {
            let m = d.monitors[i];
            work_area(&Desktop {
                monitor: i,
                geometry: m,
                available: d.available.cut(&m).unwrap_or(m),
                ..*d
            })
        })
        .collect()
}

/// Two monitors of the same size, a panel at each edge of the left one.
#[test]
fn a_panel_at_each_edge_counts_for_its_own_monitor() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let other = monitors[1];
    for (dock, want) in [
        (
            panel(
                Rect::new(0, 0, 48, 1080),
                [48, 0, 0, 0, 0, 1079, 0, 0, 0, 0, 0, 0],
            ),
            Rect::new(48, 0, 1872, 1080),
        ),
        (
            panel(
                Rect::new(0, 0, 1920, 30),
                [0, 0, 30, 0, 0, 0, 0, 0, 0, 1919, 0, 0],
            ),
            Rect::new(0, 30, 1920, 1050),
        ),
        (
            panel(
                Rect::new(0, 1034, 1920, 46),
                [0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 1919],
            ),
            Rect::new(0, 0, 1920, 1034),
        ),
        // At the inner edge: the strut counts from the desktop's far edge,
        // across the whole other monitor.
        (
            panel(
                Rect::new(1880, 0, 40, 1080),
                [0, 1960, 0, 0, 0, 0, 0, 1079, 0, 0, 0, 0],
            ),
            Rect::new(0, 0, 1880, 1080),
        ),
    ] {
        let docks = [dock];
        let d = desktop((3840, 1080), &monitors, &docks);
        assert_eq!(areas(&d), [want, other], "{dock:?}");
    }
    // At the inner edge of the right-hand one.
    let docks = [panel(
        Rect::new(1920, 0, 48, 1080),
        [1968, 0, 0, 0, 0, 1079, 0, 0, 0, 0, 0, 0],
    )];
    let d = desktop((3840, 1080), &monitors, &docks);
    assert_eq!(areas(&d), [HD, Rect::new(1968, 0, 1872, 1080)]);
}

/// The live case (2026-12-14): the primary's panel ends above the bottom of
/// the desktop, which a larger monitor sets, and the banner sat 46 px low.
#[test]
fn a_panel_on_the_smaller_of_two_monitors_is_subtracted() {
    let monitors = [HD, Rect::new(1920, 0, 2560, 1440)];
    let docks = [panel(
        Rect::new(0, 1034, 1920, 46),
        [0, 0, 0, 406, 0, 0, 0, 0, 0, 0, 0, 1919],
    )];
    let d = desktop((4480, 1440), &monitors, &docks);
    assert_eq!(areas(&d), [Rect::new(0, 0, 1920, 1034), monitors[1]]);
}

/// `_NET_WORKAREA` made from another monitor's panel (0,0 3840x1034 here)
/// takes nothing from the monitor without one, should Qt cut the screen to it.
#[test]
fn another_monitors_panel_leaves_this_one_whole() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let docks = [panel(
        Rect::new(1920, 1034, 1920, 46),
        [0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 1920, 3839],
    )];
    let d = Desktop {
        available: Rect::new(0, 0, 1920, 1034),
        ..desktop((3840, 1080), &monitors, &docks)
    };
    assert_eq!(work_area(&d), HD);
    // Its place unknown: the strut's span says whose edge it is.
    let docks = [Dock {
        rect: Rect::default(),
        ..docks[0]
    }];
    let d = desktop((3840, 1080), &monitors, &docks);
    assert_eq!(areas(&d), [HD, Rect::new(1920, 0, 1920, 1034)]);
}

#[test]
fn a_panel_between_stacked_monitors_is_the_upper_ones() {
    let monitors = [HD, Rect::new(0, 1080, 1920, 1080)];
    let strut = [0, 0, 0, 1126, 0, 0, 0, 0, 0, 0, 0, 1919];
    let upper = Rect::new(0, 0, 1920, 1034);
    // (Its shadow reaching into the lower monitor; its place unknown.)
    for rect in [
        Rect::new(0, 1034, 1920, 46),
        Rect::new(0, 1024, 1920, 66),
        Rect::default(),
    ] {
        let docks = [panel(rect, strut)];
        let d = desktop((1920, 2160), &monitors, &docks);
        assert_eq!(areas(&d), [upper, monitors[1]], "{rect:?}");
    }
    // At the top of the lower one.
    let docks = [panel(
        Rect::new(0, 1080, 1920, 30),
        [0, 0, 1110, 0, 0, 0, 0, 0, 0, 1919, 0, 0],
    )];
    let d = desktop((1920, 2160), &monitors, &docks);
    assert_eq!(areas(&d), [HD, Rect::new(0, 1110, 1920, 1050)]);
}

/// A panel over both monitors, one that covers part of an edge, and two
/// panels at one edge: the thicker counts.
#[test]
fn wide_short_and_doubled_panels() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let docks = [
        panel(
            Rect::new(0, 0, 3840, 28),
            [0, 0, 28, 0, 0, 0, 0, 0, 0, 3839, 0, 0],
        ),
        panel(
            Rect::new(600, 1000, 700, 80),
            [0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 600, 1299],
        ),
        panel(
            Rect::new(0, 1050, 400, 30),
            [0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 399],
        ),
    ];
    let d = desktop((3840, 1080), &monitors, &docks);
    assert_eq!(
        areas(&d),
        [Rect::new(0, 28, 1920, 972), Rect::new(1920, 28, 1920, 1052)]
    );
}

#[test]
fn a_dock_on_another_desktop_reserves_nothing_here() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let mut docks = [panel(
        Rect::new(0, 1034, 1920, 46),
        [0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 1919],
    )];
    docks[0].desktop = 2;
    let there = Desktop {
        current: 2,
        ..desktop((3840, 1080), &monitors, &docks)
    };
    assert_eq!(work_area(&there), Rect::new(0, 0, 1920, 1034));
    let here = desktop((3840, 1080), &monitors, &docks);
    assert_eq!(work_area(&here), HD);
}

/// The older `_NET_WM_STRUT` has no spans; `_NET_WM_STRUT_PARTIAL` comes
/// first where both are set.
#[test]
fn the_older_strut_property_counts_without_the_newer() {
    let monitors = [HD, Rect::new(1920, 0, 2560, 1440)];
    let old = Dock {
        rect: Rect::new(0, 1034, 1920, 46),
        desktop: ALL_DESKTOPS,
        strut: [0, 0, 0, 406],
        strut_len: 4,
        ..Dock::default()
    };
    let docks = [old];
    let d = desktop((4480, 1440), &monitors, &docks);
    assert_eq!(areas(&d), [Rect::new(0, 0, 1920, 1034), monitors[1]]);
    let docks = [Dock {
        partial: [0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 0, 1919],
        partial_len: 12,
        ..old
    }];
    let d = desktop((4480, 1440), &monitors, &docks);
    assert_eq!(work_area(&d), Rect::new(0, 0, 1920, 1040));
}

/// Values that can't be: each leaves Qt's area as it was.
#[test]
fn missing_and_broken_struts_leave_qts_area() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let rect = Rect::new(0, 1034, 1920, 46);
    let good = panel(rect, [0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 1919]);
    for dock in [
        Dock {
            partial_len: 0,
            ..good
        },
        // Cut short, or too long.
        Dock {
            partial_len: 4,
            ..good
        },
        Dock {
            partial_len: 13,
            ..good
        },
        Dock {
            partial_len: 0,
            strut: [0, 0, 0, 46],
            strut_len: 3,
            ..good
        },
        // Nothing reserved (a panel that hides itself).
        panel(rect, [0; 12]),
        // Larger than the desktop; a span that ends before it starts.
        panel(
            rect,
            [u32::MAX, 0, 0, u32::MAX, 0, 1079, 0, 0, 0, 0, 0, 1919],
        ),
        panel(rect, [0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 1919, 0]),
    ] {
        let docks = [dock];
        let d = Desktop {
            available: Rect::new(0, 0, 1920, 1070),
            ..desktop((3840, 1080), &monitors, &docks)
        };
        assert_eq!(work_area(&d), d.available, "{dock:?}");
    }
    // A monitor that isn't there, and no scale.
    let docks = [good];
    let d = desktop((3840, 1080), &monitors, &docks);
    assert_eq!(work_area(&Desktop { monitor: 9, ..d }), HD);
    for scale in [0.0, f64::NAN] {
        assert_eq!(
            work_area(&Desktop { scale, ..d }),
            Rect::new(0, 0, 1920, 1034)
        );
    }
}

/// Struts that leave nothing of a monitor aren't its own, alone or together.
#[test]
fn struts_never_take_a_whole_monitor() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let docks = [
        panel(HD, [0, 0, 0, 1080, 0, 0, 0, 0, 0, 0, 0, 1919]),
        panel(HD, [1000, 2920, 0, 0, 0, 1079, 0, 1079, 0, 0, 0, 0]),
        panel(HD, [0, 0, 600, 600, 0, 0, 0, 0, 0, 1919, 0, 1919]),
    ];
    let d = desktop((3840, 1080), &monitors, &docks);
    assert_eq!(work_area(&d), HD);
}

/// One monitor: `_NET_WORKAREA` is that monitor's own, margins the window
/// manager keeps included; the docks count where nothing sets it.
#[test]
fn one_monitor_keeps_qts_area_unless_nothing_is_reserved() {
    let docks = [panel(
        Rect::new(0, 1034, 1920, 46),
        [0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 1919],
    )];
    let d = desktop((1920, 1080), &[HD], &docks);
    assert_eq!(work_area(&d), Rect::new(0, 0, 1920, 1034));
    let margins = Rect::new(10, 10, 1900, 1014);
    let d = Desktop {
        available: margins,
        ..d
    };
    assert_eq!(work_area(&d), margins);
}

/// The window manager's own area per monitor beats the docks, whichever
/// place it has in the property.
#[test]
fn gtk_workareas_come_first() {
    let monitors = [HD, Rect::new(1920, 0, 2560, 1440)];
    let docks = [panel(
        Rect::new(0, 1034, 1920, 46),
        [0, 0, 0, 406, 0, 0, 0, 0, 0, 0, 0, 1919],
    )];
    let gtk = [1920, 0, 2560, 1440, 0, 32, 1920, 1000];
    let d = Desktop {
        gtk: &gtk,
        ..desktop((4480, 1440), &monitors, &docks)
    };
    assert_eq!(areas(&d), [Rect::new(0, 32, 1920, 1000), monitors[1]]);
    // Also over what Qt has for a single monitor.
    let d = Desktop {
        available: Rect::new(0, 0, 1920, 1034),
        gtk: &gtk[4..],
        ..desktop((1920, 1080), &[HD], &[])
    };
    assert_eq!(work_area(&d), Rect::new(0, 32, 1920, 1000));
}

/// As recorded from window managers over a 1920x1080 or 2048x1536 primary
/// with a dock at its bottom (2026-12-26): Mutter 46.2 keeps both areas,
/// Openbox 3.6.1 and Xfwm 4.18 only cut the whole desktop short.
#[test]
fn recorded_window_managers() {
    let strut = |span| [0, 0, 0, 406, 0, 0, 0, 0, 0, 0, 0, span];
    let monitors = [Rect::new(0, 0, 2048, 1536), Rect::new(2048, 0, 2048, 1536)];
    let gtk = [0, 0, 2048, 1130, 2048, 0, 2048, 1536];
    let docks = [panel(Rect::new(0, 1034, 1920, 46), strut(1919))];
    let d = Desktop {
        gtk: &gtk,
        available: Rect::new(0, 0, 4096, 1130),
        ..desktop((4096, 1536), &monitors, &docks)
    };
    assert_eq!(areas(&d), [Rect::new(0, 0, 2048, 1130), monitors[1]]);
    let monitors = [HD, Rect::new(1920, 0, 2560, 1440)];
    let d = Desktop {
        available: Rect::new(0, 0, 4480, 1034),
        ..desktop((4480, 1440), &monitors, &docks)
    };
    assert_eq!(areas(&d), [Rect::new(0, 0, 1920, 1034), monitors[1]]);
}

/// A property of an older layout or cut short: the docks instead.
#[test]
fn gtk_workareas_that_fit_no_monitor_are_passed_over() {
    let monitors = [HD, Rect::new(1920, 0, 2560, 1440)];
    let docks = [panel(
        Rect::new(0, 1034, 1920, 46),
        [0, 0, 0, 406, 0, 0, 0, 0, 0, 0, 0, 1919],
    )];
    for gtk in [
        &[0, 0, 3840, 2160][..],
        &[0, 0, 1920, 1000, 0],
        &[0, 0, 0, 0],
        &[u32::MAX - 10, 0, 1920, 1000],
        &[0, 0, u32::MAX, u32::MAX],
    ] {
        let d = Desktop {
            gtk,
            ..desktop((4480, 1440), &monitors, &docks)
        };
        assert_eq!(work_area(&d), Rect::new(0, 0, 1920, 1034), "{gtk:?}");
    }
}

/// Qt keeps a monitor's place in X pixels and divides its size.
#[test]
fn scale_factors_divide_what_is_reserved() {
    let monitors = [
        Rect::new(1920, 360, 2560, 1440),
        Rect::new(0, 0, 1920, 1080),
    ];
    // An 88 px panel under a 2560x1440 monitor that ends the desktop.
    let docks = [panel(
        Rect::new(1920, 1712, 2560, 88),
        [0, 0, 0, 88, 0, 0, 0, 0, 0, 0, 1920, 4479],
    )];
    for (scale, geometry, want) in [
        (
            2.0,
            Rect::new(1920, 360, 1280, 720),
            Rect::new(1920, 360, 1280, 676),
        ),
        // (70.4 rounds to 70.)
        (
            1.25,
            Rect::new(1920, 360, 2048, 1152),
            Rect::new(1920, 360, 2048, 1082),
        ),
    ] {
        let d = Desktop {
            geometry,
            available: geometry,
            scale,
            ..desktop((4480, 1800), &monitors, &docks)
        };
        assert_eq!(work_area(&d), want, "{scale}");
        let gtk = [1920, 360, 2560, 1352];
        let d = Desktop {
            gtk: &gtk,
            docks: &[],
            ..d
        };
        assert_eq!(work_area(&d), want, "{scale}, _GTK_WORKAREAS");
    }
}

/// XWayland: the Wayland panels aren't among the docks, so an X dock takes
/// nothing back of what Qt found reserved.
#[test]
fn under_xwayland_the_docks_only_add() {
    let monitors = [HD, Rect::new(1920, 0, 1920, 1080)];
    let docks = [panel(
        Rect::new(0, 0, 1920, 30),
        [0, 0, 30, 0, 0, 0, 0, 0, 0, 1919, 0, 0],
    )];
    let d = Desktop {
        available: Rect::new(0, 0, 1920, 1034),
        xwayland: true,
        ..desktop((3840, 1080), &monitors, &docks)
    };
    assert_eq!(work_area(&d), Rect::new(0, 30, 1920, 1004));
    // Nothing known of the panels (KWin's own aren't told): Qt's area.
    assert_eq!(work_area(&Desktop { docks: &[], ..d }), d.available);
}

/// The C entry native.cpp calls.
#[test]
fn native_hands_over_the_same_desktop() {
    let monitors = [HD, Rect::new(1920, 0, 2560, 1440)];
    let docks = [panel(
        Rect::new(0, 1034, 1920, 46),
        [0, 0, 0, 406, 0, 0, 0, 0, 0, 0, 0, 1919],
    )];
    let raw = RawDesktop {
        monitors: monitors.as_ptr(),
        gtk: std::ptr::null(),
        docks: docks.as_ptr(),
        scale: 1.0,
        monitor_count: 2,
        gtk_count: 0,
        dock_count: 1,
        monitor: 0,
        root_w: 4480,
        root_h: 1440,
        current: 0,
        xwayland: 0,
        geometry: HD,
        available: HD,
    };
    let mut out = Rect::default();
    // SAFETY: live locals whose counts are their own.
    assert!(unsafe { ost_work_area(&raw, &mut out) });
    assert_eq!(out, Rect::new(0, 0, 1920, 1034));
    // SAFETY: null is refused.
    unsafe {
        assert!(!ost_work_area(std::ptr::null(), &mut out));
        assert!(!ost_work_area(&raw, std::ptr::null_mut()));
    }
}

/// --banner-screen-test's verdict.
#[test]
fn the_gap_report_fails_a_banner_off_its_place() {
    // Bottom right of a 1920x1080 monitor with a 46 px panel.
    let placed = Placed {
        banner: Rect::new(1548, 816, 372, 128),
        monitor: HD,
        area: Rect::new(0, 0, 1920, 1034),
    };
    let r = gap_report(Some(&placed), "BR", 90);
    assert_eq!(
        r,
        serde_json::json!({
            "measured": true, "gap": 90, "side": 0, "edge": 136,
            "area": "0,0 1920x1034", "ok": true
        })
    );
    // 46 px too low, as before TASK-0801.
    let low = Placed {
        banner: Rect::new(1548, 862, 372, 128),
        ..placed
    };
    let r = gap_report(Some(&low), "BR", 90);
    assert_eq!((&r["gap"], &r["ok"]), (&44.into(), &false.into()));
    // Not flush with its side.
    let r = gap_report(Some(&placed), "BL", 90);
    assert_eq!((&r["side"], &r["ok"]), (&1548.into(), &false.into()));
    // The top left corner, under a top panel.
    let top = Placed {
        banner: Rect::new(0, 120, 372, 128),
        monitor: HD,
        area: Rect::new(0, 30, 1920, 1050),
    };
    let r = gap_report(Some(&top), "TL", 90);
    assert_eq!(
        (&r["gap"], &r["edge"], &r["ok"]),
        (&90.into(), &120.into(), &true.into())
    );
}

/// Nothing changes on Wayland: the X work area is read only in the xcb
/// branch of ost_banner_place, which returns before the layer surface's
/// anchors and margins, the margin alone as before; and there is no gap to
/// measure there.
#[test]
fn wayland_keeps_the_layer_surfaces_margin() {
    let native = include_str!("native.cpp");
    let place = native
        .split_once("extern \"C\" void ost_banner_place(")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .map(|(body, _)| body)
        .expect("ost_banner_place");
    let (before, xcb) = place
        .split_once("if (QGuiApplication::platformName() == QLatin1String(\"xcb\")) {\n")
        .expect("the xcb branch");
    let (xcb, wayland) = xcb.split_once("\n    }\n").expect("the xcb branch's end");
    assert!(xcb.contains("x11_work_area(screen)") && xcb.trim_end().ends_with("return;"));
    assert!(!before.contains("work_area") && !wayland.contains("work_area"));
    assert!(wayland.contains("ls->setAnchors(s, (top ? 1 : 2) | (left ? 4 : 8));"));
    assert!(
        wayland.contains("ls->setMargins(s, QMargins(0, top ? margin : 0, 0, top ? 0 : margin));")
    );
    assert_eq!(
        gap_report(None, "BR", 90),
        serde_json::json!({ "measured": false, "gap": 90, "ok": true })
    );
}

/// A monitor's work area for QML (TASK-1251) is `x11_work_area` under X11
/// and Qt's elsewhere; without a name, a place for the answer or the GUI
/// thread it is refused.
#[test]
fn a_monitors_work_area_is_x11s_own_under_x11() {
    let native = include_str!("native.cpp");
    let body = |head: &str| {
        let rest = native.split_once(head).expect(head).1;
        rest.split_once("\n}\n").expect(head).0.to_string()
    };
    let area = body("QRect monitor_work_area(QScreen *screen)\n{");
    let (x11, elsewhere) = area.split_once("return x11_work_area(screen);").unwrap();
    assert!(x11.trim_end().ends_with("QLatin1String(\"xcb\"))"), "{x11}");
    assert_eq!(elsewhere.trim(), "return screen->availableGeometry();");
    assert!(body("bool ost_item_work_area(").contains("monitor_work_area(screen)"));

    unsafe extern "C" {
        fn ost_item_work_area(
            item: *mut core::ffi::c_void,
            name: *const core::ffi::c_char,
            out: *mut Rect,
        ) -> bool;
    }
    let mut out = Rect::new(1, 2, 3, 4);
    let item = std::ptr::null_mut();
    // SAFETY: each pointer is null, which it takes, or outlives the call.
    unsafe {
        assert!(!ost_item_work_area(
            item,
            c"".as_ptr(),
            std::ptr::null_mut()
        ));
        assert!(!ost_item_work_area(item, std::ptr::null(), &mut out));
        assert!(!ost_item_work_area(item, c"".as_ptr(), &mut out));
    }
    assert_eq!(out, Rect::new(1, 2, 3, 4));
}
