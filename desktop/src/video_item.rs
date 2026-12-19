// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `VideoFrame`: a QML item that draws the newest decoded frame of a
//! video stream ("remote" for the person you're calling), scaled to fill
//! the item and cropped, as Teams fills its video tiles (or, with `fit`,
//! letterboxed whole, as Teams shows a shared screen).
//!
//! It is a scene-graph item: each new frame is uploaded as a texture and
//! drawn by a shader (src/videonode.cpp, shaders/video_frame.*), which
//! scales, crops, letterboxes and rounds the corners on the GPU; nothing
//! is painted on the CPU. Decoded and camera frames are uploaded as their
//! YUV planes and the shader converts their colours; RGBA frames as they
//! are. It redraws when its stream gets a new frame
//! (calling::frames tells it, from the media thread), not on a timer.
//! Qt Quick's software renderer draws the same picture with its own nodes
//! (square corners).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtQuick/QQuickItem>);
        type QQuickItem;
        include!("videonode.h");
        type QSGNode;
        type UpdatePaintNodeData;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickItem]
        #[qproperty(QString, source)]
        #[qproperty(bool, has_frame)]
        #[qproperty(i32, frame_width)]
        #[qproperty(i32, frame_height)]
        #[qproperty(bool, fit)]
        /// Rounded corners (Teams' meeting tiles round theirs by 6).
        #[qproperty(f64, radius)]
        /// With `fit`: fill the bars around the picture (#1F1F1F, as
        /// Teams' 1:1 presenting stage); off, they show what's behind.
        #[qproperty(bool, letterbox)]
        type VideoFrame = super::VideoFrameRust;
    }

    unsafe extern "RustQt" {
        #[cxx_override]
        #[cxx_name = "updatePaintNode"]
        unsafe fn update_paint_node(
            self: Pin<&mut VideoFrame>,
            old: *mut QSGNode,
            data: *mut UpdatePaintNodeData,
        ) -> *mut QSGNode;

        /// Check the stream for a new frame now (it is redrawn on its own
        /// when one comes; this is for callers that want it at once).
        #[qinvokable]
        fn refresh(self: Pin<&mut VideoFrame>);
    }

    // QQuickItem takes a QQuickItem parent, not the QObject one the
    // default constructor passes; construct without one (QML parents it).
    impl cxx_qt::Constructor<()> for VideoFrame {}
    impl cxx_qt::Threading for VideoFrame {}

    unsafe extern "RustQt" {
        #[inherit]
        fn update(self: Pin<&mut VideoFrame>);
        #[inherit]
        #[cxx_name = "isVisible"]
        fn is_visible(self: &VideoFrame) -> bool;
        /// QQuickItem's: it (or an item it is in) was shown or hidden.
        #[inherit]
        #[qsignal]
        #[cxx_name = "visibleChanged"]
        fn visible_changed(self: Pin<&mut VideoFrame>);
        /// QQuickItem's: its size changed (the node follows it).
        #[inherit]
        #[qsignal]
        #[cxx_name = "widthChanged"]
        fn width_changed(self: Pin<&mut VideoFrame>);
        #[inherit]
        #[qsignal]
        #[cxx_name = "heightChanged"]
        fn height_changed(self: Pin<&mut VideoFrame>);
    }
}

use core::pin::Pin;
use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::QString;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Once};
use teams_cli::calling::frames;

unsafe extern "C" {
    /// src/videonode.cpp: update, make or drop the item's node; takes
    /// `frame` (released with ost_video_frame_release).
    fn ost_video_update_node(
        item: *mut core::ffi::c_void,
        old: *mut core::ffi::c_void,
        pixels: *const u8,
        frame: *mut core::ffi::c_void,
        fw: i32,
        fh: i32,
        mode: i32,
        stride: i32,
        rows: i32,
        fresh: bool,
        fit: bool,
        radius: f64,
        letterbox: bool,
    ) -> *mut core::ffi::c_void;
    /// src/videonode.cpp: the item has contents.
    fn ost_video_item_init(item: *mut core::ffi::c_void);
    /// src/videonode.cpp: the item is drawn by the GPU (RHI), which
    /// converts YUV frames.
    fn ost_video_item_rhi(item: *mut core::ffi::c_void) -> bool;
}

/// videonode.cpp lets go of a frame's pixels it was handed (once uploaded).
///
/// # Safety
/// `frame` comes from `Arc::into_raw` in `update_paint_node`, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ost_video_frame_release(frame: *mut core::ffi::c_void) {
    if !frame.is_null() {
        // SAFETY: `frame` is the pointer `Arc::into_raw` gave in
        // update_paint_node, and videonode.cpp hands each one back exactly
        // once, so this takes back the one reference it holds.
        drop(unsafe { Arc::from_raw(frame as *const Vec<u8>) });
    }
}

pub struct VideoFrameRust {
    source: QString,
    has_frame: bool,
    frame_width: i32,
    frame_height: i32,
    /// Letterbox (show it all) instead of fill-and-crop: shared screens.
    fit: bool,
    /// Corner radius to clip to (0: square).
    radius: f64,
    letterbox: bool,
    /// This item in the frame listeners' list.
    id: u64,
    /// The frame sequence last seen, and the last drawn (uploaded), of
    /// `source`; drawn is reset when the source changes.
    seen: u64,
    drawn: Option<u64>,
}

impl Default for VideoFrameRust {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            source: QString::default(),
            has_frame: false,
            frame_width: 0,
            frame_height: 0,
            fit: false,
            radius: 0.0,
            letterbox: true,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            seen: 0,
            drawn: None,
        }
    }
}

impl Drop for VideoFrameRust {
    fn drop(&mut self) {
        unwatch(self.id);
    }
}

/// An item waiting for its stream's frames: a new one queues one
/// `refresh` on the GUI thread (only one at a time per item).
struct Watcher {
    id: u64,
    key: String,
    thread: CxxQtThread<qobject::VideoFrame>,
    queued: Arc<AtomicBool>,
}

fn watchers() -> &'static Mutex<Vec<Watcher>> {
    static W: Mutex<Vec<Watcher>> = Mutex::new(Vec::new());
    &W
}

fn unwatch(id: u64) {
    watchers()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|w| w.id != id);
}

/// calling::frames' listener (on a media thread): wake the items showing
/// `key`. Your camera's preview ("self") goes with the call's other video
/// while that comes at least as often (video_pace, TASK-0867): one window
/// render for the two, not one each.
fn frame_arrived(key: &str) {
    use crate::video_pace::{Act, Pacer};
    static PACER: Mutex<Option<Pacer>> = Mutex::new(None);
    if !crate::video_pace::on() {
        wake(key);
        return;
    }
    let now = now_ms();
    if key == SELF {
        let act = PACER
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert_with(Pacer::default)
            .self_frame(now);
        if let Act::Hold { flush_at, timer } = act {
            if timer {
                let wait = std::time::Duration::from_millis(flush_at.saturating_sub(now));
                crate::backend::runtime().spawn(async move {
                    tokio::time::sleep(wait).await;
                    let late = PACER
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .get_or_insert_with(Pacer::default)
                        .timeout();
                    if late {
                        wake(SELF);
                    }
                });
            }
            return;
        }
        wake(key);
        return;
    }
    let with_self = PACER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Pacer::default)
        .other_frame(now);
    wake(key);
    if with_self {
        wake(SELF);
    }
}

/// Your camera's preview's stream.
const SELF: &str = "self";

/// Milliseconds on a monotonic clock (from its first read).
fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
}

/// Queue a refresh of each item showing `key` (one at a time per item).
fn wake(key: &str) {
    // Queued after the list's lock is let go: queueing takes cxx-qt's own
    // lock on the item, which an item going away holds while it leaves
    // the list.
    let wake: Vec<_> = watchers()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|w| w.key == key && !w.queued.swap(true, Ordering::AcqRel))
        .map(|w| (w.thread.clone(), w.queued.clone()))
        .collect();
    for (thread, queued) in wake {
        let pending = queued.clone();
        if thread
            .queue(move |item| {
                pending.store(false, Ordering::Release);
                item.refresh();
            })
            .is_err()
        {
            queued.store(false, Ordering::Release);
        }
    }
}

impl cxx_qt::Constructor<()> for qobject::VideoFrame {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> VideoFrameRust {
        static LISTEN: Once = Once::new();
        LISTEN.call_once(|| frames::set_listener(frame_arrived));
        VideoFrameRust::default()
    }

    fn initialize(mut self: Pin<&mut Self>, _: ()) {
        let item = crate::ffi::item_ptr::<_, qobject::QQuickItem>(self.as_mut());
        // SAFETY: `item` is this live item as its QQuickItem (GUI thread,
        // during construction); videonode.cpp only sets a flag on it.
        unsafe { ost_video_item_init(item) };
        self.as_mut()
            .on_source_changed(|item| item.watch())
            .release();
        // Geometry and drawing options change the node, not the frame.
        self.as_mut().on_fit_changed(|item| item.update()).release();
        self.as_mut()
            .on_radius_changed(|item| item.update())
            .release();
        self.as_mut()
            .on_letterbox_changed(|item| item.update())
            .release();
        self.as_mut()
            .on_width_changed(|item| item.update())
            .release();
        self.as_mut()
            .on_height_changed(|item| item.update())
            .release();
        // Hidden, it isn't redrawn (each redraw renders the window); shown
        // again, it draws the newest frame.
        self.as_mut()
            .on_visible_changed(|item| {
                if item.is_visible() {
                    item.update();
                }
            })
            .release();
        // (QQuickItem emits these itself; the emitters cxx-qt generates
        // for their declarations are only named, never called.)
        let _ = qobject::VideoFrame::visible_changed;
        let _ = qobject::VideoFrame::width_changed;
        let _ = qobject::VideoFrame::height_changed;
    }
}

impl qobject::VideoFrame {
    /// Listen for `source`'s frames (and show the one it has now).
    fn watch(mut self: Pin<&mut Self>) {
        let id = self.rust().id;
        let key = self.rust().source.to_string();
        unwatch(id);
        if !key.is_empty() {
            let thread = self.qt_thread();
            watchers()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(Watcher {
                    id,
                    key,
                    thread,
                    queued: Arc::new(AtomicBool::new(false)),
                });
        }
        self.as_mut().rust_mut().seen = 0;
        self.as_mut().rust_mut().drawn = None;
        self.refresh();
    }

    pub fn refresh(mut self: Pin<&mut Self>) {
        let key = self.rust().source.to_string();
        let latest = if key.is_empty() {
            None
        } else {
            frames::latest(&key)
        };
        match latest {
            Some(f) if f.seq != self.rust().seen => {
                self.as_mut().rust_mut().seen = f.seq;
                self.as_mut().set_has_frame(true);
                self.as_mut().set_frame_width(f.width as i32);
                self.as_mut().set_frame_height(f.height as i32);
                if self.is_visible() {
                    self.as_mut().update();
                }
            }
            Some(_) => {}
            None if self.rust().has_frame => {
                self.as_mut().rust_mut().seen = 0;
                self.as_mut().rust_mut().drawn = None;
                self.as_mut().set_has_frame(false);
                self.as_mut().update();
            }
            None => {}
        }
    }

    /// # Safety
    /// Called by Qt on the render thread while the GUI thread waits, with
    /// the item's previous node (or null).
    pub unsafe fn update_paint_node(
        mut self: Pin<&mut Self>,
        old: *mut qobject::QSGNode,
        _data: *mut qobject::UpdatePaintNodeData,
    ) -> *mut qobject::QSGNode {
        let item = crate::ffi::item_ptr::<_, qobject::QQuickItem>(self.as_mut());
        // SAFETY: `item` is this live item as its QQuickItem, on the render
        // thread (the contract above); videonode.cpp only reads its window.
        let rhi = unsafe { ost_video_item_rhi(item) };
        let key = self.rust().source.to_string();
        let frame = if key.is_empty() || !self.rust().has_frame {
            None
        } else {
            frames::latest(&key)
        }
        .filter(|f| {
            f.width > 0 && f.height > 0 && f.width <= i32::MAX as u32 && f.height <= i32::MAX as u32
        });
        let (fit, radius, letterbox) = (self.rust().fit, self.rust().radius, self.rust().letterbox);
        let none = (
            core::ptr::null(),
            core::ptr::null_mut(),
            0,
            0,
            0,
            0,
            0,
            false,
        );
        let (pixels, handle, fw, fh, mode, stride, rows, fresh) = match frame {
            Some(f) => {
                let fresh = self.rust().drawn != Some(f.seq);
                #[cfg(feature = "test-harness")]
                if fresh {
                    crate::video_item_test::drawn(&key, &f);
                }
                let (fw, fh) = (f.width as i32, f.height as i32);
                // YUV planes for the GPU to convert; RGBA (converted here,
                // once per frame) for the software renderer.
                let yuv = f
                    .yuv()
                    .filter(|y| rhi && y.planes(f.width, f.height).is_some())
                    .and_then(|y| {
                        let stride = i32::try_from(y.stride).ok()?;
                        let rows = i32::try_from(y.rows(f.height)).ok()?;
                        Some((y.data.clone(), 1 + i32::from(y.alpha), stride, rows))
                    });
                let (data, mode, stride, rows) = match yuv {
                    Some(planes) => planes,
                    None => (f.rgba(), 0, fw.saturating_mul(4), fh),
                };
                if mode == 0 && data.len() < f.width as usize * f.height as usize * 4 {
                    none
                } else {
                    self.as_mut().rust_mut().drawn = Some(f.seq);
                    let pixels = data.as_ptr();
                    let handle = Arc::into_raw(data) as *mut core::ffi::c_void;
                    (pixels, handle, fw, fh, mode, stride, rows, fresh)
                }
            }
            None => none,
        };
        if handle.is_null() {
            self.as_mut().rust_mut().drawn = None;
        }
        // SAFETY: `item` is this live item as its QQuickItem, on the render
        // thread while the GUI thread waits (the contract above); its old
        // node is Qt's to hand over; the frame's pixels stay alive until
        // videonode.cpp releases them (it takes `handle`'s reference).
        unsafe {
            ost_video_update_node(
                item,
                old as *mut core::ffi::c_void,
                pixels,
                handle,
                fw,
                fh,
                mode,
                stride,
                rows,
                fresh,
                fit,
                radius,
                letterbox,
            ) as *mut qobject::QSGNode
        }
    }
}
