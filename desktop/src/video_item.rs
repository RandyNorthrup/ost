//! `VideoFrame`: a QML item that draws the newest decoded frame of a
//! video stream ("remote" for the person you're calling), scaled to fill
//! the item and cropped, as Teams fills its video tiles (or, with `fit`,
//! letterboxed whole, as Teams shows a shared screen). QML calls
//! `refresh()` on a timer; it repaints only when there is a new frame.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtQuick/QQuickPaintedItem>);
        type QQuickPaintedItem;
        include!("cxx-qt-lib/qpainter.h");
        type QPainter = cxx_qt_lib::QPainter;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qrect.h");
        type QRect = cxx_qt_lib::QRect;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickPaintedItem]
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
        unsafe fn paint(self: Pin<&mut VideoFrame>, painter: *mut QPainter);

        /// Repaint if the stream has a new frame.
        #[qinvokable]
        fn refresh(self: Pin<&mut VideoFrame>);
    }

    // QQuickPaintedItem takes a QQuickItem parent, not the QObject one the
    // default constructor passes; construct without one (QML parents it).
    impl cxx_qt::Constructor<()> for VideoFrame {}

    unsafe extern "RustQt" {
        #[inherit]
        fn update(self: Pin<&mut VideoFrame>, rect: &QRect);
        #[inherit]
        fn width(self: &VideoFrame) -> f64;
        #[inherit]
        fn height(self: &VideoFrame) -> f64;
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{ClipOperation, QPainterRenderHint, QRect, QString};
use teams_cli::calling::frames;

unsafe extern "C" {
    /// src/native.cpp: draws `rgba` (`fw` x `fh`, RGBA8888) into the
    /// target rectangle without copying it.
    fn ost_paint_rgba(
        painter: *mut core::ffi::c_void,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        rgba: *const u8,
        fw: i32,
        fh: i32,
    );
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
    /// The frame sequence last drawn.
    shown: u64,
}

impl Default for VideoFrameRust {
    fn default() -> Self {
        Self {
            source: QString::default(),
            has_frame: false,
            frame_width: 0,
            frame_height: 0,
            fit: false,
            radius: 0.0,
            letterbox: true,
            shown: 0,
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
        VideoFrameRust::default()
    }
}

impl qobject::VideoFrame {
    pub fn refresh(mut self: Pin<&mut Self>) {
        let key = self.rust().source.to_string();
        match frames::latest(&key) {
            Some(f) if f.seq != self.rust().shown => {
                self.as_mut().set_has_frame(true);
                self.as_mut().set_frame_width(f.width as i32);
                self.as_mut().set_frame_height(f.height as i32);
                self.as_mut().update(&QRect::default());
            }
            Some(_) => {}
            None if self.rust().has_frame => {
                self.as_mut().rust_mut().shown = 0;
                self.as_mut().set_has_frame(false);
                self.as_mut().update(&QRect::default());
            }
            None => {}
        }
    }

    /// # Safety
    /// Called by Qt with a valid painter for the duration of the call.
    pub unsafe fn paint(mut self: Pin<&mut Self>, painter: *mut cxx_qt_lib::QPainter) {
        let raw = painter as *mut core::ffi::c_void;
        let Some(painter) = (unsafe { painter.as_mut() }) else {
            return;
        };
        let mut painter = unsafe { Pin::new_unchecked(painter) };
        let key = self.rust().source.to_string();
        let Some(f) = frames::latest(&key) else {
            return;
        };
        self.as_mut().rust_mut().shown = f.seq;
        let (w, h) = (self.width(), self.height());
        let (fw, fh) = (f.width as usize, f.height as usize);
        if w <= 0.0 || h <= 0.0 || fw == 0 || fh == 0 || f.rgba.len() < fw * fh * 4 {
            return;
        }
        // Fill and crop (cameras) or fit inside (shared screens).
        let (sx, sy) = (w / f.width as f64, h / f.height as f64);
        let scale = if self.rust().fit {
            sx.min(sy)
        } else {
            sx.max(sy)
        };
        let (dw, dh) = (f.width as f64 * scale, f.height as f64 * scale);
        let target = QRect::new(
            ((w - dw) / 2.0).round() as i32,
            ((h - dh) / 2.0).round() as i32,
            dw.round() as i32,
            dh.round() as i32,
        );
        let radius = self.rust().radius;
        if radius > 0.0 {
            let mut path = cxx_qt_lib::QPainterPath::default();
            path.add_rounded_rect(
                &cxx_qt_lib::QRectF::new(0.0, 0.0, w, h),
                radius,
                radius,
                cxx_qt_lib::SizeMode::AbsoluteSize,
            );
            painter
                .as_mut()
                .set_render_hint(QPainterRenderHint::Antialiasing, true);
            painter
                .as_mut()
                .set_clip_path(&path, ClipOperation::ReplaceClip);
        } else {
            painter.as_mut().set_clip_rect(
                &QRect::new(0, 0, w as i32, h as i32),
                ClipOperation::ReplaceClip,
            );
        }
        // Letterbox bars are near-black, as Teams' presenting stage.
        if self.rust().fit && self.rust().letterbox {
            painter.as_mut().fill_rect(
                &cxx_qt_lib::QRectF::new(0.0, 0.0, w, h),
                &cxx_qt_lib::QColor::from_rgb(0x1f, 0x1f, 0x1f),
            );
        }
        painter
            .as_mut()
            .set_render_hint(QPainterRenderHint::SmoothPixmapTransform, true);
        // Drawn from the frame's own pixels (`f` holds them through the
        // call): no copy of the frame each paint.
        // SAFETY: Qt's painter for this paint; `rgba` holds fw x fh pixels.
        unsafe {
            ost_paint_rgba(
                raw,
                target.x(),
                target.y(),
                target.width(),
                target.height(),
                f.rgba.as_ptr(),
                f.width as i32,
                f.height as i32,
            )
        };
    }
}
