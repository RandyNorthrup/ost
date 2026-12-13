// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import "overlap_scan.mjs" as Overlap

// The harness's overlap and clipping scan (test-harness builds only; desktop/build.rs). It walks
// a window's live item tree in paint order (popups in the window's Overlay included, each its own
// layer), takes a snapshot of what each item paints where, and lets overlap_scan.mjs find content
// drawn over content, text spilling out of its box, content cut off by a clipping parent, layout
// children that overlap and content partly outside the window. Reported as one
// "OVERLAP <name> <json>" line, plus <dir>/overlap-<name>.png and overlap-<name>-marked.png (every
// finding outlined: magenta errors, orange warnings) when a folder is given.
// Run by HarnessTimers.qml: the rc command "overlap <name>" and the --overlap-test sweep.
QtObject {
    id: scanner

    // a QML type name from an object's string form: "ChatRow_QMLTYPE_12(0x…)" -> "ChatRow"
    function typeName(o: QtObject): string {
        var s = String(o)
        var cut = s.indexOf("(")
        if (cut >= 0) s = s.slice(0, cut)
        s = s.replace(/_QML(TYPE)?_\d+$/, "").replace(/^QQuick/, "")
        return s
    }

    function kindOf(it: Item, tn: string): string {
        if (it instanceof Text) return "text"
        if (it instanceof TextInput || it instanceof TextEdit) return "input"
        if (it instanceof Image) return "image"
        if (it instanceof Rectangle) return "rect"
        if (it instanceof Canvas || tn === "Shape" || tn === "SvgItem") return "graphic"
        if (it instanceof MouseArea) return "mouse"
        return "item"
    }

    function inLayout(parentItem: Item): bool {
        return parentItem instanceof Row || parentItem instanceof Column || parentItem instanceof Grid
            || parentItem instanceof Flow || parentItem instanceof RowLayout || parentItem instanceof ColumnLayout
            || parentItem instanceof GridLayout
    }

    function rectOf(it: Item, lx: real, ly: real, lw: real, lh: real): rect {
        return it.mapToItem(null, lx, ly, lw, lh)
    }

    // What a Text paints: its laid-out text inside the padding, placed by its alignment.
    function textRect(t: Text): rect {
        var pw = t.contentWidth, ph = t.contentHeight
        var aw = t.width - t.leftPadding - t.rightPadding, ah = t.height - t.topPadding - t.bottomPadding
        var h = t.effectiveHorizontalAlignment, v = t.verticalAlignment
        var fx = h === Text.AlignRight ? 1 : (h === Text.AlignHCenter ? 0.5 : 0)
        var fy = v === Text.AlignBottom ? 1 : (v === Text.AlignVCenter ? 0.5 : 0)
        return rectOf(t, t.leftPadding + (aw - pw) * fx, t.topPadding + (ah - ph) * fy, pw, ph)
    }

    // What a text field paints: its laid-out text, kept inside the field (a long line scrolls
    // inside it); nothing while it's empty, so a placeholder drawn in its place isn't an overlap.
    // TextInput and TextEdit share these properties.
    function inputRect(f: var): rect {
        if ((f instanceof TextInput ? f.displayText : f.text) == "" && f.preeditText == "") return rectOf(f, f.leftPadding, f.topPadding, 0, 0)
        var aw = f.width - f.leftPadding - f.rightPadding, ah = f.height - f.topPadding - f.bottomPadding
        var pw = Math.min(f.contentWidth, aw), ph = Math.min(f.contentHeight, ah)
        var h = f.effectiveHorizontalAlignment, v = f.verticalAlignment
        var fx = h === Text.AlignRight ? 1 : (h === Text.AlignHCenter ? 0.5 : 0)
        var fy = v === Text.AlignBottom ? 1 : (v === Text.AlignVCenter ? 0.5 : 0)
        return rectOf(f, f.leftPadding + (aw - pw) * fx, f.topPadding + (ah - ph) * fy, pw, ph)
    }

    // How much an item is scaled in window coordinates (a zoomed window scales its content).
    function scaleOf(it: Item): real {
        return rectOf(it, 0, 0, 0, 100).height / 100
    }

    // What an Image paints (PreserveAspectFit and Pad leave space around it).
    function imageRect(im: Image): rect {
        // no picture loaded (an empty source, still loading, an error): it paints nothing, so a
        // placeholder drawn in its place isn't an overlap
        if (im.status !== Image.Ready || im.paintedWidth <= 0 || im.paintedHeight <= 0) return rectOf(im, im.width / 2, im.height / 2, 0, 0)
        var pw = im.paintedWidth, ph = im.paintedHeight
        var fx = im.horizontalAlignment === Image.AlignLeft ? 0 : (im.horizontalAlignment === Image.AlignRight ? 1 : 0.5)
        var fy = im.verticalAlignment === Image.AlignTop ? 0 : (im.verticalAlignment === Image.AlignBottom ? 1 : 0.5)
        return rectOf(im, (im.width - pw) * fx, (im.height - ph) * fy, pw, ph)
    }

    // The ways a clipping item scrolls its contents: itself a Flickable (ListView, GridView, ...)
    // or holding one (ScrollView). "" when it doesn't scroll.
    function scrollAxes(it: Item): string {
        var fl = it instanceof Flickable ? it as Flickable : null
        for (var j = 0; !fl && j < it.children.length; j++) if (it.children[j] instanceof Flickable) fl = it.children[j] as Flickable
        if (!fl) return ""
        var lv = fl instanceof ListView ? fl as ListView : null
        var v = fl.contentHeight > fl.height + 1 || (lv !== null && lv.orientation === ListView.Vertical)
        var h = fl.contentWidth > fl.width + 1 || (lv !== null && lv.orientation === ListView.Horizontal)
        return (v ? "v" : "") + (h ? "h" : "")
    }

    function fontPx(f: font): real {
        return f.pixelSize > 0 ? f.pixelSize : f.pointSize * 96 / 72
    }

    // The snapshot overlap_scan.mjs analyses: every effectively visible item, parents first and
    // siblings in paint (z) order.
    function snapshot(win: Window): var {
        var top = win.contentItem.parent ? win.contentItem.parent : win.contentItem
        var nodes = []
        var stack = [{ it: top, p: -1, op: 1, clip: null, clipBy: -1, scroll: "", layer: "main", path: "" }]
        while (stack.length) {
            var e = stack.pop()
            var it = e.it as Item
            if (!it || !it.visible || it.opacity <= 0) continue
            var tn = typeName(it)
            var kind = kindOf(it, tn)
            var r = rectOf(it, 0, 0, it.width, it.height)
            var op = e.op * it.opacity
            var path = e.path ? e.path + "/" + tn : tn
            var n = { i: nodes.length, p: e.p, type: tn, name: it.objectName, path: path.split("/").slice(-6).join("/"), kind: kind,
                      x: r.x, y: r.y, w: r.width, h: r.height, op: op, vis: true, clip: e.clip, clipBy: e.clipBy, scroll: e.scroll,
                      ownClip: it.clip, layer: e.layer, layout: it.parent ? inLayout(it.parent) : false }
            if (kind === "text") {
                var t = it as Text
                var tr = textRect(t)
                n.px = tr.x; n.py = tr.y; n.pw = tr.width; n.ph = tr.height
                n.text = String(t.text).replace(/<[^>]*>/g, "").slice(0, 60)
                n.elide = t.elide !== Text.ElideNone; n.wrap = t.wrapMode !== Text.NoWrap
                // the font size in window pixels, as the painted rectangle is (app zoom scales both)
                n.truncated = t.truncated; n.lines = t.lineCount; n.fpx = fontPx(t.font) * scaleOf(t)
            } else if (kind === "input") {
                var fr = inputRect(it)
                n.px = fr.x; n.py = fr.y; n.pw = fr.width; n.ph = fr.height
            } else if (kind === "image") {
                var ir = imageRect(it as Image)
                n.px = ir.x; n.py = ir.y; n.pw = ir.width; n.ph = ir.height
            } else if (kind === "rect") {
                var rc = it as Rectangle
                n.fill = rc.color.a > 0.02 || (rc.border.width > 0 && rc.border.color.a > 0.02)
            }
            nodes.push(n)
            var clip = e.clip, clipBy = e.clipBy, scroll = e.scroll
            if (it.clip) {
                // a scroll viewport cuts its contents off by design, but only along the ways it
                // scrolls ("v", "h" or "vh"); a side cut in a vertical list is still a defect. Each
                // clip edge remembers which item imposes it, so a non-scrolling clip inside a
                // viewport doesn't turn the viewport's own cuts into defects (or the reverse).
                var axes = scrollAxes(it)
                clip = Overlap.clipWith(clip, { x: r.x, y: r.y, w: r.width, h: r.height }, Overlap.axisEdges(axes), n.i)
                clipBy = n.i
                for (var a = 0; a < axes.length; a++) if (scroll.indexOf(axes[a]) < 0) scroll += axes[a]
                if (!clip) continue
            }
            // children in paint order: by z, then declaration order; pushed reversed for the stack
            var kids = []
            for (var j = 0; j < it.children.length; j++) kids.push({ c: it.children[j], k: j })
            kids.sort((a, b) => (a.c.z - b.c.z) || (a.k - b.k))
            var isOverlay = tn === "Overlay"
            for (var k = kids.length - 1; k >= 0; k--) {
                stack.push({ it: kids[k].c, p: n.i, op: op, clip: clip, clipBy: clipBy, scroll: scroll,
                             layer: isOverlay ? "popup:" + kids[k].k : e.layer, path: path })
            }
        }
        return { window: { w: win.width, h: win.height }, nodes: nodes }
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

    // Scan a window; log the report; with dir, save the window and the marked window.
    function scan(win: Window, name: string, dir: string, extra: var): var {
        var started = Date.now()
        var snap = snapshot(win)
        var opts = Object.assign({ allow: Overlap.ALLOW }, extra || {})
        var res = Overlap.analyze(snap, opts)
        var report = { name: name, window: snap.window, theme: extra && extra.theme ? extra.theme : "", ms: Date.now() - started,
                       nodes: res.nodes, live: res.live, counts: res.counts, findings: res.findings,
                       allowed: res.allowed.map(f => ({ kind: f.kind, a: f.aDesc, b: f.bDesc, reason: f.reason })) }
        console.warn("OVERLAP", name, JSON.stringify(report))
        if (extra && extra.dump) console.warn("OVERLAPSNAP", name, JSON.stringify(snap))
        if (!dir) return report
        var top = win.contentItem.parent ? win.contentItem.parent : win.contentItem
        var base = dir.replace(/\/$/, "") + "/overlap-" + name
        top.grabToImage(r => {
            r.saveToFile(base + ".png")
            if (!res.findings.length) return
            var marks = res.findings.map(f => {
                var local = top.mapFromItem(null, f.rect.x - 2, f.rect.y - 2, f.rect.w + 4, f.rect.h + 4)
                return mark.createObject(top, { x: local.x, y: local.y, width: local.width, height: local.height,
                                                edge: f.severity === "error" ? "#ff00ff" : "#ff9900" })
            })
            top.grabToImage(m => { m.saveToFile(base + "-marked.png"); marks.forEach(o => o.destroy()) })
        })
        return report
    }
}
