// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `WindowTool`: a QML item that tells and sets what QML can't about the
//! window it is in.
//!
//! - `exposed()`: whether the desktop shows the window. A Wayland client is
//!   never told it was minimized (Qt's `visibility` stays `Windowed` after
//!   KWin's, GNOME's or Hyprland's minimize, a move to another workspace,
//!   a click on its taskbar button): the compositor only stops drawing it,
//!   which Qt reports as the window no longer being exposed (xdg-shell's
//!   `suspended` state, or frame callbacks that stop coming). Teams' compact
//!   call view opens on exactly that (CallWindow.qml).
//! - `layerPrepare` / `layerPlace`: make the window a wlr-layer-shell
//!   surface (where the compositor has one: KDE Plasma, Hyprland, Sway…)
//!   and anchor it, as a floating always-on-top window Teams places itself
//!   needs on Wayland, where an app can neither place its windows nor keep
//!   them above others (src/native.cpp).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtQuick/QQuickItem>);
        type QQuickItem;
        include!(<QtCore/QObject>);
        type QObject;
        include!("cxx-qt-lib/qrectf.h");
        type QRectF = cxx_qt_lib::QRectF;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickItem]
        type WindowTool = super::WindowToolRust;
    }

    unsafe extern "RustQt" {
        /// Whether this item's window is shown on the screen now (false
        /// while minimized, on another workspace or not yet shown).
        #[qinvokable]
        fn exposed(self: Pin<&mut WindowTool>) -> bool;

        /// What the panels leave free of the monitor named `screen_name`,
        /// or with "" of the one the item's window is on, in Qt's pixels
        /// (native.cpp `monitor_work_area`). Empty where there is none.
        #[qinvokable]
        #[cxx_name = "workArea"]
        fn work_area(self: Pin<&mut WindowTool>, screen_name: &QString) -> QRectF;

        /// Before the window first shows: make it a layer-shell surface on
        /// `layer` (2 top, 3 overlay) that takes the keyboard only when
        /// clicked and shows without taking focus, named `scope`. False
        /// where there is no layer shell (X11, GNOME): the window stays an
        /// ordinary one.
        #[qinvokable]
        #[cxx_name = "layerPrepare"]
        fn layer_prepare(self: Pin<&mut WindowTool>, scope: &QString, layer: i32) -> bool;

        /// Before the window first shows, on KWin: a layer-shell surface over
        /// everything for another layer-shell window's menus, which takes the
        /// keyboard as it shows; KWin gives it back when the window hides
        /// (TASK-1148). False elsewhere: the menus stay in their own window.
        #[qinvokable]
        #[cxx_name = "layerMenuPrepare"]
        fn layer_menu_prepare(self: Pin<&mut WindowTool>, scope: &QString) -> bool;

        /// Anchor the layer surface to the work area's edges in `anchors`
        /// (top 1, bottom 2, left 4, right 8) with these margins.
        #[qinvokable]
        #[cxx_name = "layerPlace"]
        fn layer_place(
            self: Pin<&mut WindowTool>,
            anchors: i32,
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
        );

        /// The layer surface's exclusive zone (-1: placed against the
        /// output's edges, ignoring panels' zones), and its output the
        /// window's own screen (not the compositor's choice). Where
        /// LayerShellQt can't, nothing changes.
        #[qinvokable]
        #[cxx_name = "layerOverlay"]
        fn layer_overlay(self: Pin<&mut WindowTool>);

        /// The window's frame with its alpha (src/native.cpp ost_item_window_alpha): saved to
        /// `path` (a PNG; empty: not saved), and as JSON where its alpha is below 255 and the
        /// window's surface format. Empty on failure. For the overlap scan (OverlapScan.qml).
        #[qinvokable]
        #[cxx_name = "alphaScan"]
        fn alpha_scan(self: Pin<&mut WindowTool>, path: &QString) -> QString;

        /// A pointer move with no button to (`x`, `y`) in the window, logical pixels
        /// (src/native.cpp ost_item_window_hover): the mouse resting there, so hovered states
        /// follow. For the overlap scan's hovered states (OverlapScan.qml). False without a window.
        #[qinvokable]
        #[cxx_name = "hoverAt"]
        fn hover_at(self: Pin<&mut WindowTool>, x: f64, y: f64) -> bool;

        /// A Rectangle's border without making it (src/native.cpp ost_rect_border): JSON
        /// `{"width": w, "color": "#AARRGGBB"}`, empty when the rectangle has no border object (none
        /// set or read, so none drawn). Reading `border` from QML makes one, and Qt then draws the
        /// rectangle black once its colour goes fully transparent (QTBUG-137166). For the overlap scan.
        ///
        /// # Safety
        /// `rect` is null or a live QObject (QML passes an item of the window).
        #[qinvokable]
        #[cxx_name = "rectBorder"]
        unsafe fn rect_border(self: Pin<&mut WindowTool>, rect: *mut QObject) -> QString;
    }

    // QQuickItem takes a QQuickItem parent; QML parents it.
    impl cxx_qt::Constructor<()> for WindowTool {}
}

use core::pin::Pin;
use cxx_qt_lib::{QRectF, QString};

unsafe extern "C" {
    /// Whether `item`'s window is exposed (src/native.cpp).
    fn ost_item_window_exposed(item: *mut core::ffi::c_void) -> bool;
    /// One monitor's work area (src/native.cpp).
    fn ost_item_work_area(
        item: *mut core::ffi::c_void,
        screen_name: *const core::ffi::c_char,
        out: *mut crate::work_area::Rect,
    ) -> bool;
    /// Make `item`'s window a layer-shell surface (src/native.cpp).
    fn ost_item_layer_prepare(
        item: *mut core::ffi::c_void,
        scope: *const core::ffi::c_char,
        layer: i32,
    ) -> bool;
    /// Its layer-shell window: exclusive zone -1, on its QWindow's screen
    /// (src/native.cpp).
    fn ost_item_layer_overlay(item: *mut core::ffi::c_void);
    /// Make `item`'s window the surface of a layer-shell window's menus, on
    /// KWin (src/native.cpp).
    fn ost_item_layer_menu_prepare(
        item: *mut core::ffi::c_void,
        scope: *const core::ffi::c_char,
    ) -> bool;
    /// A pointer move with no button to scene point (x, y) of `item`'s window (src/native.cpp).
    fn ost_item_window_hover(item: *mut core::ffi::c_void, x: f64, y: f64) -> bool;
    /// A Rectangle's existing border's width and ARGB colour; false when it has none (src/native.cpp).
    fn ost_rect_border(obj: *mut core::ffi::c_void, width: *mut f64, argb: *mut u32) -> bool;
    fn ost_item_window_alpha(
        item: *mut core::ffi::c_void,
        path: *const core::ffi::c_char,
        out: *mut core::ffi::c_char,
        cap: usize,
    ) -> usize;
    /// Anchor `item`'s layer-shell window (src/native.cpp).
    fn ost_item_layer_place(
        item: *mut core::ffi::c_void,
        anchors: i32,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    );
}

#[derive(Default)]
pub struct WindowToolRust;

impl cxx_qt::Constructor<()> for qobject::WindowTool {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> WindowToolRust {
        WindowToolRust
    }
}

impl qobject::WindowTool {
    fn item(self: Pin<&mut Self>) -> *mut core::ffi::c_void {
        crate::ffi::item_ptr::<_, qobject::QQuickItem>(self)
    }

    pub fn exposed(self: Pin<&mut Self>) -> bool {
        // SAFETY: `self.item()` is this live WindowTool as its QQuickItem;
        // QML calls this on the GUI thread, and native.cpp only reads its
        // window (null-checked) during the call, keeping no pointer.
        unsafe { ost_item_window_exposed(self.item()) }
    }

    pub fn work_area(self: Pin<&mut Self>, screen_name: &QString) -> QRectF {
        let Ok(name) = std::ffi::CString::new(screen_name.to_string()) else {
            return QRectF::default();
        };
        let mut out = crate::work_area::Rect::default();
        // SAFETY: as in exposed; `name` is NUL-terminated and `out` a live
        // local laid out as native.cpp's OstRect; both outlive the call.
        if !unsafe { ost_item_work_area(self.item(), name.as_ptr(), &mut out) } {
            return QRectF::default();
        }
        QRectF::new(
            f64::from(out.x),
            f64::from(out.y),
            f64::from(out.w),
            f64::from(out.h),
        )
    }

    pub fn layer_prepare(self: Pin<&mut Self>, scope: &QString, layer: i32) -> bool {
        let Ok(scope) = std::ffi::CString::new(scope.to_string()) else {
            return false;
        };
        // SAFETY: as in exposed; `scope` is NUL-terminated and outlives the
        // call (native.cpp copies it into a QString).
        unsafe { ost_item_layer_prepare(self.item(), scope.as_ptr(), layer) }
    }

    pub fn layer_menu_prepare(self: Pin<&mut Self>, scope: &QString) -> bool {
        let Ok(scope) = std::ffi::CString::new(scope.to_string()) else {
            return false;
        };
        // SAFETY: as in layer_prepare.
        unsafe { ost_item_layer_menu_prepare(self.item(), scope.as_ptr()) }
    }

    pub fn layer_place(
        self: Pin<&mut Self>,
        anchors: i32,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    ) {
        // SAFETY: as in exposed.
        unsafe { ost_item_layer_place(self.item(), anchors, left, top, right, bottom) }
    }

    pub fn layer_overlay(self: Pin<&mut Self>) {
        // SAFETY: as in exposed.
        unsafe { ost_item_layer_overlay(self.item()) }
    }

    pub fn hover_at(self: Pin<&mut Self>, x: f64, y: f64) -> bool {
        // SAFETY: as in exposed.
        unsafe { ost_item_window_hover(self.item(), x, y) }
    }

    /// # Safety
    /// `rect` is null or a live QObject.
    pub unsafe fn rect_border(self: Pin<&mut Self>, rect: *mut qobject::QObject) -> QString {
        let (mut width, mut argb) = (0.0f64, 0u32);
        // SAFETY: `rect` per this function's contract (native.cpp only reads it and its children on
        // the GUI thread, where QML calls this); `width` and `argb` are live locals.
        if !unsafe { ost_rect_border(rect as *mut core::ffi::c_void, &mut width, &mut argb) } {
            return QString::default();
        }
        QString::from(format!("{{\"width\":{width},\"color\":\"#{argb:08X}\"}}").as_str())
    }

    pub fn alpha_scan(mut self: Pin<&mut Self>, path: &QString) -> QString {
        let Ok(path) = std::ffi::CString::new(path.to_string()) else {
            return QString::default();
        };
        let mut buf: Vec<u8> = vec![0; 64 * 1024];
        for _ in 0..2 {
            let item = self.as_mut().item();
            // SAFETY: as in exposed; `buf` is writable for its length, and the C++ side writes at
            // most `cap` bytes (the JSON and its terminating zero) or nothing.
            let n = unsafe {
                ost_item_window_alpha(item, path.as_ptr(), buf.as_mut_ptr().cast(), buf.len())
            };
            if n == 0 {
                return QString::default();
            }
            if n < buf.len() {
                return QString::from(String::from_utf8_lossy(&buf[..n]).as_ref());
            }
            buf = vec![0; n + 1];
        }
        QString::default()
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    // native.cpp's rule for the keyboard of OST's layer-shell windows
    // (TASK-1085): the state's bits and the events, as there.
    unsafe extern "C" {
        fn ost_layer_keys_step(state: u32, event: i32) -> u32;
        fn ost_layer_keys_mode(state: u32) -> i32;
        fn ost_layer_keys_press_event(source: i32) -> i32;
    }
    const ENTER: i32 = 0;
    const LEAVE: i32 = 1;
    const ACTIVATED: i32 = 2;
    const DEACTIVATED: i32 = 3;
    const HIDDEN: i32 = 4;
    const TOUCH_OR_PEN: i32 = 5;
    const PRESS_OVER: i32 = 6;
    const MOUSE_PRESS: i32 = 7;
    const COVER_ON: i32 = 8;
    const COVER_OFF: i32 = 9;
    const ON_DEMAND: i32 = 2;
    const NONE: i32 = 0;

    /// The modes after each event, from a window just shown.
    fn modes(events: &[i32]) -> Vec<i32> {
        let mut state = 0;
        events
            .iter()
            .map(|&e| {
                // SAFETY: pure functions of their arguments (native.cpp).
                unsafe {
                    state = ost_layer_keys_step(state, e);
                    ost_layer_keys_mode(state)
                }
            })
            .collect()
    }

    #[test]
    fn a_layer_window_takes_the_keyboard_only_by_the_persons_own_action() {
        // SAFETY: as in modes.
        let shown = unsafe { ost_layer_keys_mode(0) };
        assert_eq!(shown, NONE, "shown without the keyboard");
        assert_eq!(modes(&[ENTER, LEAVE]), [ON_DEMAND, NONE]);
    }

    #[test]
    fn the_pointer_leaving_gives_the_keyboard_back_even_while_it_holds_it() {
        // Hovered (Hyprland and sway give an on-demand layer surface the
        // keyboard on motion) or clicked, then the pointer goes: none at
        // once, so the window that had the keyboard gets it back.
        assert_eq!(
            modes(&[ENTER, ACTIVATED, LEAVE, DEACTIVATED]),
            [ON_DEMAND, ON_DEMAND, NONE, NONE]
        );
        assert_eq!(
            modes(&[TOUCH_OR_PEN, ENTER, ACTIVATED, LEAVE]),
            [ON_DEMAND, ON_DEMAND, ON_DEMAND, NONE]
        );
    }

    #[test]
    fn hidden_under_the_pointer_it_shows_again_without_the_keyboard() {
        // The compact call window: closed by a click in it, the pointer
        // still there, shown again later (prepared only once).
        assert_eq!(
            modes(&[ENTER, ACTIVATED, HIDDEN]),
            [ON_DEMAND, ON_DEMAND, NONE]
        );
        assert_eq!(modes(&[ENTER, HIDDEN]), [ON_DEMAND, NONE]);
    }

    #[test]
    fn focus_lost_while_the_pointer_is_over_it_then_the_pointer_leaves() {
        assert_eq!(
            modes(&[ENTER, ACTIVATED, DEACTIVATED, LEAVE]),
            [ON_DEMAND, ON_DEMAND, ON_DEMAND, NONE]
        );
    }

    #[test]
    fn a_touch_or_pen_press_lets_it_take_the_keyboard() {
        // No pointer comes with them: on-demand until it is active, or
        // for 1 s.
        assert_eq!(
            modes(&[TOUCH_OR_PEN, ACTIVATED, PRESS_OVER]),
            [ON_DEMAND, ON_DEMAND, ON_DEMAND]
        );
        assert_eq!(modes(&[TOUCH_OR_PEN, PRESS_OVER]), [ON_DEMAND, NONE]);
        assert_eq!(
            modes(&[TOUCH_OR_PEN, ACTIVATED, DEACTIVATED]),
            [ON_DEMAND, ON_DEMAND, NONE]
        );
    }

    #[test]
    fn a_mouse_press_after_letting_go_under_the_pointer_asks_again() {
        // Let go with the pointer resting on it (a hidden window shown
        // again, a banner's hold ended): no Enter comes; the person's own
        // click there makes it on-demand again.
        assert_eq!(
            modes(&[ENTER, HIDDEN, MOUSE_PRESS, LEAVE]),
            [ON_DEMAND, NONE, ON_DEMAND, NONE]
        );
    }

    #[test]
    fn a_window_taking_every_click_ignores_the_pointer_until_pressed_in() {
        // Annotate's window over the whole screen: the pointer is over it
        // all the time, so its Enter says nothing (on sway, on-demand under
        // the pointer, it got the keyboard with no click: 13 of 60 letters
        // typed in another window went there). A press in it, a tool or one
        // of its fields in use, lets it take the keyboard, and holding it
        // keeps it; once the keyboard has gone elsewhere, a press is needed
        // again (else the next pointer motion over it would take it back).
        assert_eq!(
            modes(&[COVER_ON, ENTER, MOUSE_PRESS, ACTIVATED, DEACTIVATED]),
            [NONE, NONE, ON_DEMAND, ON_DEMAND, NONE]
        );
        assert_eq!(
            modes(&[COVER_ON, MOUSE_PRESS, ACTIVATED, DEACTIVATED, MOUSE_PRESS]),
            [NONE, ON_DEMAND, ON_DEMAND, NONE, ON_DEMAND]
        );
        assert_eq!(
            modes(&[COVER_ON, ENTER, ACTIVATED, DEACTIVATED]),
            [NONE, NONE, ON_DEMAND, NONE]
        );
        assert_eq!(modes(&[COVER_ON, TOUCH_OR_PEN]), [NONE, ON_DEMAND]);
        // The pointer leaving the screen, or the window hidden: none.
        assert_eq!(
            modes(&[COVER_ON, MOUSE_PRESS, LEAVE, ENTER]),
            [NONE, ON_DEMAND, NONE, NONE]
        );
        assert_eq!(
            modes(&[COVER_ON, MOUSE_PRESS, HIDDEN]),
            [NONE, ON_DEMAND, NONE]
        );
    }

    #[test]
    fn in_click_through_mode_its_toolbar_follows_the_pointer() {
        // Whiteboard's click-through mode: only its toolbar takes the
        // pointer (an input region), so the pointer over it means the
        // toolbar, as for the other layer windows; taking every click
        // again starts with nothing pressed.
        assert_eq!(
            modes(&[COVER_ON, COVER_OFF, ENTER, LEAVE]),
            [NONE, NONE, ON_DEMAND, NONE]
        );
        assert_eq!(
            modes(&[COVER_ON, MOUSE_PRESS, COVER_OFF, LEAVE, COVER_ON, ENTER]),
            [NONE, ON_DEMAND, ON_DEMAND, NONE, NONE, NONE]
        );
    }

    #[test]
    fn only_a_real_mouse_press_counts() {
        // Qt::MouseEventSource: 0 not synthesized; 1 by the system, 2 by
        // Qt (a touch or pen press nobody took), 3 by the application.
        // SAFETY: as in modes.
        let events: Vec<i32> = (0..4)
            .map(|s| unsafe { ost_layer_keys_press_event(s) })
            .collect();
        assert_eq!(events, [MOUSE_PRESS, -1, -1, -1]);
    }

    // native.cpp's rule for the notification banners' keyboard on each
    // compositor (TASK-0802): its compositors, events and modes.
    unsafe extern "C" {
        fn ost_banner_compositor(
            output_order: bool,
            hyprland_global: bool,
            hyprland_instance: *const core::ffi::c_char,
        ) -> i32;
        fn ost_banner_keys_step(state: u32, compositor: i32, event: i32) -> u32;
        fn ost_banner_keys_mode(state: u32, compositor: i32) -> i32;
    }
    const WLROOTS: i32 = 0;
    const KWIN: i32 = 1;
    const HYPRLAND: i32 = 2;
    const EXCLUSIVE: i32 = 1;
    const REPLY_HOVER_ON: i32 = 0;
    const REPLY_HOVER_OFF: i32 = 1;
    const TAKE: i32 = 2;
    const HOLD: i32 = 3;
    const RELEASE: i32 = 4;
    const GOT_KEYS: i32 = 5;
    const LOST_KEYS: i32 = 6;
    const HIDE: i32 = 7;
    const POINTER_LEFT: i32 = 8;
    const OTHER_PRESS: i32 = 9;
    const TAP: i32 = 10;
    const TIMER: i32 = 11;

    fn banner_modes(compositor: i32, events: &[i32]) -> Vec<i32> {
        let mut state = 0;
        events
            .iter()
            .map(|&e| {
                // SAFETY: pure functions of their arguments (native.cpp).
                unsafe {
                    state = ost_banner_keys_step(state, compositor, e);
                    ost_banner_keys_mode(state, compositor)
                }
            })
            .collect()
    }

    #[test]
    fn hyprland_is_told_by_its_globals_and_its_instance() {
        let of = |order, global, instance: Option<&core::ffi::CStr>| {
            let i = instance.map_or(std::ptr::null(), |i| i.as_ptr());
            // SAFETY: a pure function; `i` is null or a C string that lives on.
            unsafe { ost_banner_compositor(order, global, i) }
        };
        assert_eq!(of(true, false, None), KWIN);
        assert_eq!(of(false, true, Some(c"a1b2")), HYPRLAND);
        // Other wlroots compositors offer hyprland_* globals too, and a
        // compositor started inside Hyprland has the instance's name.
        assert_eq!(of(false, true, None), WLROOTS);
        assert_eq!(of(false, true, Some(c"")), WLROOTS);
        assert_eq!(of(false, false, Some(c"a1b2")), WLROOTS);
    }

    #[test]
    fn a_banner_on_kwin_takes_the_keyboard_only_when_asked() {
        // KWin gives it the keyboard as it goes on-demand: never for pointing.
        assert_eq!(
            banner_modes(KWIN, &[REPLY_HOVER_ON, REPLY_HOVER_OFF, POINTER_LEFT, TAP]),
            [NONE, NONE, NONE, NONE]
        );
        // A click in the reply and Ctrl+Alt+T do, and no way to end it
        // leaves it on-demand.
        for take in [TAKE, HOLD] {
            for end in [RELEASE, HIDE, LOST_KEYS] {
                assert_eq!(
                    banner_modes(KWIN, &[take, GOT_KEYS, POINTER_LEFT, end]),
                    [ON_DEMAND, ON_DEMAND, ON_DEMAND, NONE],
                    "{take} {end}"
                );
            }
        }
    }

    #[test]
    fn a_banner_on_hyprland_is_exclusive_for_a_click_only_until_it_has_the_keyboard() {
        // On-demand would take the keyboard at the pointer's next motion.
        assert_eq!(
            banner_modes(HYPRLAND, &[REPLY_HOVER_ON, REPLY_HOVER_OFF, TAP]),
            [NONE, NONE, NONE]
        );
        assert_eq!(
            banner_modes(HYPRLAND, &[REPLY_HOVER_ON, TAKE, GOT_KEYS]),
            [NONE, EXCLUSIVE, ON_DEMAND]
        );
        // The keyboard never comes: 500 ms, then none.
        assert_eq!(
            banner_modes(HYPRLAND, &[TAKE, TIMER, GOT_KEYS]),
            [EXCLUSIVE, NONE, NONE]
        );
        // A second click while it has the keyboard grabs nothing.
        assert_eq!(
            banner_modes(HYPRLAND, &[TAKE, GOT_KEYS, TAKE]),
            [EXCLUSIVE, ON_DEMAND, ON_DEMAND]
        );
        // Every way out ends it, also before the keyboard came. The pointer
        // leaving is one: with input:follow_mouse 2, a click in the program
        // that had the keyboard doesn't take it back from the banner.
        for end in [RELEASE, HIDE, LOST_KEYS, OTHER_PRESS, POINTER_LEFT] {
            assert_eq!(
                banner_modes(HYPRLAND, &[TAKE, GOT_KEYS, end]),
                [EXCLUSIVE, ON_DEMAND, NONE],
                "{end}"
            );
            assert_eq!(
                banner_modes(HYPRLAND, &[TAKE, end]),
                [EXCLUSIVE, NONE],
                "{end}"
            );
        }
    }

    #[test]
    fn a_banner_on_sway_waits_for_a_click_only_under_the_reply() {
        // sway's focus_follows_mouse gives the keyboard to an on-demand
        // surface the pointer is over: the reply only, not the whole banner.
        assert_eq!(banner_modes(WLROOTS, &[POINTER_LEFT]), [NONE]);
        for off in [REPLY_HOVER_OFF, POINTER_LEFT] {
            assert_eq!(
                banner_modes(WLROOTS, &[REPLY_HOVER_ON, GOT_KEYS, off]),
                [ON_DEMAND, ON_DEMAND, NONE],
                "{off}"
            );
        }
        // Clicked, it stays while the reply is written, wherever the pointer
        // goes: a click elsewhere takes the keyboard back.
        assert_eq!(
            banner_modes(
                WLROOTS,
                &[
                    REPLY_HOVER_ON,
                    GOT_KEYS,
                    TAKE,
                    REPLY_HOVER_OFF,
                    POINTER_LEFT,
                    LOST_KEYS
                ]
            ),
            [ON_DEMAND, ON_DEMAND, ON_DEMAND, ON_DEMAND, ON_DEMAND, NONE]
        );
        // A touch or pen press has no pointer over it first: 1 s.
        assert_eq!(banner_modes(WLROOTS, &[TAP, TIMER]), [ON_DEMAND, NONE]);
        assert_eq!(
            banner_modes(WLROOTS, &[TAP, TAKE, TIMER]),
            [ON_DEMAND, ON_DEMAND, ON_DEMAND]
        );
    }

    /// Ctrl+Alt+T's exclusive hold keeps other programs from the keyboard:
    /// every way out ends it, also with the pointer over the reply.
    #[test]
    fn the_shortcuts_hold_ends_with_the_banner() {
        for compositor in [WLROOTS, HYPRLAND] {
            for end in [RELEASE, HIDE, LOST_KEYS, OTHER_PRESS] {
                let modes = banner_modes(compositor, &[HOLD, GOT_KEYS, TIMER, POINTER_LEFT, end]);
                assert_eq!(
                    modes,
                    [EXCLUSIVE, EXCLUSIVE, EXCLUSIVE, EXCLUSIVE, NONE],
                    "{compositor} {end}"
                );
            }
            // Taken by a click first, then held.
            assert_eq!(
                banner_modes(compositor, &[TAKE, GOT_KEYS, HOLD, RELEASE])[2..],
                [EXCLUSIVE, NONE]
            );
            assert_eq!(
                banner_modes(compositor, &[REPLY_HOVER_ON, HOLD, GOT_KEYS, RELEASE])[1..],
                [EXCLUSIVE, EXCLUSIVE, NONE]
            );
        }
    }
}
