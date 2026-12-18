// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window
import "overlap_check.mjs" as Overlap

// The harness's whole-window overlap scan (test-harness builds only; desktop/build.rs): the one
// detector, overlap_check.mjs findOverlaps, over a window's whole item tree (its popups each a
// layer of their own), with the scan's rules on (content cut off, layout items over each other,
// the window's height) and its intended overlaps (ALLOW) set apart with their reasons. Reported
// as one "OVERLAP <name> <json>" line, plus <dir>/overlap-<name>.png and overlap-<name>-marked.png
// (findings outlined: magenta errors, orange warnings) when a folder is given.
// Run by HarnessTimers.qml: the rc and tl command "overlap <name> [json options]" and the
// --overlap-test sweep (tools/testinfra/overlap/overlap-sweep.sh).
// The opacity rules are on too (translucent surfaces over content, surfaces without a background,
// rows drawn past a list that doesn't clip), and the report lists each surface (a popup, a bar over
// a list, a sticky header, a translucent fill) with what's under it, for the pixel check
// (tools/testinfra/overlap/bleed.py over overlap-<name>.png). scanScrolled scans a list scrolled
// (mid-way, pulled past an end, mid-flick) and fixture() opens a test popup over the window
// (tools/testinfra/overlap/translucency-sweep.sh).
QtObject {
    id: scanner

    readonly property var textEnums: ({ ElideNone: Text.ElideNone, NoWrap: Text.NoWrap, AlignRight: Text.AlignRight, AlignHCenter: Text.AlignHCenter, AlignBottom: Text.AlignBottom, AlignVCenter: Text.AlignVCenter })
    property TextMetrics inkMetrics: TextMetrics {}

    // A single line's glyphs in the window (null for more lines), as the Calendar's check takes them.
    function inkOf(t: var): var {
        if (t.lineCount !== undefined && t.lineCount !== 1) return null
        inkMetrics.font = t.font
        inkMetrics.text = t.text
        var r = inkMetrics.tightBoundingRect
        var cw = Math.min(t.contentWidth, t.width), ha = t.horizontalAlignment
        var dx = ha === Text.AlignRight ? t.width - cw : ha === Text.AlignHCenter ? (t.width - cw) / 2 : 0
        var m = t.mapToItem(null, dx + r.x, t.baselineOffset + r.y, r.width, r.height)
        return { x: m.x, y: m.y, w: m.width, h: m.height }
    }

    property Component mark: Component {
        Rectangle {
            required property color edge
            color: "transparent"
            border.color: edge
            border.width: 2
            z: 1e9
        }
    }

    // A finding's severity: content past the window is a warning (a window that small is unusual),
    // the rest are errors.
    function severityOf(kind: string): string {
        return /past the window/.test(kind) ? "warn" : "error"
    }

    // Scan a window; log the report; with dir, save the window and the marked window. Options:
    // findOverlaps' (cuts, layouts, layers: true by default; limit), and theme for the report.
    function scan(win: Window, name: string, dir: string, extra: var): var {
        var started = Date.now()
        var top = win.contentItem.parent ? win.contentItem.parent : win.contentItem
        var allowed = []
        var surfaces = []
        var opts = Object.assign({ inkOf: inkOf, layers: true, cuts: true, layouts: true, opacity: true, windowHeight: win.height,
                                   borderOf: borderReader(win),
                                   allow: Overlap.ALLOW, allowed: allowed, surfaces: surfaces }, extra || {})
        var found = Overlap.findOverlaps(top, win.width, textEnums, opts.limit || 200, opts)
        var counts = {}
        found.forEach(f => { f.severity = severityOf(f.kind); counts[f.kind] = (counts[f.kind] || 0) + 1 })
        var report = { name: name, window: { w: win.width, h: win.height }, theme: extra && extra.theme ? extra.theme : "",
                       ms: Date.now() - started, counts: counts, findings: found,
                       allowed: allowed.map(f => ({ kind: f.kind, a: f.a, b: f.b, reason: f.reason })),
                       surfaces: opts.surfaces || [], scroll: extra && extra.scrolled ? extra.scrolled : null }
        // The window's frame itself, alpha kept (grabWindow, right after the walk, so it shows
        // what was walked): where its alpha is below 255, and its surface format.
        var base = dir ? dir.replace(/\/$/, "") + "/overlap-" + name : ""
        report.windowAlpha = windowAlpha(win, base ? base + "-window.png" : "")
        console.warn("OVERLAP", name, JSON.stringify(report))
        if (!dir) return report
        top.grabToImage(r => {
            // (the window's own frame, -window.png, is the picture to measure when there is one)
            if (!report.windowAlpha) r.saveToFile(base + ".png")
            // (the outlines are drawn in the window for a frame: off while the desktop's own
            // screenshots are taken, translucency-sweep.sh --compositor)
            if (!found.length || !scanner.marks) return
            var marks = []
            found.forEach(f => [f.a, f.b].forEach(x => {
                if (!x) return
                var local = top.mapFromItem(null, x.x - 2, x.y - 2, x.w + 4, x.h + 4)
                marks.push(mark.createObject(top, { x: local.x, y: local.y, width: local.width, height: local.height,
                                                    edge: f.severity === "error" ? "#ff00ff" : "#ff9900" }))
            }))
            top.grabToImage(m => { m.saveToFile(base + "-marked.png"); marks.forEach(o => o.destroy()) })
        })
        return report
    }

    // ---- Scrolled scans and the fixture popup (tools/testinfra/overlap/translucency-sweep.sh) ----

    // The window's frame with its alpha (WindowTool.alphaScan, src/native.cpp): { below, minAlpha,
    // box, cells, format } in device pixels, saved to `path` when given; null on a build without it.
    // Whether a scan saves overlap-<name>-marked.png (its findings outlined in the window for a frame).
    property bool marks: true
    property var alphaTool: null
    function toolFor(win: Window): var {
        if (!alphaTool || alphaTool.parent !== win.contentItem) {
            if (alphaTool) alphaTool.destroy()
            try { alphaTool = Qt.createQmlObject("import com.ost.desktop; WindowTool { width: 1; height: 1; visible: false }", win.contentItem, "overlap-alpha") }
            catch (e) { alphaTool = null }
        }
        return alphaTool
    }
    function windowAlpha(win: Window, path: string): var {
        var t = toolFor(win)
        if (!t || typeof t.alphaScan !== "function") return null
        var j = t.alphaScan(path)
        try { return j ? JSON.parse(j) : null } catch (e) { return null }
    }
    // A Rectangle's border without reading QML's `border`, which would make its pen: Qt then draws
    // the rectangle black once its colour goes fully transparent (QTBUG-137166, TASK-0877). Through
    // WindowTool.rectBorder: null when it has none; on a build without it, no border is seen at all
    // (outlines aren't found) rather than read.
    function borderReader(win: Window): var {
        var t = toolFor(win)
        if (!t || typeof t.rectBorder !== "function") return function(it) { return null }
        return function(it) {
            var j = t.rectBorder(it)
            if (!j) return null
            try { var b = JSON.parse(j); return { width: b.width, color: Qt.color(b.color) } } catch (e) { return null }
        }
    }
    // The pointer resting at window point (x, y) (WindowTool.hoverAt: a move with no button, so
    // HoverHandlers follow it as for a real pointer; TASK-0877's hovered rows). False on a build
    // without it.
    function hoverAt(win: Window, x: real, y: real): bool {
        var t = toolFor(win)
        return !!t && typeof t.hoverAt === "function" && t.hoverAt(x, y)
    }
    // The moments something opens and closes: open(), scans <name>-open40, -open120, -open450 (ms
    // after), close(), scans <name>-close40, -close120, -close450.
    property Timer stepper: Timer { property var steps: []; onTriggered: { var s = steps.shift(); if (s) s.run(); if (steps.length) { interval = steps[0].after; restart() } } }
    function transition(win: Window, name: string, dir: string, extra: var, open: var, close: var): void {
        var at = (n) => ({ after: 0, run: () => scanner.scan(win, name + "-" + n, dir, extra) })
        var seq = [{ after: 1, run: open }]
        for (var k of ["open", "close"]) {
            if (k === "close") seq.push({ after: 1, run: close })
            for (var ms of [40, 120, 450]) { var s = at(k + ms); s.after = ms === 40 ? 40 : ms === 120 ? 80 : 330; seq.push(s) }
        }
        stepper.steps = seq
        stepper.interval = seq[0].after
        stepper.restart()
    }

    // The deepest list on show at window point (x, y) that has more to show than fits, or null.
    function listAt(win: Window, x: real, y: real): var {
        var top = win.contentItem.parent ? win.contentItem.parent : win.contentItem
        var found = null
        var walk = function (it) {
            if (!it || !it.visible || it.opacity < 0.02) return
            if (it.contentItem !== undefined && it.flicking !== undefined && it.contentHeight > it.height + 1) {
                var r = it.mapToItem(null, 0, 0, it.width, it.height)
                if (x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height) found = it
            }
            for (var i = 0; i < it.children.length; i++) walk(it.children[i])
        }
        walk(top)
        return found
    }
    // Every list on show with more to show than fits, as { type, in, x, y, w, h, contentHeight }
    // (window pixels; a sweep scrolls each at its middle). Logged as "OVERLAP-LISTS <json>".
    function lists(win: Window): var {
        var top = win.contentItem.parent ? win.contentItem.parent : win.contentItem
        var out = []
        var walk = function (it) {
            if (!it || !it.visible || it.opacity < 0.02) return
            if (it.contentItem !== undefined && it.flicking !== undefined && it.contentHeight > it.height + 1 && it.width >= 60 && it.height >= 60) {
                var r = it.mapToItem(null, 0, 0, it.width, it.height)
                var cx = Math.max(0, r.x), cy = Math.max(0, r.y)
                var w = Math.min(r.x + r.width, win.width) - cx, h = Math.min(r.y + r.height, win.height) - cy
                if (w >= 40 && h >= 40)
                    out.push(Object.assign(Overlap.nameOf(it), { x: Math.round(cx), y: Math.round(cy), w: Math.round(w), h: Math.round(h),
                                                                 contentHeight: Math.round(it.contentHeight), bounds: it.boundsBehavior }))
            }
            for (var i = 0; i < it.children.length; i++) walk(it.children[i])
        }
        walk(top)
        console.warn("OVERLAP-LISTS", JSON.stringify(out))
        return out
    }
    function listState(l: var): var {
        var lo = l.originY - l.topMargin, hi = Math.max(lo, l.originY + l.contentHeight - l.height + l.bottomMargin)
        return { list: String(l).replace(/\(0x[0-9a-f]+.*$/, ""), contentY: Math.round(l.contentY), lo: Math.round(lo), hi: Math.round(hi),
                 moving: l.moving, flicking: l.flicking, overshoot: Math.round(l.verticalOvershoot || 0), bounds: l.boundsBehavior }
    }
    property Timer later: Timer { property var run: null; onTriggered: { var f = run; run = null; if (f) f() } }
    // Scroll the list under window point extra.scroll.at ([x, y]) and scan once it shows:
    // to = a fraction of its range (0 its start, 1 its end) plus dy pixels; "start-over" /
    // "end-over" (pulled `by` px past that end, default 60, where its bounds let a person pull it);
    // "flick-start" / "flick-end" (a kinetic flick at v px/s, default 2500, toward that end,
    // scanned mid-flight). after: ms before the scan (default 150). The report's `scroll` has the
    // list's state at the scan (contentY, its range, moving, overshoot, boundsBehavior).
    function scanScrolled(win: Window, name: string, dir: string, extra: var): var {
        var s = extra.scroll || {}
        var at = s.at || [win.width / 2, win.height / 2]
        var l = listAt(win, at[0], at[1])
        if (!l) { console.warn("OVERLAP-SKIP", name, "no list to scroll at", JSON.stringify(at)); return null }
        var st = listState(l), to = s.to
        // (Flickable.StopAtBounds: no person can pull it past an end, so there's nothing to scan)
        if ((to === "start-over" || to === "end-over") && l.boundsBehavior === 0) {
            console.warn("OVERLAP-SKIP", name, "the list stops at its bounds", JSON.stringify(st)); return null
        }
        l.cancelFlick()
        if (typeof to === "number") l.contentY = st.lo + to * (st.hi - st.lo) + (s.dy || 0)
        else if (to === "start-over") l.contentY = st.lo - (s.by || 60)
        else if (to === "end-over") l.contentY = st.hi + (s.by || 60)
        else if (to === "flick-start" || to === "flick-end") {
            // (from a quarter of the way in, so the flick has room to run)
            l.contentY = to === "flick-start" ? st.lo + 0.25 * (st.hi - st.lo) : st.lo + 0.75 * (st.hi - st.lo)
            var v = s.v || 2500
            Qt.callLater(() => l.flick(0, to === "flick-start" ? v : -v))
        }
        later.interval = s.after || 150
        later.run = () => {
            var o = Object.assign({}, extra)
            delete o.scroll
            o.scrolled = Object.assign({ at: at, to: to, dy: s.dy || 0 }, listState(l))
            scanner.scan(win, name, dir, o)
        }
        later.restart()
        return st
    }
    // A test popup over the window (the pipe's own check, so a sweep proves its rules and its
    // pixel check on real rendering): "translucent" (its white background at alpha 0.85),
    // "opaque", or "none" (closed). Logs "OVERLAP-FIXTURE <kind> <x,y,w,h>".
    property var fixturePopup: null
    function fixture(win: Window, kind: string): void {
        if (fixturePopup) { if (typeof fixturePopup.close === "function") fixturePopup.close(); fixturePopup.destroy(); fixturePopup = null }
        if (kind === "alpha") {
            // a patch drawn without blending from a texture of alpha 0.5: it writes that alpha into
            // the window's frame (as a ShaderEffect, a layer or a video or web texture drawn as
            // opaque can), where a compositor that blends the window shows the desktop through
            fixturePopup = Qt.createQmlObject("import QtQuick; Item { x: " + Math.round(win.width * 0.55) + "; y: " + Math.round(win.height * 0.3)
                + "; width: 160; height: 100; z: 1e6; Rectangle { id: src; width: 160; height: 100; color: Qt.rgba(1, 1, 1, 0.5) } "
                + "ShaderEffectSource { id: tex; sourceItem: src; hideSource: true; visible: false } "
                + "ShaderEffect { width: 160; height: 100; blending: false; property var source: tex } }", win.contentItem, "overlap-fixture-alpha")
            console.warn("OVERLAP-FIXTURE alpha", [fixturePopup.x, fixturePopup.y, 160, 100].join(","))
            return
        }
        if (kind !== "translucent" && kind !== "opaque") { console.warn("OVERLAP-FIXTURE none"); return }
        var w = 360, h = 240, x = Math.round(win.width * 0.55), y = Math.round(win.height * 0.3)
        fixturePopup = Qt.createQmlObject("import QtQuick; import QtQuick.Controls.Basic; Popup { padding: 0; closePolicy: Popup.NoAutoClose; "
            + "background: Rectangle { color: \"#ffffff\" } contentItem: Item { Text { x: 16; y: 16; text: \"Overlap fixture popup\"; font.pixelSize: 14 } } }",
            win.contentItem, "overlap-fixture")
        fixturePopup.x = x; fixturePopup.y = y; fixturePopup.width = w; fixturePopup.height = h
        fixturePopup.background.color = kind === "translucent" ? Qt.rgba(1, 1, 1, 0.85) : Qt.rgba(1, 1, 1, 1)
        fixturePopup.open()
        console.warn("OVERLAP-FIXTURE", kind, [x, y, w, h].join(","))
    }
}
