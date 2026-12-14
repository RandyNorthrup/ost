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
        var opts = Object.assign({ inkOf: inkOf, layers: true, cuts: true, layouts: true, windowHeight: win.height,
                                   allow: Overlap.ALLOW, allowed: allowed }, extra || {})
        var found = Overlap.findOverlaps(top, win.width, textEnums, opts.limit || 200, opts)
        var counts = {}
        found.forEach(f => { f.severity = severityOf(f.kind); counts[f.kind] = (counts[f.kind] || 0) + 1 })
        var report = { name: name, window: { w: win.width, h: win.height }, theme: extra && extra.theme ? extra.theme : "",
                       ms: Date.now() - started, counts: counts, findings: found,
                       allowed: allowed.map(f => ({ kind: f.kind, a: f.a, b: f.b, reason: f.reason })) }
        console.warn("OVERLAP", name, JSON.stringify(report))
        if (!dir) return report
        var base = dir.replace(/\/$/, "") + "/overlap-" + name
        top.grabToImage(r => {
            r.saveToFile(base + ".png")
            if (!found.length) return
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
}
