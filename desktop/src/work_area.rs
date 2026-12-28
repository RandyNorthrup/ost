// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The work area of one monitor under X11: what its panels leave free, for
//! the notification banner's place (Teams keeps its toast 90 px above the
//! primary monitor's work area; TASK-0801).
//!
//! `_NET_WORKAREA` is one rectangle for the whole X desktop, which can't say
//! which monitor has a panel. Qt's `availableGeometry()` is the screen cut to
//! it with one monitor; with several, Qt 6.10 gives the whole monitor, panels
//! and all. Two properties say it per monitor:
//!
//! - `_GTK_WORKAREAS_D<desktop>`, a work area per monitor, where the window
//!   manager sets it (Mutter and its relatives);
//! - `_NET_WM_STRUT_PARTIAL` (or the older `_NET_WM_STRUT`) on each dock
//!   (EWMH): what it reserves, counted from the X desktop's edges, not its
//!   monitor's.
//!
//! native.cpp reads the properties and asks [`ost_work_area`]; the rules here
//! have no X connection, so they're tested on property values. Wayland never
//! comes here: there the compositor places the banner.

/// A rectangle, in X pixels or (`geometry`, `available`) Qt's.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    fn right(&self) -> i64 {
        i64::from(self.x) + i64::from(self.w)
    }
    fn bottom(&self) -> i64 {
        i64::from(self.y) + i64::from(self.h)
    }
    /// What both cover; None when they don't overlap.
    fn cut(&self, o: &Rect) -> Option<Rect> {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let w = self.right().min(o.right()) - i64::from(x);
        let h = self.bottom().min(o.bottom()) - i64::from(y);
        (w > 0 && h > 0).then_some(Rect::new(x, y, w as i32, h as i32))
    }
}

/// A window that reserves screen space (native.cpp's `OstDock`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Dock {
    /// Where it is on the X desktop; empty when it couldn't be read.
    pub rect: Rect,
    /// `_NET_WM_DESKTOP`; `ALL_DESKTOPS` where it isn't set.
    pub desktop: u32,
    /// `_NET_WM_STRUT_PARTIAL` and `_NET_WM_STRUT`, and how many values each
    /// property held (0: not set, or not cardinals).
    pub partial: [u32; 12],
    pub partial_len: u32,
    pub strut: [u32; 4],
    pub strut_len: u32,
}

/// EWMH's `_NET_WM_DESKTOP` of a window on every desktop.
pub const ALL_DESKTOPS: u32 = 0xFFFF_FFFF;

/// What the X server says, and what Qt makes of it.
#[derive(Clone, Copy, Debug)]
pub struct Desktop<'a> {
    /// The root window's size.
    pub root: (i32, i32),
    /// Every monitor, in X pixels, and which of them is asked about.
    pub monitors: &'a [Rect],
    pub monitor: usize,
    /// `_NET_CURRENT_DESKTOP`.
    pub current: u32,
    /// `_GTK_WORKAREAS_D<current>`: x, y, width, height of each work area;
    /// empty where the window manager doesn't set it.
    pub gtk: &'a [u32],
    pub docks: &'a [Dock],
    /// The X server is XWayland: the Wayland panels aren't among `docks`.
    pub xwayland: bool,
    /// The monitor's geometry and available geometry as Qt has them (the
    /// place in X pixels, the size divided by `scale`).
    pub geometry: Rect,
    pub available: Rect,
    pub scale: f64,
}

/// X pixels reserved at each edge of a monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct Insets {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

/// The monitor's work area, in Qt's pixels.
///
/// The window manager's own area per monitor first; then, with several
/// monitors, the docks'. One monitor's area is right in `_NET_WORKAREA`
/// (which also has the margins some window managers keep), so there the docks
/// only count where Qt found nothing reserved. Qt's area stands where nothing
/// better is known.
pub fn work_area(d: &Desktop) -> Rect {
    let Some(monitor) = d.monitors.get(d.monitor) else {
        return d.available;
    };
    if let Some(i) = gtk_insets(monitor, d.gtk) {
        return shrink(d, i);
    }
    if d.monitors.len() == 1 && d.available != d.geometry {
        return d.available;
    }
    let Some(i) = dock_insets(d, monitor) else {
        return d.available;
    };
    let docks = shrink(d, i);
    if d.xwayland {
        // Only the X docks are known: what Qt found reserved stays so.
        return docks.cut(&d.available).unwrap_or(d.available);
    }
    docks
}

/// Qt's geometry less `i`, which is in X pixels.
fn shrink(d: &Desktop, i: Insets) -> Rect {
    let scale = if d.scale.is_finite() && d.scale > 0.0 {
        d.scale
    } else {
        1.0
    };
    let px = |v: i32| (f64::from(v) / scale).round() as i32;
    let g = d.geometry;
    Rect::new(
        g.x + px(i.left),
        g.y + px(i.top),
        g.w - px(i.left) - px(i.right),
        g.h - px(i.top) - px(i.bottom),
    )
}

/// The insets of the work area in `gtk` that lies in `monitor` (the largest,
/// should several). None when none does: a property left from another monitor
/// layout, or a broken one.
fn gtk_insets(monitor: &Rect, gtk: &[u32]) -> Option<Insets> {
    // (A monitor's size in X pixels is Qt's times the scale: a pixel off.)
    const SLACK: i64 = 1;
    if !gtk.len().is_multiple_of(4) {
        return None;
    }
    gtk.as_chunks::<4>()
        .0
        .iter()
        .filter_map(|v| {
            // (Cardinals on the wire, but a monitor's place may be negative.)
            let r = Rect::new(v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32);
            let inside = r.w > 0
                && r.h > 0
                && i64::from(r.x) >= i64::from(monitor.x) - SLACK
                && i64::from(r.y) >= i64::from(monitor.y) - SLACK
                && r.right() <= monitor.right() + SLACK
                && r.bottom() <= monitor.bottom() + SLACK;
            inside.then_some(r)
        })
        .max_by_key(|r| i64::from(r.w) * i64::from(r.h))
        .map(|r| Insets {
            left: (r.x - monitor.x).max(0),
            top: (r.y - monitor.y).max(0),
            right: (monitor.right() - r.right()).max(0) as i32,
            bottom: (monitor.bottom() - r.bottom()).max(0) as i32,
        })
}

/// One edge's strut: `size` px from the X desktop's edge, along `from..=to`.
#[derive(Clone, Copy, Debug)]
struct Strut {
    size: i64,
    from: i64,
    to: i64,
}

/// A dock's struts (left, right, top, bottom), None at an edge it reserves
/// nothing at or gives a value that can't be: larger than the X desktop, or a
/// span that ends before it starts. The older property has no spans: the
/// whole edge.
fn struts(d: &Desktop, dock: &Dock) -> [Option<Strut>; 4] {
    let (w, h) = (i64::from(d.root.0), i64::from(d.root.1));
    let edge = |i: usize| -> Option<Strut> {
        let (across, along) = if i < 2 { (w, h) } else { (h, w) };
        let s = if dock.partial_len == 12 {
            Strut {
                size: dock.partial[i].into(),
                from: dock.partial[4 + 2 * i].into(),
                to: dock.partial[5 + 2 * i].into(),
            }
        } else if dock.strut_len == 4 {
            Strut {
                size: dock.strut[i].into(),
                from: 0,
                to: along - 1,
            }
        } else {
            return None;
        };
        (s.size > 0 && s.size <= across && s.from <= s.to).then_some(s)
    };
    [edge(0), edge(1), edge(2), edge(3)]
}

/// What the docks on the current desktop reserve on `monitor`; None when no
/// dock reserves anything on any monitor.
///
/// A strut counts from the X desktop's edge, so a panel at the bottom of the
/// upper of two monitors reserves everything below it, the lower monitor
/// too. So a dock counts only for the monitors its window is on, and a strut
/// that would leave nothing of a monitor isn't that monitor's.
fn dock_insets(d: &Desktop, monitor: &Rect) -> Option<Insets> {
    let mut out = Insets::default();
    let mut any = false;
    for dock in d.docks {
        if dock.desktop != ALL_DESKTOPS && dock.desktop != d.current {
            continue;
        }
        let edges = struts(d, dock);
        any |= edges.iter().any(Option::is_some);
        // (A dock on no monitor, slid away or its place not read: its struts
        // alone say where it is.)
        let on = |m: &Rect| m.cut(&dock.rect).is_some();
        if !on(monitor) && d.monitors.iter().any(on) {
            continue;
        }
        let (x, y) = (i64::from(monitor.x), i64::from(monitor.y));
        let (w, h) = (i64::from(monitor.w), i64::from(monitor.h));
        let (root_w, root_h) = (i64::from(d.root.0), i64::from(d.root.1));
        // How far the strut at `edge` reaches into the monitor.
        let into = |edge: usize| -> i32 {
            let Some(s) = edges[edge] else { return 0 };
            let (start, len, size, reach) = match edge {
                0 => (y, h, w, s.size - x),
                1 => (y, h, w, x + w - (root_w - s.size)),
                2 => (x, w, h, s.size - y),
                _ => (x, w, h, y + h - (root_h - s.size)),
            };
            let along = s.from < start + len && s.to >= start;
            if along && reach > 0 && reach < size {
                reach as i32
            } else {
                0
            }
        };
        out.left = out.left.max(into(0));
        out.right = out.right.max(into(1));
        out.top = out.top.max(into(2));
        out.bottom = out.bottom.max(into(3));
    }
    // (Docks that leave nothing between them: not to be believed.)
    if i64::from(out.left) + i64::from(out.right) >= i64::from(monitor.w) {
        (out.left, out.right) = (0, 0);
    }
    if i64::from(out.top) + i64::from(out.bottom) >= i64::from(monitor.h) {
        (out.top, out.bottom) = (0, 0);
    }
    any.then_some(out)
}

/// native.cpp's `OstDesktop`: [`Desktop`] as C++ hands it over.
#[repr(C)]
pub struct RawDesktop {
    monitors: *const Rect,
    gtk: *const u32,
    docks: *const Dock,
    scale: f64,
    monitor_count: u32,
    gtk_count: u32,
    dock_count: u32,
    monitor: u32,
    root_w: i32,
    root_h: i32,
    current: u32,
    xwayland: u32,
    geometry: Rect,
    available: Rect,
}

// (native.cpp asserts the same sizes.)
const _: () = assert!(size_of::<Dock>() == 92 && size_of::<RawDesktop>() == 96);

/// `count` values at `p`, none when it's null.
///
/// # Safety
/// `p` is null or holds `count` values that outlive the use of the slice.
unsafe fn values<'a, T>(p: *const T, count: u32) -> &'a [T] {
    if p.is_null() {
        return &[];
    }
    // SAFETY: the caller's contract.
    unsafe { std::slice::from_raw_parts(p, count as usize) }
}

/// [`work_area`] for native.cpp's ost_banner_place, under X11 only. False
/// (and `out` untouched) for a null argument.
///
/// # Safety
/// `d` is null or a live `OstDesktop` whose pointers are null or hold as many
/// values as their counts say; `out` is null or writable. Nothing is kept.
#[unsafe(no_mangle)]
unsafe extern "C" fn ost_work_area(d: *const RawDesktop, out: *mut Rect) -> bool {
    crate::ffi::guard("ost_work_area", false, || {
        if d.is_null() || out.is_null() {
            return false;
        }
        // SAFETY: not null (checked), so live for the call.
        let d = unsafe { &*d };
        // SAFETY: the counts are the arrays' own (the caller's contract).
        let (monitors, gtk, docks) = unsafe {
            (
                values(d.monitors, d.monitor_count),
                values(d.gtk, d.gtk_count),
                values(d.docks, d.dock_count),
            )
        };
        let area = work_area(&Desktop {
            root: (d.root_w, d.root_h),
            monitors,
            monitor: d.monitor as usize,
            current: d.current,
            gtk,
            docks,
            xwayland: d.xwayland != 0,
            geometry: d.geometry,
            available: d.available,
            scale: d.scale,
        });
        // SAFETY: not null (checked), so writable.
        unsafe { *out = area };
        true
    })
}

/// Where the banner is, as native.cpp reads it back after placing it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Placed {
    pub banner: Rect,
    /// Its monitor and the monitor's work area, in Qt's pixels.
    pub monitor: Rect,
    pub area: Rect,
}

/// `--banner-screen-test`'s measure of a banner in `corner` ("BR", "TR",
/// "BL", "TL"): its gap to the work area's top or bottom, and `ok` when that
/// is `want` and it's flush with the side. `edge` is its distance from the
/// monitor's own edge, which a Wayland run on the same output must share.
/// `placed` None: Wayland, where the compositor keeps the margin asked for
/// and tells no one where the banner is, so there's nothing to measure.
pub fn gap_report(placed: Option<&Placed>, corner: &str, want: i32) -> serde_json::Value {
    let Some(p) = placed else {
        return serde_json::json!({ "measured": false, "gap": want, "ok": true });
    };
    let to = |r: &Rect| {
        if corner.starts_with('T') {
            i64::from(p.banner.y) - i64::from(r.y)
        } else {
            r.bottom() - p.banner.bottom()
        }
    };
    let side = if corner.ends_with('L') {
        i64::from(p.banner.x) - i64::from(p.area.x)
    } else {
        p.area.right() - p.banner.right()
    };
    let gap = to(&p.area);
    let a = p.area;
    serde_json::json!({
        "measured": true,
        "gap": gap,
        "side": side,
        "edge": to(&p.monitor),
        "area": format!("{},{} {}x{}", a.x, a.y, a.w, a.h),
        "ok": gap == i64::from(want) && side == 0,
    })
}

#[cfg(test)]
#[path = "work_area_tests.rs"]
mod tests;
