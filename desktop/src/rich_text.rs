// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `RichText`: the compose box's formatting, as Teams' formatting bar
//! applies it. A QML item placed inside a TextEdit; it edits that
//! TextEdit's QTextDocument (src/richtext.cpp) and writes it out as clean
//! HTML for `teams_html_with_media`.
//!
//! In received messages it finds inline code's place in the laid-out text,
//! for QML to draw Teams' box behind it (`code_boxes`).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtQuick/QQuickItem>);
        type QQuickItem;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QQuickItem]
        type RichText = super::RichTextRust;
    }

    unsafe extern "RustQt" {
        /// Apply a command to the text from `a` to `b` (bold, italic,
        /// underline, strike, bg/fg/size with a value or "", code, clear,
        /// heading 0-3, indent, outdent, hr, quote, codeblock, lang, reset:
        /// an empty box back to a plain paragraph; imported: HTML Qt just
        /// put in loses the empty line Qt adds after a table).
        #[qinvokable]
        fn apply(self: Pin<&mut RichText>, a: i32, b: i32, op: &QString, arg: &QString);
        /// What applies at `pos`, as JSON.
        #[qinvokable]
        fn state(self: Pin<&mut RichText>, pos: i32) -> QString;
        /// The word Ctrl+B/I/U takes with nothing selected, "a,b", or ""
        /// when the format is for the next text typed (Teams' word rule).
        #[qinvokable]
        #[cxx_name = "caretWord"]
        fn caret_word(self: Pin<&mut RichText>, pos: i32) -> QString;
        /// Teams' Markdown autoformat after a character typed just before
        /// `pos`: JSON {pos, off} (the cursor's place, the inline format
        /// the next text leaves off), or {} when nothing matched.
        #[qinvokable]
        fn autoformat(self: Pin<&mut RichText>, pos: i32) -> QString;
        /// The text as clean HTML.
        #[qinvokable]
        #[cxx_name = "exportHtml"]
        fn export_html(self: Pin<&mut RichText>) -> QString;
        /// Put HTML this item exported back in the (empty) box with every
        /// format it had: quotes, code blocks, tables, lists, headings,
        /// inline code, links, and mentions in `mention_color` (a draft
        /// coming back).
        #[qinvokable]
        #[cxx_name = "importHtml"]
        fn import_html(self: Pin<&mut RichText>, html: &QString, mention_color: &QString);
        /// The quote and code runs, as JSON, for QML to draw behind.
        #[qinvokable]
        fn regions(self: Pin<&mut RichText>) -> QString;
        /// Received inline code (the runs set in `family`): room beside
        /// each run, and its boxes, as JSON {border, dpr, settled, boxes:
        /// [{x, y, w, h, open_start, open_end}]}, for QML to draw behind
        /// the text. Not settled: ask again once the text is laid out anew.
        #[qinvokable]
        #[cxx_name = "codeBoxes"]
        fn code_boxes(self: Pin<&mut RichText>, family: &QString) -> QString;
        /// Chips (Intelligent call delegation's Custom instructions): fill
        /// the box with JSON parts [{text} | {kind, name, mri, tenantId, w,
        /// h}].
        #[qinvokable]
        #[cxx_name = "chipsLoad"]
        fn chips_load(self: Pin<&mut RichText>, parts: &QString);
        /// Put a chip (JSON {kind, name, mri, tenantId, w, h}) in place of
        /// `from`..`to`, a space after it; the position after the space.
        #[qinvokable]
        #[cxx_name = "chipInsert"]
        fn chip_insert(self: Pin<&mut RichText>, from: i32, to: i32, chip: &QString) -> i32;
        /// The text with each chip as Teams' `<route|contact …>` tag.
        #[qinvokable]
        #[cxx_name = "chipsRaw"]
        fn chips_raw(self: Pin<&mut RichText>) -> QString;
        /// Where the chips sit, as JSON [{pos, kind, name, x, base, w, h}].
        #[qinvokable]
        #[cxx_name = "chipBoxes"]
        fn chip_boxes(self: Pin<&mut RichText>) -> QString;
        /// Where a spelling mark's wavy line runs under the text at each
        /// of `positions` (JSON numbers): its centre below the top of the
        /// position's line, as JSON (null where the text isn't laid out).
        #[qinvokable]
        #[cxx_name = "spellingMarkLines"]
        fn spelling_mark_lines(self: Pin<&mut RichText>, positions: &QString) -> QString;
    }

    impl cxx_qt::Constructor<()> for RichText {}
}

use core::pin::Pin;
use cxx_qt_lib::QString;
use std::ffi::{CStr, CString};

/// A string richtext.cpp made for Rust: null, or `malloc`ed, NUL-terminated
/// UTF-8 that only `ost_rich_free` may release. Only the declarations
/// below produce one (its pointer is private to this module), so [`take`]
/// can be safe: it never sees a pointer from anywhere else.
#[repr(transparent)]
struct RichOwned(*mut core::ffi::c_char);

unsafe extern "C" {
    fn ost_rich_apply(
        helper: *mut core::ffi::c_void,
        a: i32,
        b: i32,
        op: *const core::ffi::c_char,
        arg: *const core::ffi::c_char,
    );
    fn ost_rich_state(helper: *mut core::ffi::c_void, pos: i32) -> RichOwned;
    fn ost_rich_caret_word(helper: *mut core::ffi::c_void, pos: i32) -> RichOwned;
    fn ost_rich_autoformat(helper: *mut core::ffi::c_void, pos: i32) -> RichOwned;
    fn ost_rich_export(helper: *mut core::ffi::c_void) -> RichOwned;
    fn ost_rich_regions(helper: *mut core::ffi::c_void) -> RichOwned;
    fn ost_rich_import(
        helper: *mut core::ffi::c_void,
        blocks_json: *const core::ffi::c_char,
        mention_color: *const core::ffi::c_char,
    );
    fn ost_rich_free(s: *mut core::ffi::c_char);
    fn ost_rich_chips_load(helper: *mut core::ffi::c_void, parts: *const core::ffi::c_char);
    fn ost_rich_chip_insert(
        helper: *mut core::ffi::c_void,
        from: i32,
        to: i32,
        chip: *const core::ffi::c_char,
    ) -> i32;
    fn ost_rich_chips_raw(helper: *mut core::ffi::c_void) -> RichOwned;
    fn ost_rich_chip_boxes(helper: *mut core::ffi::c_void) -> RichOwned;
    fn ost_rich_dpr(helper: *mut core::ffi::c_void) -> f64;
    fn ost_rich_line_ascents(
        helper: *mut core::ffi::c_void,
        positions: *const core::ffi::c_char,
    ) -> RichOwned;
    fn ost_rich_code_runs(
        helper: *mut core::ffi::c_void,
        family: *const core::ffi::c_char,
        room: f64,
    ) -> RichOwned;
}

#[derive(Default)]
pub struct RichTextRust;

impl cxx_qt::Constructor<()> for qobject::RichText {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> RichTextRust {
        RichTextRust
    }
}

/// A C string from richtext.cpp, copied and freed (once: `p` is moved in).
fn take(p: RichOwned) -> QString {
    let p = p.0;
    if p.is_null() {
        return QString::default();
    }
    // SAFETY: a RichOwned is null (checked) or a NUL-terminated string
    // richtext.cpp allocated for us, alive until freed below.
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    // SAFETY: freed once, with richtext.cpp's own free, and not used after
    // (`s` is a copy).
    unsafe { ost_rich_free(p) };
    QString::from(s.as_str())
}

impl qobject::RichText {
    /// This item for richtext.cpp, which uses it only during the call that
    /// passes it (as the QQuickItem it is, on the GUI thread QML calls
    /// from) and keeps no pointer to it.
    fn this(self: Pin<&mut Self>) -> *mut core::ffi::c_void {
        crate::ffi::item_ptr::<_, qobject::QQuickItem>(self)
    }

    pub fn apply(self: Pin<&mut Self>, a: i32, b: i32, op: &QString, arg: &QString) {
        let (Ok(op), Ok(arg)) = (CString::new(op.to_string()), CString::new(arg.to_string()))
        else {
            return;
        };
        let me = self.this();
        // SAFETY: `me` is this live item; the strings outlive the call.
        unsafe { ost_rich_apply(me, a, b, op.as_ptr(), arg.as_ptr()) };
    }

    pub fn state(self: Pin<&mut Self>, pos: i32) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_state(me, pos) })
    }

    pub fn caret_word(self: Pin<&mut Self>, pos: i32) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_caret_word(me, pos) })
    }

    pub fn autoformat(self: Pin<&mut Self>, pos: i32) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_autoformat(me, pos) })
    }

    pub fn regions(self: Pin<&mut Self>) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_regions(me) })
    }

    pub fn code_boxes(self: Pin<&mut Self>, family: &QString) -> QString {
        let Ok(family) = CString::new(family.to_string()) else {
            return QString::default();
        };
        let me = self.this();
        // SAFETY: `me` is this live item.
        let dpr = unsafe { ost_rich_dpr(me) };
        let border = code_border(dpr);
        // SAFETY: `me` is this live item; `family` outlives the call.
        let runs = take(unsafe { ost_rich_code_runs(me, family.as_ptr(), code_room(border)) });
        QString::from(code_boxes_json(&runs.to_string(), dpr).as_str())
    }

    pub fn chips_load(self: Pin<&mut Self>, parts: &QString) {
        let Ok(parts) = CString::new(parts.to_string()) else {
            return;
        };
        let me = self.this();
        // SAFETY: `me` is this live item; `parts` outlives the call.
        unsafe { ost_rich_chips_load(me, parts.as_ptr()) };
    }

    pub fn chip_insert(self: Pin<&mut Self>, from: i32, to: i32, chip: &QString) -> i32 {
        let Ok(chip) = CString::new(chip.to_string()) else {
            return -1;
        };
        let me = self.this();
        // SAFETY: `me` is this live item; `chip` outlives the call.
        unsafe { ost_rich_chip_insert(me, from, to, chip.as_ptr()) }
    }

    pub fn chips_raw(self: Pin<&mut Self>) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_chips_raw(me) })
    }

    pub fn chip_boxes(self: Pin<&mut Self>) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_chip_boxes(me) })
    }

    pub fn spelling_mark_lines(self: Pin<&mut Self>, positions: &QString) -> QString {
        let Ok(positions) = CString::new(positions.to_string()) else {
            return QString::from("[]");
        };
        let me = self.this();
        // SAFETY: `me` is this live item.
        let dpr = unsafe { ost_rich_dpr(me) };
        // SAFETY: `me` is this live item; `positions` outlives the call.
        let ascents = take(unsafe { ost_rich_line_ascents(me, positions.as_ptr()) });
        let lines: Vec<serde_json::Value> =
            serde_json::from_str::<Vec<Option<f64>>>(&ascents.to_string())
                .unwrap_or_default()
                .into_iter()
                .map(|a| {
                    a.map_or(serde_json::Value::Null, |a| {
                        serde_json::json!(spelling_mark_centre(a, dpr))
                    })
                })
                .collect();
        QString::from(serde_json::Value::Array(lines).to_string().as_str())
    }

    pub fn export_html(self: Pin<&mut Self>) -> QString {
        let me = self.this();
        // SAFETY: `me` is this live item.
        take(unsafe { ost_rich_export(me) })
    }

    pub fn import_html(self: Pin<&mut Self>, html: &QString, mention_color: &QString) {
        // The blocks are read here (teams-cli's compose_blocks); richtext.cpp
        // builds them into the document.
        let blocks = teams_cli::api::compose_blocks::compose_blocks_json(&html.to_string());
        let (Ok(blocks), Ok(color)) = (
            CString::new(blocks),
            CString::new(mention_color.to_string()),
        ) else {
            return;
        };
        let me = self.this();
        // SAFETY: `me` is this live item; the strings outlive the call.
        unsafe { ost_rich_import(me, blocks.as_ptr(), color.as_ptr()) };
    }
}

// Teams' inline code as received ("OST TEST 70", measured on winpc): a box
// with padding 4, a 0.67 border and margin 0 2 around the glyphs. Chromium
// draws it 4.67 out from the glyphs' content area (the font's ascent and
// descent, in whole device pixels) and leaves the margin outside it; a
// box broken over lines is open where the line breaks (box-decoration-break
// slice), one box per line.
const CODE_PADDING: f64 = 4.0;
const CODE_MARGIN: f64 = 2.0;
const CODE_BORDER: f64 = 0.67;

/// The border as Chromium draws it: whole device pixels, at least one.
fn code_border(dpr: f64) -> f64 {
    let dpr = if dpr > 0.0 { dpr } else { 1.0 };
    (CODE_BORDER * dpr + 1e-6).floor().max(1.0) / dpr
}

/// The room beside a run: margin, border and padding.
fn code_room(border: f64) -> f64 {
    CODE_MARGIN + border + CODE_PADDING
}

/// One line's piece of a run (richtext.cpp's `ost_rich_code_runs`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct CodeRun {
    /// Where the glyphs start.
    x0: f64,
    /// Where the room after the run ends (or, broken, its last glyph).
    x1: f64,
    base: f64,
    ascent: f64,
    descent: f64,
    open_start: bool,
    open_end: bool,
}

/// The box (x, y, w, h) around a run's piece, its edges on device pixels.
fn code_box(r: &CodeRun, dpr: f64) -> (f64, f64, f64, f64) {
    let dpr = if dpr > 0.0 { dpr } else { 1.0 };
    let snap = |v: f64| (v * dpr).round() / dpr;
    let out = CODE_PADDING + code_border(dpr);
    let left = if r.open_start { r.x0 } else { r.x0 - out };
    let right = if r.open_end { r.x1 } else { r.x1 - CODE_MARGIN };
    let top = r.base - snap(r.ascent) - out;
    let bottom = r.base + snap(r.descent) + out;
    let (l, t) = (snap(left), snap(top));
    (l, t, snap(right) - l, snap(bottom) - t)
}

fn code_boxes_json(runs: &str, dpr: f64) -> String {
    let all: serde_json::Value = serde_json::from_str(runs).unwrap_or_default();
    let settled = all
        .get("settled")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    let runs = all
        .get("runs")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let num = |v: &serde_json::Value, k: &str| {
        v.get(k).and_then(serde_json::Value::as_f64).unwrap_or(0.0)
    };
    let flag = |v: &serde_json::Value, k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    };
    let boxes: Vec<serde_json::Value> = runs
        .iter()
        .map(|v| {
            let r = CodeRun {
                x0: num(v, "x0"),
                x1: num(v, "x1"),
                base: num(v, "base"),
                ascent: num(v, "ascent"),
                descent: num(v, "descent"),
                open_start: flag(v, "open_start"),
                open_end: flag(v, "open_end"),
            };
            let (x, y, w, h) = code_box(&r, dpr);
            serde_json::json!({ "x": x, "y": y, "w": w, "h": h, "open_start": r.open_start, "open_end": r.open_end })
        })
        .collect();
    serde_json::json!({ "border": code_border(dpr), "boxes": boxes, "dpr": dpr, "settled": settled }).to_string()
}

/// Where Chromium draws a spelling mark (Windows: a wavy line 1 px thick at
/// the page's zoom, which includes the display scale): the underline sits
/// a gap of max(1, ceil(thickness / 2)) device pixels below the baseline,
/// and the wave's centre thickness + 1 device pixels below that (blink's
/// text_decoration_offset.cc and text_decoration_info.cc). It follows the
/// baseline alone, so a line an inline picture makes taller leaves it
/// where it is (Outlook's event body in Teams on winpc, 2026-11-24: 2.33
/// below the baseline at 150 %). `base`: the baseline below the line's
/// top; the result too, in logical pixels.
fn spelling_mark_centre(base: f64, dpr: f64) -> f64 {
    let dpr = if dpr > 0.0 { dpr } else { 1.0 };
    let thickness = dpr;
    let gap = (thickness / 2.0).ceil().max(1.0);
    base + (gap + thickness + 1.0) / dpr
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "rich_text_edit_format_tests.rs"]
mod edit_format;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "rich_text_edit_table_tests.rs"]
mod edit_table;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    unsafe extern "C" {
        fn ost_rich_blocks_to_html(blocks_json: *const core::ffi::c_char) -> RichOwned;
        fn ost_rich_test_apply(
            text: *const core::ffi::c_char,
            a: i32,
            b: i32,
            op: *const core::ffi::c_char,
            arg: *const core::ffi::c_char,
        ) -> RichOwned;
        fn ost_rich_test_autoformat(text: *const core::ffi::c_char, pos: i32) -> RichOwned;
        fn ost_rich_test_edit_html(html: *const core::ffi::c_char, undone: bool) -> RichOwned;
        fn ost_rich_test_prepend_html(html: *const core::ffi::c_char) -> RichOwned;
        fn ost_rich_test_edit_steps(
            html: *const core::ffi::c_char,
            steps: *const core::ffi::c_char,
        ) -> RichOwned;
    }

    /// Teams' own list shapes (TASK-1171), each the same structure out of
    /// every way a message leaves the box: an edit (Qt's import, then the
    /// export), the send (the export through teams_html_with_media), and a
    /// draft kept and brought back (compose_blocks, then the importer).
    const NESTED: &[&str] = &[
        "<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>",
        "<ol><li>one<ol><li>two</li></ol></li><li>three</li></ol>",
        "<ol><li>one<ul><li>dot</li></ul></li><li>two</li></ol>",
        "<ul><li>a<ul><li>b<ul><li>c</li></ul></li></ul></li><li>d</li></ul>",
        // (A bulleted list in a numbered one, three levels.)
        "<ol><li>one<ul><li>dot<ol><li>deep</li><li>deeper</li></ol></li></ul></li><li>two</li></ol>",
        "<ol start=\"3\"><li>three</li><li>four</li></ol>",
        "<ol start=\"0\"><li>zero</li><li>one</li></ol>",
        "<ul><li>a<ul><li>b</li></ul></li></ul><p>between</p><ol><li>one</li></ol>",
        // (Text around it: a table at the very start or end gets an empty
        // paragraph beside it, as the box always has.)
        "<p>a</p><table><tbody><tr><td><ul><li>x<ul><li>y</li></ul></li></ul></td></tr></tbody></table><p>b</p>",
    ];

    fn edit_html(html: &str) -> String {
        let h = CString::new(html).unwrap();
        // SAFETY: a NUL-terminated string; the result is freed by `take`.
        take(unsafe { ost_rich_test_edit_html(h.as_ptr(), false) }).to_string()
    }

    /// The same after one undo, which must empty the box, and a redo.
    fn edit_html_undone(html: &str) -> String {
        let h = CString::new(html).unwrap();
        // SAFETY: a NUL-terminated string; the result is freed by `take`.
        take(unsafe { ost_rich_test_edit_html(h.as_ptr(), true) }).to_string()
    }

    /// List items moved one by one (TASK-1173): the message, the steps (see
    /// ost_rich_test_edit_steps), then what goes out, the caret's item's
    /// depth and whether it can be nested under the one before it.
    const ITEM_MOVES: &[(&str, &str, &str, i64, bool)] = &[
        // In: that item alone, under the one before it.
        (
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            "at:b;indent",
            "<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>",
            2,
            false,
        ),
        // (It joins the items already nested there, and takes their kind.)
        (
            "<ul><li>a<ul><li>b</li></ul></li><li>c</li><li>d</li></ul>",
            "at:c;indent",
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d</li></ul>",
            2,
            true,
        ),
        (
            "<ul><li>a<ol><li>b</li></ol></li><li>c</li></ul>",
            "at:c;indent",
            "<ul><li>a<ol><li>b</li><li>c</li></ol></li></ul>",
            2,
            true,
        ),
        // (What is nested under it goes along.)
        (
            "<ol><li>a</li><li>b<ol><li>c</li></ol></li><li>d</li></ol>",
            "at:b;indent",
            "<ol><li>a<ol><li>b<ol><li>c</li></ol></li></ol></li><li>d</li></ol>",
            2,
            false,
        ),
        // A first item has nothing to go under.
        (
            "<ul><li>a</li><li>b</li></ul>",
            "at:a;indent",
            "<ul><li>a</li><li>b</li></ul>",
            1,
            false,
        ),
        (
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li></ul>",
            "at:b;indent",
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li></ul>",
            2,
            false,
        ),
        // Out: back a level; what followed it there is nested under it.
        (
            "<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>",
            "at:b;outdent",
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            1,
            true,
        ),
        (
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d</li></ul>",
            "at:b;outdent",
            "<ul><li>a</li><li>b<ul><li>c</li></ul></li><li>d</li></ul>",
            1,
            true,
        ),
        // Out of the top level: a paragraph, the others stay a list.
        (
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            "at:b;outdent",
            "<ul><li>a</li></ul><p>b</p><ul><li>c</li></ul>",
            0,
            false,
        ),
        // (They are a list of their own, numbered from 1.)
        (
            "<ol><li>a</li><li>b</li><li>c</li></ol>",
            "at:b;outdent",
            "<ol><li>a</li></ol><p>b</p><ol><li>c</li></ol>",
            0,
            false,
        ),
        (
            "<ol start=\"3\"><li>a</li><li>b</li></ol>",
            "at:b;outdent",
            "<ol start=\"3\"><li>a</li></ol><p>b</p>",
            0,
            false,
        ),
        (
            "<ul><li>a<ul><li>b</li></ul></li></ul>",
            "at:a;outdent",
            "<p>a</p><ul><li>b</li></ul>",
            0,
            false,
        ),
        // A list that goes along whole keeps its start, in, out and there and back.
        (
            "<ul><li>a</li><li>b<ol start=\"3\"><li>c</li><li>d</li></ol></li></ul>",
            "at:b;indent",
            "<ul><li>a<ul><li>b<ol start=\"3\"><li>c</li><li>d</li></ol></li></ul></li></ul>",
            2,
            false,
        ),
        (
            "<ul><li>a<ul><li>b<ol start=\"3\"><li>c</li><li>d</li></ol></li></ul></li></ul>",
            "at:b;outdent",
            "<ul><li>a</li><li>b<ol start=\"3\"><li>c</li><li>d</li></ol></li></ul>",
            1,
            true,
        ),
        (
            "<ul><li>a<ol start=\"0\"><li>b</li></ol></li></ul>",
            "at:a;outdent",
            "<p>a</p><ol start=\"0\"><li>b</li></ol>",
            0,
            false,
        ),
        (
            "<ol><li>a</li><li>b<ol start=\"3\"><li>c</li></ol></li></ol>",
            "at:b;indent;outdent",
            "<ol><li>a</li><li>b<ol start=\"3\"><li>c</li></ol></li></ol>",
            1,
            true,
        ),
        // Lists side by side under it stay as they are: neither joins the other.
        (
            "<ul><li>a</li><li>b<ul><li>c</li></ul><ol start=\"3\"><li>d</li></ol></li></ul>",
            "at:b;indent",
            "<ul><li>a<ul><li>b<ul><li>c</li></ul><ol start=\"3\"><li>d</li></ol></li></ul></li></ul>",
            2,
            false,
        ),
        (
            "<ul><li>a<ul><li>b<ul><li>c</li></ul><ol start=\"3\"><li>d</li></ol></li></ul></li></ul>",
            "at:b;outdent",
            "<ul><li>a</li><li>b<ul><li>c</li></ul><ol start=\"3\"><li>d</li></ol></li></ul>",
            1,
            true,
        ),
        (
            "<ul><li>a</li><li>b<ol><li>c</li></ol><ol start=\"5\"><li>d</li></ol></li></ul>",
            "at:b;indent",
            "<ul><li>a<ul><li>b<ol><li>c</li></ol><ol start=\"5\"><li>d</li></ol></li></ul></li></ul>",
            2,
            false,
        ),
        (
            "<ul><li>a<ul><li>b<ol><li>c</li></ol><ol start=\"5\"><li>d</li></ol></li></ul></li></ul>",
            "at:b;outdent",
            "<ul><li>a</li><li>b<ol><li>c</li></ol><ol start=\"5\"><li>d</li></ol></li></ul>",
            1,
            true,
        ),
        // (Nor does a list after the moved item, unless the move cut it in two.)
        (
            "<ul><li>a<ol><li>b<ol><li>c</li></ol></li></ol><ol start=\"5\"><li>d</li></ol></li></ul>",
            "at:b;outdent",
            "<ul><li>a</li><li>b<ol><li>c</li></ol><ol start=\"5\"><li>d</li></ol></li></ul>",
            1,
            true,
        ),
        (
            "<ol><li>a<ol><li>b<ol><li>c</li></ol></li><li>d</li></ol></li></ol>",
            "at:b;outdent",
            "<ol><li>a</li><li>b<ol><li>c</li><li>d</li></ol></li></ol>",
            1,
            true,
        ),
        // One that is split: the part that goes counts from 1, the rest goes on.
        (
            "<ol start=\"3\"><li>a</li><li>b</li><li>c</li></ol>",
            "at:b;indent",
            "<ol start=\"3\"><li>a<ol><li>b</li></ol></li><li>c</li></ol>",
            2,
            false,
        ),
        (
            "<ol start=\"3\"><li>a</li><li>b</li><li>c</li></ol>",
            "at:b;outdent",
            "<ol start=\"3\"><li>a</li></ol><p>b</p><ol><li>c</li></ol>",
            0,
            false,
        ),
        // Several marked ones together.
        (
            "<ul><li>a</li><li>b</li><li>c</li><li>d</li></ul>",
            "at:b;to:c;indent",
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li><li>d</li></ul>",
            2,
            true,
        ),
        // (Each joins the list there; what is under one of them stays its own.)
        (
            "<ul><li>a<ol><li>b</li></ol></li><li>c<ul><li>d</li></ul></li><li>e</li></ul>",
            "at:c;to:e;indent",
            "<ul><li>a<ol><li>b</li><li>c<ul><li>d</li></ul></li><li>e</li></ol></li></ul>",
            2,
            true,
        ),
        // (From a first item on: nothing to go under, nothing moves.)
        (
            "<ul><li>a</li><li>b</li></ul>",
            "at:a;to:b;indent",
            "<ul><li>a</li><li>b</li></ul>",
            1,
            true,
        ),
        // (Text before the list keeps its own margin.)
        (
            "<p>x</p><ul><li>a</li><li>b</li></ul>",
            "at:x;to:b;outdent",
            "<p>x</p><p>a</p><p>b</p>",
            0,
            false,
        ),
        // In and out again, and one step to take back.
        (
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            "at:b;indent;outdent",
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            1,
            true,
        ),
        (
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            "at:b;indent;undo",
            "<ul><li>a</li><li>b</li><li>c</li></ul>",
            1,
            true,
        ),
        (
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li></ul>",
            "at:b;outdent;undo",
            "<ul><li>a<ul><li>b</li><li>c</li></ul></li></ul>",
            2,
            false,
        ),
        // Typing goes on in the item, and Enter makes the next one there.
        (
            "<ul><li>a</li><li>b</li></ul>",
            "at:b;indent;type:!;enter;type:c",
            "<ul><li>a<ul><li>b!</li><li>c</li></ul></li></ul>",
            2,
            true,
        ),
        // A table's cells keep to themselves.
        (
            "<p>x</p><table><tbody><tr><td><ul><li>a</li><li>b</li></ul></td><td><ul><li>c</li><li>d</li></ul></td></tr></tbody></table><p>y</p>",
            "at:c;indent;at:b;indent",
            "<p>x</p><table><tbody><tr><td><ul><li>a<ul><li>b</li></ul></li></ul></td><td><ul><li>c</li><li>d</li></ul></td></tr></tbody></table><p>y</p>",
            2,
            false,
        ),
    ];

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    fn list_items_move_one_by_one() {
        let mut wrong = Vec::new();
        for &(html, steps, want, depth, prev) in ITEM_MOVES {
            let (h, st) = (CString::new(html).unwrap(), CString::new(steps).unwrap());
            // SAFETY: NUL-terminated strings; the result is freed by `take`.
            let out = take(unsafe { ost_rich_test_edit_steps(h.as_ptr(), st.as_ptr()) });
            let v: serde_json::Value = serde_json::from_str(&out.to_string()).unwrap();
            if v["html"] != want || v["depth"] != depth || v["prev"] != prev {
                wrong.push(format!("{html}\n   {steps}\n   -> {v}\n   not {want}"));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// `html` put in the box as an edit does (Qt's import, then RichText's
    /// "imported"), then `steps` done (see ost_rich_test_edit_steps):
    /// (the message's HTML, whether the box is empty).
    pub(super) fn edit_steps(html: &str, steps: &str) -> (String, bool) {
        let (h, st) = (CString::new(html).unwrap(), CString::new(steps).unwrap());
        // SAFETY: NUL-terminated strings; the result is freed by `take`.
        let out = take(unsafe { ost_rich_test_edit_steps(h.as_ptr(), st.as_ptr()) });
        let v: serde_json::Value = serde_json::from_str(&out.to_string()).unwrap();
        (
            v["html"].as_str().unwrap().to_owned(),
            v["empty"].as_bool().unwrap(),
        )
    }

    fn draft_html(html: &str) -> String {
        blocks_to_html(&teams_cli::api::compose_blocks::compose_blocks_json(html))
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    fn nested_lists_keep_their_structure_every_way_out() {
        let mut wrong = Vec::new();
        for shape in NESTED {
            let edited = edit_html(shape);
            let sent = teams_cli::api::messages::teams_html_with_media(&edited, &[]).0;
            let drafted = draft_html(&edited);
            for (way, got) in [("edit", &edited), ("send", &sent), ("draft", &drafted)] {
                if got != shape {
                    wrong.push(format!("{way}: {shape}\n   -> {got}"));
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// Messages with a table (TASK-1180), `T` standing for one: as they
    /// come, and as they go out of the box, the first time and every time
    /// after. An empty line is the writer's or Teams' own and stays; Qt's
    /// own empty block after a table goes, but where the box has to have
    /// one (a table first or last, or two in a row), as Teams' has.
    const TABLES: &[(&str, &str)] = &[
        // Alone, as Teams sends it; bare; between two paragraphs.
        ("<p>&nbsp;</p>T<p>&nbsp;</p>", "<p>&nbsp;</p>T<p>&nbsp;</p>"),
        ("T", "<p>&nbsp;</p>T<p>&nbsp;</p>"),
        ("<p>a</p>T<p>b</p>", "<p>a</p>T<p>b</p>"),
        // First, and last.
        ("T<p>b</p>", "<p>&nbsp;</p>T<p>b</p>"),
        ("<p>a</p>T", "<p>a</p>T<p>&nbsp;</p>"),
        // Empty lines typed on purpose: one, and two.
        (
            "<p>a</p>T<p>&nbsp;</p><p>b</p>",
            "<p>a</p>T<p>&nbsp;</p><p>b</p>",
        ),
        (
            "<p>a</p>T<p>&nbsp;</p><p>&nbsp;</p><p>b</p>",
            "<p>a</p>T<p>&nbsp;</p><p>&nbsp;</p><p>b</p>",
        ),
        // Two in a row, with and without the line between them.
        (
            "<p>a</p>T<p>&nbsp;</p>T<p>b</p>",
            "<p>a</p>T<p>&nbsp;</p>T<p>b</p>",
        ),
        ("<p>a</p>TT<p>b</p>", "<p>a</p>T<p>&nbsp;</p>T<p>b</p>"),
        // Beside lists and before a heading: what follows keeps its kind.
        (
            "<ul><li>a</li></ul>T<ol><li>b</li><li>c</li></ol>",
            "<ul><li>a</li></ul>T<ol><li>b</li><li>c</li></ol>",
        ),
        ("<p>a</p>T<h2>b</h2>", "<p>a</p>T<h2>b</h2>"),
        // In a quote, and between two.
        (
            "<blockquote><p>q</p>T<p>r</p></blockquote><p>b</p>",
            "<p>q</p>T<p>r</p><p>b</p>",
        ),
        (
            "<blockquote><p>q</p></blockquote>T<blockquote><p>r</p></blockquote>",
            "<p>q</p>T<p>r</p>",
        ),
        // With a picture.
        (
            "<p>a</p><table><tbody><tr><td><p><img src=\"ost-image:1\" width=\"20\" height=\"10\"></p></td></tr></tbody></table><p>b</p>",
            "<p>a</p><table><tbody><tr><td><p><img src=\"ost-image:1\" width=\"20\" height=\"10\"></p></td></tr></tbody></table><p>b</p>",
        ),
        // Two paragraphs in a cell, one of them empty, and a list in one.
        (
            "<p>a</p><table><tbody><tr><td><p>x</p><p>&nbsp;</p><p>y</p></td><td><ul><li>l</li></ul></td></tr></tbody></table><p>b</p>",
            "<p>a</p><table><tbody><tr><td><p>x</p><p>&nbsp;</p><p>y</p></td><td><ul><li>l</li></ul></td></tr></tbody></table><p>b</p>",
        ),
    ];

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    /// A message given back in front of what was typed (prependHtml with
    /// Qt's HTML) loses its tables' extra lines, and only those: the typed
    /// text after it keeps its own empty line after its own table, however
    /// many lines went before it.
    fn a_message_put_in_front_leaves_the_typed_text_alone() {
        const T: &str = "<table><tbody><tr><td><p>x</p></td></tr></tbody></table>";
        const OWN: &str = "T<p>&nbsp;</p><p>mine</p>";
        let mut wrong = Vec::new();
        for gaps in [1, 2, 6] {
            let given: String = (0..gaps)
                .map(|i| format!("<p>p{i}</p>T"))
                .collect::<String>()
                + "<p>end</p>";
            let h = CString::new(given.replace('T', T)).unwrap();
            // SAFETY: a NUL-terminated string; the result is freed by `take`.
            let got = take(unsafe { ost_rich_test_prepend_html(h.as_ptr()) })
                .to_string()
                .replace(T, "T");
            let kept = got.ends_with(OWN);
            // (The empty paragraph Qt keeps before a table at the start of
            // what was typed may stay between the two.)
            let given_part = got.strip_suffix(OWN).unwrap_or(&got);
            let given_part = given_part
                .strip_suffix("<p>&nbsp;</p>")
                .unwrap_or(given_part);
            if !kept || given_part.contains("<p>&nbsp;</p>") {
                wrong.push(format!("{gaps} given tables: {got}"));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    /// A message of yours with blank lines, edited in the box and saved:
    /// each blank line comes back and goes out again, however often it is
    /// edited; a table keeps its one empty line after it (TASK-1180) and a
    /// picture its two from the send, nothing more (TASK-1239).
    fn blank_lines_come_back_from_every_edit() {
        use teams_cli::api::messages::{ComposeMedia, message_view, teams_html_with_media};
        const T: &str = "<table><tbody><tr><td><p>x</p></td></tr></tbody></table>";
        let picture = ComposeMedia {
            src: "ost-image:0-wus-d1-abc".into(),
            kind: "image".into(),
            id: "0-wus-d1-abc".into(),
            title: "Sticker image, hi".into(),
            url: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo".into(),
            width: 240,
            height: 180,
            ..Default::default()
        };
        let pic = "<p><img src=\"ost-image:0-wus-d1-abc\" width=\"240\" height=\"180\"></p>";
        // As typed in the box.
        let shapes = [
            "<p>alpha</p><p>&nbsp;</p><p>beta</p>".to_string(),
            "<p>alpha</p><p>&nbsp;</p><p>&nbsp;</p><p>beta</p>".to_string(),
            "<p>&nbsp;</p><p>alpha</p><p>&nbsp;</p>".to_string(),
            "<ul><li>alpha</li></ul><p>&nbsp;</p><p>beta</p>".to_string(),
            format!("<p>alpha</p>{T}<p>&nbsp;</p><p>beta</p>"),
            format!("<p>&nbsp;</p>{T}<p>&nbsp;</p>"),
            format!("<p>alpha</p><p>&nbsp;</p>{T}<p>beta</p>"),
            format!("<p>alpha</p><p>&nbsp;</p>{pic}<p>beta</p>"),
        ];
        let mut wrong = Vec::new();
        for typed in &shapes {
            let media = if typed.contains("<img") {
                vec![picture.clone()]
            } else {
                Vec::new()
            };
            let first = teams_html_with_media(typed, &media).0;
            let mut sent = first.clone();
            for round in 1..=3 {
                let m = serde_json::json!({"id": "1797900000081", "messagetype": "RichText/Html", "content": sent, "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me"});
                let v = message_view(&m, "8:orgid:me", "Me").expect("a message");
                let boxed = edit_html(&v.edit_html);
                sent = teams_html_with_media(&boxed, &v.edit_media).0;
                if sent != first {
                    wrong.push(format!(
                        "round {round}: {typed}\n   box: {boxed}\n   sent: {sent}\n   first: {first}"
                    ));
                    break;
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    fn a_table_gains_no_empty_line_however_often_it_is_edited() {
        const T: &str = "<table><tbody><tr><td><p>x</p></td></tr></tbody></table>";
        let mut wrong = Vec::new();
        for (shape, want) in TABLES {
            let want = want.replace('T', T);
            let mut sent = shape.replace('T', T);
            let (mut undone, mut drafted) = (sent.clone(), sent.clone());
            for round in 1..=3 {
                sent = edit_html(&sent);
                // (The send swaps each picture for its media, not here.)
                if !shape.contains("<img") {
                    sent = teams_cli::api::messages::teams_html_with_media(&sent, &[]).0;
                }
                undone = edit_html_undone(&undone);
                drafted = draft_html(&drafted);
                for (way, got) in [("sent", &sent), ("undone", &undone), ("draft", &drafted)] {
                    // (An edit's heading comes back in bold, and the
                    // quotes are a_quote_stays_a_quote_however_often_it_is_edited's:
                    // only the lines and their kind count here.)
                    let got = ["<blockquote>", "</blockquote>", "<b>", "</b>"]
                        .iter()
                        .fold(got.clone(), |g, tag| g.replace(tag, ""));
                    if got != want {
                        wrong.push(format!("{way}, round {round}: {shape}\n   -> {got}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// Messages with quote blocks as Teams sends them (TASK-1255): each
    /// stays a quote, with what is in it, however often it is edited (the
    /// edit's import, with one undo and a redo too), sent and drafted.
    const QUOTES: &[&str] = &[
        "<p>before</p><blockquote><p>quoted line</p></blockquote>",
        "<blockquote><p><b>bold</b> and <i>it</i> and <a href=\"https://example.com/\">a link</a></p></blockquote><p>after</p>",
        "<blockquote><p>q1</p><p>q2</p></blockquote><p>then text</p>",
        // (Qt's import puts the quote level on a quote's first paragraph
        // only: the others are known by its margins.)
        "<p>before</p><blockquote><p>q1</p><p>q2</p><p>q3</p></blockquote>",
        // An empty line inside a quote, and a quote as the last thing.
        "<blockquote><p>q1</p><p>&nbsp;</p><p>q2</p></blockquote>",
        // A list inside a quote.
        "<blockquote><p>q</p><ul><li>a</li></ul></blockquote>",
        "<p>a</p><blockquote><p>q</p></blockquote><p>b</p><blockquote><p>r</p></blockquote><p>c</p>",
    ];

    /// Quotes the box holds as one (it has one quote level, as Teams'
    /// editor shows them): a quote inside a quote with a line of the outer
    /// one after it, and two quotes right after each other. (Shape, what
    /// every way gives.)
    const QUOTES_JOINED: &[(&str, &str)] = &[
        (
            "<blockquote><p>outer</p><blockquote><p>inner</p></blockquote><p>outer again</p></blockquote><p>end</p>",
            "<blockquote><p>outer</p><p>inner</p><p>outer again</p></blockquote><p>end</p>",
        ),
        (
            "<blockquote><p>q1</p></blockquote><blockquote><p>q2</p></blockquote><p>end</p>",
            "<blockquote><p>q1</p><p>q2</p></blockquote><p>end</p>",
        ),
    ];

    /// A sent message read back as its sender's app reads it (Teams'
    /// HTML and its mentions, from this account).
    pub(super) fn received(
        content: &str,
        mentions: &[teams_cli::api::messages::OutMention],
    ) -> teams_cli::api::messages::MessageView {
        let m = serde_json::json!({
            "id": "1797000000010", "messagetype": "RichText/Html", "content": content,
            "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Me",
            "properties": { "mentions": serde_json::to_string(mentions).unwrap() },
        });
        teams_cli::api::messages::message_view(&m, "8:orgid:me", "Me").expect("a message")
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    /// A mention inside a quote stays a mention of the same person, inside
    /// the quote, however often it is edited and sent; from its first edit
    /// on, every edit sends the same HTML.
    fn a_mention_in_a_quote_stays_a_mention_of_the_same_person() {
        const MRI: &str = "8:orgid:00000000-0000-0000-0000-0000000000a1";
        let mut edit = format!(
            "<blockquote><p>hi <a href=\"mention:{MRI}\">Ann Lee</a></p></blockquote><p>end</p>"
        );
        let mut first = None;
        for round in 1..=3 {
            let (html, mentions) =
                teams_cli::api::messages::teams_html_with_media(&edit_html(&edit), &[]);
            let (open, mention, close) = (
                html.find("<blockquote>"),
                html.find("schema.skype.com/Mention"),
                html.find("</blockquote>"),
            );
            assert!(
                open < mention && mention < close && open.is_some(),
                "round {round}: the mention isn't inside the quote: {html}"
            );
            assert_eq!(mentions.len(), 1, "round {round}: {html}");
            assert_eq!(
                (
                    mentions[0].mri.as_str(),
                    mentions[0].display_name.as_str(),
                    mentions[0].mention_type
                ),
                (MRI, "Ann Lee", "person"),
                "round {round}"
            );
            // (The first send has the mention as typed in the box; an
            // edited one goes in Teams' editor's read-only wrapper, as Teams
            // posts it. From then on every edit sends the same.)
            if round >= 2 {
                assert_eq!(
                    first.get_or_insert_with(|| html.clone()),
                    &html,
                    "round {round}"
                );
            }
            edit = received(&html, &mentions).edit_html;
            assert!(
                edit.contains(&format!("href=\"mention:{MRI}")),
                "round {round}: {edit}"
            );
        }
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    /// An edited reply keeps its reply quote as it was sent: that quote is
    /// never in the box (the app splits it off), so the import step leaves
    /// it alone, while a quote typed in the reply stays the box's.
    fn an_edited_reply_keeps_its_reply_quote_as_sent() {
        use teams_cli::api::messages::{
            Quote, edit_body, quote_html, split_quote, teams_html_with_media,
        };
        let q = Quote {
            message_id: "1797000000004".into(),
            sender_mri: "8:orgid:00000000-0000-0000-0000-0000000000a1".into(),
            sender_name: "Ann Lee".into(),
            preview: "the plan".into(),
        };
        let sent = format!(
            "{}<p>my answer</p><blockquote><p>q</p></blockquote>",
            quote_html(&q)
        );
        let view = received(&sent, &[]);
        assert_eq!(view.quote.as_ref(), Some(&q));
        assert!(
            !view.edit_html.contains("schema.skype.com/Reply"),
            "{}",
            view.edit_html
        );
        let (boxed, _) = edit_steps(&view.edit_html, "start;type:so ");
        let content = teams_html_with_media(&boxed, &[]).0;
        let body = edit_body(
            &serde_json::json!({ "content": sent }),
            &content,
            view.quote.as_ref(),
            1,
        );
        let put = body["content"].as_str().unwrap();
        assert!(put.starts_with(&quote_html(&q)), "{put}");
        let (back, text) = split_quote(put);
        assert_eq!(back, Some(q));
        assert_eq!(
            text,
            teams_html_with_media("<p>so my answer</p><blockquote><p>q</p></blockquote>", &[]).0
        );
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    fn a_quote_stays_a_quote_however_often_it_is_edited() {
        let send = |h: &str| teams_cli::api::messages::teams_html_with_media(h, &[]).0;
        let mut wrong = Vec::new();
        let shapes = QUOTES
            .iter()
            .map(|q| (*q, *q))
            .chain(QUOTES_JOINED.iter().copied());
        for (shape, want) in shapes {
            let mut sent = shape.to_string();
            // (A draft of this device holds what the box exports, with its
            // one quote level: it starts from that.)
            let (mut undone, mut drafted) = (sent.clone(), want.to_string());
            for round in 1..=3 {
                sent = send(&edit_html(&sent));
                undone = edit_html_undone(&undone);
                drafted = draft_html(&drafted);
                // (What is sent has Teams' link attributes; the box's own
                // export the bare link.)
                for (way, got, want) in [
                    ("sent", &sent, send(want)),
                    ("undone", &undone, want.to_string()),
                    ("draft", &drafted, want.to_string()),
                ] {
                    if *got != want {
                        wrong.push(format!("{way}, round {round}: {shape}\n   -> {got}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    /// A message given back in front of what was typed keeps its quotes
    /// (between tables whose extra lines go), and the typed text after it
    /// stays as it was: no quote, its own empty line after its own table.
    fn a_message_put_in_front_keeps_its_quotes_and_the_typed_text_its_own() {
        const T: &str = "<table><tbody><tr><td><p>x</p></td></tr></tbody></table>";
        const OWN: &str = "T<p>&nbsp;</p><p>mine</p>";
        let mut wrong = Vec::new();
        for given in [
            "<blockquote><p>q</p></blockquote><p>end</p>",
            "<p>a</p>T<blockquote><p>q</p></blockquote><p>b</p>T<p>c</p>T<p>end</p>",
            "<p>a</p>T<p>b</p>T<blockquote><p>q1</p><p>q2</p></blockquote><p>end</p>",
        ] {
            let h = CString::new(given.replace('T', T)).unwrap();
            // SAFETY: a NUL-terminated string; the result is freed by `take`.
            let got = take(unsafe { ost_rich_test_prepend_html(h.as_ptr()) })
                .to_string()
                .replace(T, "T");
            let quotes = given.matches("<blockquote>").count();
            let given_part = got.strip_suffix(OWN).unwrap_or(&got);
            let given_part = given_part
                .strip_suffix("<p>&nbsp;</p>")
                .unwrap_or(given_part);
            if !got.ends_with(OWN)
                || given_part.matches("<blockquote>").count() != quotes
                || got.matches("<blockquote>").count() != quotes
                || given_part.contains("<p>&nbsp;</p>")
                || !given_part.contains(
                    &given
                        [given.find("<blockquote>").unwrap()..given.find("</blockquote>").unwrap()],
                )
            {
                wrong.push(format!("{given}\n   -> {got}"));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    /// An edited message's quote behaves as one typed in the box: a line
    /// written below the closing quote after Enter twice (as in Teams) is
    /// the writer's own, the Quote button takes it off and puts it on again,
    /// and one undo takes the whole import back, a redo brings it back whole.
    /// (Every way is checked before the test fails, so a drill names each.)
    fn an_edited_quote_behaves_as_a_typed_one() {
        let mut wrong = Vec::new();
        let mut check = |what: &str, got: String, want: &str| {
            if got != want {
                wrong.push(format!("{what}: {got}"));
            }
        };
        check(
            "line below",
            edit_steps(QUOTES[0], "end;enter;enter;type:mine").0,
            "<p>before</p><blockquote><p>quoted line</p></blockquote><p>mine</p>",
        );
        let shape = "<blockquote><p>q</p></blockquote><p>b</p>";
        check(
            "Quote once",
            edit_steps(shape, "start;quote").0,
            "<p>q</p><p>b</p>",
        );
        check(
            "Quote twice",
            edit_steps(shape, "start;quote;quote").0,
            shape,
        );
        for shape in QUOTES {
            let (html, empty) = edit_steps(shape, "undo");
            check("undo", if empty { "empty".into() } else { html }, "empty");
            check(
                "redo",
                edit_steps(shape, "undo;redo").0,
                &edit_steps(shape, "").0,
            );
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    const ME: &str = "8:orgid:00000000-0000-4000-8000-000000000001";

    /// A message of yours with `content`, as the chat service gives it.
    fn stored(content: &str) -> serde_json::Value {
        serde_json::json!({
            "id": "1797900000002",
            "clientmessageid": "1797900000002001",
            "messagetype": "RichText/Html",
            "contenttype": "Text",
            "content": content,
            "from": format!("https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/{ME}"),
            "imdisplayname": "OST Test 1",
            "conversationid": "19:lists@thread.v2",
            "originalarrivaltime": "2026-12-25T10:00:00.000Z",
            "composetime": "2026-12-25T10:00:00.000Z",
        })
    }

    /// `html` with its tables and cells bare (a message read back has Teams'
    /// borders and padding on them).
    fn bare_tables(html: &str) -> String {
        let mut out = String::new();
        let mut rest = html;
        while let Some(i) = rest.find("<ta").into_iter().chain(rest.find("<td")).min() {
            let end = i + rest[i..].find('>').unwrap();
            let name = rest[i..end].split(' ').next().unwrap();
            out.push_str(&rest[..i]);
            out.push_str(name);
            rest = &rest[end..];
        }
        out.push_str(rest);
        out
    }

    /// What is sent for the box's own export.
    fn sent(exported: &str) -> String {
        teams_cli::api::messages::teams_html_with_media(exported, &[]).0
    }

    /// What the box sends for `html`, put in it as an edit puts it.
    fn sent_from_box(html: &str) -> String {
        sent(&edit_html(html))
    }

    /// TASK-1171 #2, the ways a list leaves OST as (part of) a message that
    /// comes back: scheduled, then listed and edited there; in a reply with
    /// a quote, then shown and edited; and forwarded. (Called from
    /// exported_code_blocks: Qt's GUI parts on one thread.)
    fn nested_lists_come_back_scheduled_quoted_and_forwarded() {
        use teams_cli::api::{messages, outbox::Outgoing, scheduled};
        let mut wrong = Vec::new();
        let mut check = |way: &str, shape: &str, got: &str| {
            let got = bare_tables(got);
            if got != shape {
                wrong.push(format!("{way}: {shape}\n   -> {got}"));
            }
        };
        for shape in NESTED {
            let content = sent_from_box(shape);

            // Sent as it is: shown, and edited.
            let mine = stored(&content);
            let v = messages::message_view(&mine, ME, "OST").expect("shown");
            check("shown", shape, &v.html);
            let edited =
                messages::edit_body(&mine, &sent_from_box(&v.edit_html), None, 1_797_900_000_003);
            check("edited", shape, edited["content"].as_str().unwrap());

            // Scheduled: the draft Teams keeps, read back from its list.
            let o: Outgoing = serde_json::from_value(serde_json::json!({
                "conversation_id": "19:lists@thread.v2",
                "client_message_id": "1797900000002001",
                "content": content,
                "display_name": "OST Test 1",
                "sender_mri": ME,
                "compose_time": "2026-12-25T10:00:00.000Z",
                "arrival_ms": 1_797_900_000_002_i64,
                "created_ms": 0,
                "state": "Sending",
                "pipeline_status": null,
                "failures": 0,
                "queued": false,
                "server_id": null,
            }))
            .unwrap();
            let body = scheduled::schedule_body(&o, 1_797_990_000_000);
            let mut draft = stored(body["message"]["content"].as_str().unwrap());
            for k in ["draftType", "draftDetails", "innerThreadId"] {
                draft[k] = body[k].clone();
            }
            let list =
                scheduled::scheduled_from(&serde_json::json!({ "drafts": [draft] }), ME, "OST");
            assert_eq!(list.len(), 1, "{body}");
            check("scheduled, shown", shape, &list[0].message.html);
            let back = &list[0].message.edit_html;
            check("scheduled, edited", shape, &sent_from_box(back));

            // A reply with a quote: the quote's card, then the lists.
            let quote = messages::Quote {
                message_id: "1797900000001".into(),
                sender_mri: "8:orgid:00000000-0000-4000-8000-00000000000a".into(),
                sender_name: "Ay".into(),
                preview: "the question".into(),
            };
            let reply = stored(&format!("{}{content}", messages::quote_html(&quote)));
            let v = messages::message_view(&reply, ME, "OST").expect("shown");
            assert_eq!(v.quote.as_ref(), Some(&quote));
            check("quoted, shown", shape, &v.html);
            let edited = messages::edit_body(
                &reply,
                &sent_from_box(&v.edit_html),
                v.quote.as_ref(),
                1_797_900_000_003,
            );
            let (kept, rest) = messages::split_quote(edited["content"].as_str().unwrap());
            assert_eq!(kept.as_ref(), Some(&quote));
            check("quoted, edited", shape, &rest);

            // Forwarded: the service puts the message in its forward card.
            let mut fwd = stored(&format!(
                "<p>fyi</p><blockquote itemtype=\"http://schema.skype.com/Forward\">{content}</blockquote>"
            ));
            fwd["properties"] = serde_json::json!({ "originalMessageContext": {
                "originalSender": ME, "originalSentTime": 1_797_900_000_002_i64,
                "messageId": "1797900000002", "originalThreadId": "19:lists@thread.v2",
            } });
            let v = messages::message_view(&fwd, ME, "OST").expect("shown");
            check("forwarded", shape, &v.forward.expect("its card").html);

            // Quoted text of your own (the box's Quote format) with the
            // lists inside it, as a kept draft brings it back. (A table in a
            // quote splits the quote in two, lists or not.)
            if shape.contains("<table") {
                continue;
            }
            let q = format!("<blockquote>{shape}</blockquote>");
            let draft = draft_html(&q);
            check("in a quote, a draft", &q, &draft);
            check("in a quote, sent", &q, &sent(&draft));
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// Teams' autoformat on a document of `text` with the cursor at `pos`
    /// (see ost_rich_test_autoformat).
    fn autoformat(text: &str, pos: i32) -> serde_json::Value {
        let t = CString::new(text).unwrap();
        // SAFETY: a NUL-terminated string; the result is freed by `take`.
        let out = take(unsafe { ost_rich_test_autoformat(t.as_ptr(), pos) });
        serde_json::from_str(&out.to_string()).unwrap()
    }

    fn len16(s: &str) -> i32 {
        s.encode_utf16().count() as i32
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    fn markdown_autoformat() {
        // Inline marks, formatted when the closing mark is typed (Teams web
        // 2026-12-09): *bold*, _italic_, ~strike~, `code`; the next text
        // leaves the format off.
        for (text, kind) in [
            ("a *bold*", "bold"),
            ("a _it_", "italic"),
            ("a ~st~", "strike"),
            ("a `co`", "code"),
            ("*b c*", "bold"),
        ] {
            let v = autoformat(text, len16(text));
            assert_eq!(v["result"]["off"], kind, "{text}: {v}");
            assert_eq!(v["result"]["pos"], len16(text) - 2, "{text}: {v}");
            let runs = v["runs"].as_array().unwrap();
            let last = runs.last().unwrap();
            assert_eq!(last[kind], true, "{text}: {v}");
            assert_eq!(
                last["text"],
                text.trim_start_matches("a ")
                    .trim_matches(|c| "*_~`".contains(c)),
                "{text}: {v}"
            );
            // One Ctrl+Z gives the marks back.
            assert_eq!(v["undone"][0], text, "{text}: {v}");
        }
        // Not formatted: doubled marks, a space inside the marks, a mark
        // inside a word, a single-character link text.
        for text in [
            "a **bold**",
            "a __it__",
            "a ~~st~~",
            "a * b*",
            "a*b*",
            "a_b_",
            "[t](https://example.com)",
            "x [text](example.com)",
        ] {
            let v = autoformat(text, len16(text));
            assert_eq!(v["result"], serde_json::json!({}), "{text}: {v}");
        }
        // Block marks at a paragraph's start.
        for (text, field, want) in [
            ("# ", "heading", serde_json::json!(1)),
            ("## ", "heading", serde_json::json!(2)),
            ("### ", "heading", serde_json::json!(3)),
            ("##### ", "heading", serde_json::json!(3)),
            (">", "quote", serde_json::json!(true)),
            ("1. ", "list", serde_json::json!("ol")),
            ("- ", "list", serde_json::json!("ul")),
            ("* ", "list", serde_json::json!("ul")),
            ("```", "code", serde_json::json!(true)),
        ] {
            // (The test document reads a leading "```" as a code block;
            // a backslash keeps it a paragraph.)
            let doc = if text == "```" { "\\```" } else { text };
            let v = autoformat(doc, len16(text));
            assert_eq!(v["blocks"][0][field], want, "{text}: {v}");
            assert_eq!(v["blocks"][0]["text"], "", "{text}: {v}");
            assert_eq!(v["result"]["pos"], 0, "{text}: {v}");
            assert_eq!(v["undone"][0], text, "{text}: {v}");
        }
        // ``` before a paragraph's text: a code block after it, the cursor
        // in that block.
        let v = autoformat("\\```hello", 3);
        assert_eq!(v["blocks"][0]["text"], "hello", "{v}");
        assert_eq!(v["blocks"][1]["code"], true, "{v}");
        assert_eq!(v["result"]["pos"], 6, "{v}");
        // A quote that ends the box gets a paragraph after it.
        let v = autoformat(">", 1);
        assert_eq!(v["blocks"].as_array().unwrap().len(), 2, "{v}");
        assert_eq!(v["blocks"][1]["quote"], false, "{v}");
        // Not at a paragraph's start, or with other marks: nothing.
        for text in ["x # ", "1) ", "2. ", "x - "] {
            let v = autoformat(text, len16(text));
            assert_eq!(v["result"], serde_json::json!({}), "{text}: {v}");
        }
        // Nothing inside a code block.
        let v = autoformat("```a *b*", 5);
        assert_eq!(v["result"], serde_json::json!({}), "{v}");
        // [text](address): a link, the cursor after its text.
        let v = autoformat(
            "x [text](https://example.com)",
            len16("x [text](https://example.com)"),
        );
        assert_eq!(v["result"]["pos"], 6, "{v}");
        assert_eq!(v["result"]["off"], "link", "{v}");
        assert_eq!(v["blocks"][0]["text"], "x text", "{v}");
        assert_eq!(v["runs"][1]["link"], "https://example.com", "{v}");
        // The word rule: inside a word (or touching one, not at the
        // paragraph's ends) the whole space-delimited word; else none.
        assert_eq!(
            autoformat("alpha, beta", 3)["word"],
            serde_json::json!([0, 6])
        );
        assert_eq!(
            autoformat("alpha beta", 5)["word"],
            serde_json::json!([0, 5])
        );
        assert_eq!(
            autoformat("alpha beta", 6)["word"],
            serde_json::json!([6, 10])
        );
        assert_eq!(
            autoformat("alpha beta", 0)["word"],
            serde_json::json!([-1, -1])
        );
        assert_eq!(
            autoformat("alpha beta", 10)["word"],
            serde_json::json!([-1, -1])
        );
        assert_eq!(
            autoformat("alpha  beta", 6)["word"],
            serde_json::json!([-1, -1])
        );
    }

    /// richtext.cpp's formatting command on a document of `text` (see
    /// ost_rich_test_apply), then its regions read.
    fn apply(text: &str, a: i32, b: i32, op: &str, arg: &str) -> serde_json::Value {
        let (t, o, g) = (
            CString::new(text).unwrap(),
            CString::new(op).unwrap(),
            CString::new(arg).unwrap(),
        );
        // SAFETY: NUL-terminated strings; the result is freed by `take`.
        let out = take(unsafe { ost_rich_test_apply(t.as_ptr(), a, b, o.as_ptr(), g.as_ptr()) });
        serde_json::from_str(&out.to_string()).unwrap()
    }

    /// (Called from exported_code_blocks: Qt's GUI parts on one thread.)
    fn formatting_commands() {
        // A stale selection past the end (the text shrank under QML's
        // selection) formats the last paragraph, not the first.
        let v = apply("first\nsecond", 1000, 1000, "heading", "1");
        assert_eq!(v["blocks"][0]["heading"], 0, "{v}");
        assert_eq!(v["blocks"][1]["heading"], 1, "{v}");
        // Run by run: each run keeps its other formats, and an emoji's
        // surrogate pair stays whole in its run.
        let v = apply("a**b\u{1F600}c**d", 0, 6, "size", "20");
        let runs: Vec<(String, i64, bool)> = v["runs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["text"].as_str().unwrap().to_string(),
                    r["size"].as_i64().unwrap(),
                    r["bold"].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            runs,
            [
                ("a".to_string(), 20, false),
                ("b\u{1F600}c".to_string(), 20, true),
                ("d".to_string(), 20, false),
            ],
            "{v}"
        );
        // Part of a run: only that part changes.
        let v = apply("abcd", 1, 3, "code", "");
        assert_eq!(v["runs"][0]["text"], "a", "{v}");
        assert_eq!(v["runs"][1]["text"], "bc", "{v}");
        assert_eq!(v["runs"][1]["code"], true, "{v}");
        assert_eq!(v["runs"][2]["code"], false, "{v}");
        // Clear all formatting over two paragraphs.
        let v = apply("**ab**\n**cd**", 0, 5, "clear", "");
        assert!(
            v["runs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["bold"] == false),
            "{v}"
        );
        // Reading the regions finds an auto-detected code block's language
        // and gives it to every line, in the same undo step as the edit
        // before it (not one more step per line).
        let v = apply(
            "```fn main() { let mut total = 0; println!(\"{}\", total); }\n```impl Drop for Thing { fn drop(&mut self) {} }",
            0,
            2,
            "bold",
            "",
        );
        let lang = v["blocks"][0]["lang"].as_str().unwrap().to_string();
        assert_ne!(lang, "plaintext", "{v}");
        assert_eq!(v["blocks"][1]["lang"], lang.as_str(), "{v}");
        // One undo takes back the bold and the language on both lines.
        for line in v["undone"].as_array().unwrap() {
            assert_eq!(line["lang"], "plaintext", "{v}");
            assert_eq!(line["bold"], false, "{v}");
        }
    }

    /// compose_blocks' JSON through richtext.cpp's importer and exporter.
    fn blocks_to_html(json: &str) -> String {
        let c = CString::new(json).unwrap();
        // SAFETY: a NUL-terminated string; the result is freed by `take`.
        take(unsafe { ost_rich_blocks_to_html(c.as_ptr()) }).to_string()
    }

    #[test]
    fn exported_code_blocks() {
        // One test (one thread) for everything needing Qt's GUI parts.
        formatting_commands();
        super::edit_format::an_edited_message_keeps_its_formatting();
        super::edit_table::every_edit_form_saves_as_it_came();
        markdown_autoformat();
        a_table_gains_no_empty_line_however_often_it_is_edited();
        blank_lines_come_back_from_every_edit();
        a_message_put_in_front_leaves_the_typed_text_alone();
        a_quote_stays_a_quote_however_often_it_is_edited();
        an_edited_quote_behaves_as_a_typed_one();
        a_mention_in_a_quote_stays_a_mention_of_the_same_person();
        an_edited_reply_keeps_its_reply_quote_as_sent();
        a_message_put_in_front_keeps_its_quotes_and_the_typed_text_its_own();
        nested_lists_keep_their_structure_every_way_out();
        nested_lists_come_back_scheduled_quoted_and_forwarded();
        list_items_move_one_by_one();
        // A code block right before a table: the table follows the code
        // (its first cell isn't also sent as a paragraph).
        let html = blocks_to_html(
            r#"[{"kind":"code","lang":"rust","text":"let a = 1;"},
                {"kind":"table","rows":[[[{"kind":"p","html":"FirstCell"}],[{"kind":"p","html":"SecondCell"}]]]}]"#,
        );
        assert!(html.contains(r#"<pre class="language-rust""#), "{html}");
        assert_eq!(html.matches("FirstCell").count(), 1, "{html}");
        assert_eq!(html.matches("SecondCell").count(), 1, "{html}");
        let (pre, table) = (html.find("<pre").unwrap(), html.find("<table").unwrap());
        assert!(pre < table, "{html}");
        // A paragraph after a code block still follows it once.
        let html = blocks_to_html(
            r#"[{"kind":"code","lang":"cpp","text":"int a;"},{"kind":"p","html":"After"}]"#,
        );
        assert_eq!(html.matches("After").count(), 1, "{html}");
        assert!(
            html.find("</pre>").unwrap() < html.find("After").unwrap(),
            "{html}"
        );
        // A language that isn't a language name (an imported message's
        // class attribute) goes out as plain text, never into the markup.
        let html =
            blocks_to_html(r#"[{"kind":"code","lang":"x\" onmouseover=\"alert(1)","text":"a"}]"#);
        assert!(html.contains(r#"class="language-plaintext""#), "{html}");
        assert!(!html.contains("onmouseover"), "{html}");
        // Text, a link's address and code go out with & < > " as entities
        // (richtext.cpp's `escaped`, the rule theme.esc follows): nothing
        // typed becomes markup or ends an attribute.
        let html = blocks_to_html(
            r#"[{"kind":"p","html":"a &amp; b &lt;i&gt; &quot;q&quot; <a href=\"https://x.test/?a=1&amp;b=&quot;2&quot;\">l&lt;</a>"},
                {"kind":"code","lang":"cpp","text":"if (a < b && c > \"d\") {}"}]"#,
        );
        assert!(
            html.contains("a &amp; b &lt;i&gt; &quot;q&quot; "),
            "{html}"
        );
        assert!(
            html.contains(r#"<a href="https://x.test/?a=1&amp;b=&quot;2&quot;">l&lt;</a>"#),
            "{html}"
        );
        assert!(
            html.contains("if (a &lt; b &amp;&amp; c &gt; &quot;d&quot;) {}"),
            "{html}"
        );
        assert!(!html.contains("<i>"), "{html}");
        // A message back in its box (a failed send, TASK-1014): its export
        // read by the importer and exported again is the same message, its
        // inline code, quote and code block too.
        let sent = blocks_to_html(&format!(
            r#"[{{"kind":"p","html":"run <span style=\"font-family:'{mark}'\">ls -l</span> first"}},
                {{"kind":"p","quote":true,"html":"the quoted words"}},
                {{"kind":"code","lang":"rust","text":"let a = 1;"}},
                {{"kind":"p","html":"after"}}]"#,
            mark = teams_cli::api::compose_blocks::INLINE_CODE_MARK
        ));
        assert!(sent.contains("<code>ls -l</code>"), "{sent}");
        assert!(sent.contains("<blockquote>"), "{sent}");
        assert!(sent.contains(r#"<pre class="language-rust""#), "{sent}");
        let again = blocks_to_html(&teams_cli::api::compose_blocks::compose_blocks_json(&sent));
        // (Each export names its code block anew.)
        let unnamed = |h: &str| {
            let mut out = String::new();
            for (i, part) in h.split("codeBlockEditor-").enumerate() {
                if i > 0 {
                    out.push_str("codeBlockEditor-");
                    out.push_str(
                        part.trim_start_matches(|c: char| c.is_ascii_hexdigit() || c == '-'),
                    );
                } else {
                    out.push_str(part);
                }
            }
            out
        };
        assert_eq!(unnamed(&again), unnamed(&sent));
        assert_eq!(again.matches("codeBlockEditor-").count(), 2, "{again}");
        for lang in ["csharp", "objective-c", "c++", "f#", "plaintext"] {
            let html = blocks_to_html(&format!(
                r#"[{{"kind":"code","lang":"{lang}","text":"a"}}]"#
            ));
            assert!(
                html.contains(&format!(r#"class="language-{lang}""#)),
                "{html}"
            );
        }
    }

    #[test]
    fn spelling_mark_sits_below_the_baseline_as_chromium_draws_it() {
        // Outlook's body at 150 %: the baseline 15.33 below the line's
        // top, the wave's centre at 17.67 (its rows 16.0 to 19.33).
        assert!(close(spelling_mark_centre(15.333, 1.5), 17.667));
        assert!(close(spelling_mark_centre(15.0, 1.0), 18.0));
        assert!(close(spelling_mark_centre(15.0, 2.0), 17.0));
        assert!(close(spelling_mark_centre(15.0, 3.0), 17.0));
        assert!(close(spelling_mark_centre(15.0, 0.0), 18.0));
    }

    fn run(x0: f64, x1: f64, open_start: bool, open_end: bool) -> CodeRun {
        CodeRun {
            x0,
            x1,
            base: 16.0,
            ascent: 12.99,
            descent: 3.28,
            open_start,
            open_end,
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn border_is_whole_device_pixels() {
        assert!(close(code_border(1.0), 1.0));
        assert!(close(code_border(1.5), 2.0 / 3.0));
        assert!(close(code_border(2.0), 0.5));
        assert!(close(code_border(3.0), 2.0 / 3.0));
    }

    #[test]
    fn box_as_teams_draws_it_at_150_percent() {
        // winpc (DPR 1.5): text after "ab " ending at 19.198 starts at
        // 25.865, the box at 21.198 (margin 2); it is 25.333 tall from
        // 1.333 above the line, around a 16 px content area.
        let room = code_room(code_border(1.5));
        assert!(close(room, 6.667));
        let glyphs = 24.5;
        let r = CodeRun {
            x0: 19.198 + room,
            x1: 19.198 + room + glyphs + room,
            base: 16.0,
            ascent: 12.667,
            descent: 3.333,
            open_start: false,
            open_end: false,
        };
        let (x, y, w, h) = code_box(&r, 1.5);
        assert!(close(x, 21.333), "{x}"); // 21.198 on device pixels
        assert!(close(y, -1.333), "{y}");
        assert!(close(h, 25.333), "{h}");
        // 33.833 in Chromium; on device pixels, within one of it.
        assert!(
            (w - (glyphs + 2.0 * (4.0 + 0.667))).abs() <= 2.0 / 3.0,
            "{w}"
        );
    }

    #[test]
    fn box_at_100_percent() {
        let (x, y, w, h) = code_box(&run(7.0, 50.0, false, false), 1.0);
        // 4 padding + 1 border out from the glyphs; the margin outside.
        assert_eq!((x, y), (2.0, 16.0 - 13.0 - 5.0));
        assert_eq!(w, 48.0 - 2.0);
        assert_eq!(h, 13.0 + 3.0 + 10.0);
    }

    #[test]
    fn wrapped_run_is_open_where_it_breaks() {
        let (x, _, w, _) = code_box(&run(100.0, 180.0, false, true), 1.0);
        assert_eq!((x, x + w), (95.0, 180.0));
        let (x, _, w, _) = code_box(&run(0.0, 60.0, true, false), 1.0);
        assert_eq!((x, x + w), (0.0, 58.0));
    }

    #[test]
    fn json_round_trip() {
        let out = code_boxes_json(
            r#"{"settled":false,"runs":[{"x0":7,"x1":50,"base":16,"ascent":12.99,"descent":3.28,"open_start":false,"open_end":true}]}"#,
            1.0,
        );
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["border"], 1.0);
        assert_eq!(v["boxes"][0]["x"], 2.0);
        assert_eq!(v["boxes"][0]["w"], 48.0);
        assert_eq!(v["boxes"][0]["open_end"], true);
        assert_eq!(v["settled"], false);
        assert_eq!(
            code_boxes_json("garbage", 1.0),
            r#"{"border":1.0,"boxes":[],"dpr":1.0,"settled":true}"#
        );
    }
}
