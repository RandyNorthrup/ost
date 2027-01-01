// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest

// A TestCase that measures whether what is drawn can be read: each text and
// icon that shows in an item against what it lies on, read from a picture of
// it. The colour most of a text's place has is what it lies on, and the one
// that stands out most from that is its ink. An icon's picture comes from
// OST's Rust side, which a QML test hasn't got: the fill is read where it
// lies, its ink is the colour it asks for. 4.5 to 1 for a text, 3 to 1 for an
// icon (WCAG 1.4.3, 1.4.11). Used by the tests of High contrast (TASK-1309).
TestCase {
    /// OST's looks, for a test's rows: its name, dark, highContrast.
    readonly property var themes: [["High contrast", true, true], ["dark", true, false], ["light", false, false]]

    function contrast(one, other) {
        const f = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)
        const light = c => 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        const a = light(one), b = light(other)
        return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
    }
    /// What is drawn at the place of `it` in `img`, a picture of `all` (an
    /// item that lies in the window itself, or the window's own): its
    /// ink against what it lies on.
    function drawn(img, all, it) {
        const p = it.mapToItem(all, 0, 0), seen = {}
        if (it.font === undefined) return contrast(it.color, img.pixel(Math.round(p.x + it.width / 2), Math.round(p.y + it.height / 2)))
        // (The first 60 px of its lines are enough, and quick.)
        const from = p.x + (it.horizontalAlignment === Text.AlignHCenter ? Math.max(0, (it.width - it.contentWidth) / 2) : 0)
        const right = Math.min(all.width, p.x + it.width, from + 60), bottom = Math.min(all.height, p.y + Math.min(it.height, 20))
        for (let y = Math.ceil(p.y); y < Math.floor(bottom); y++)
            for (let x = Math.ceil(from); x < Math.floor(right); x++) {
                const c = img.pixel(x, y), key = String(c)
                if (seen[key]) seen[key].n++; else seen[key] = { n: 1, c: c }
            }
        const colours = Object.keys(seen).map(k => seen[k]).sort((a, b) => b.n - a.n)
        return colours.length ? Math.max(...colours.map(s => contrast(s.c, colours[0].c))) : 0
    }
    /// Every text and icon that shows in `root`, as {what, text, item}. (A
    /// Controls button's own text is a name, its content is what shows; what
    /// can't be used now needs no contrast, WCAG 1.4.3; what is scrolled out
    /// of `root` doesn't show.)
    function parts(root) {
        const out = []
        const go = it => {
            if (!it.visible || !it.enabled || it.opacity === 0 || it.width <= 0) return
            const p = it.mapToItem(root, it.width / 2, it.height / 2)
            if (!root.contains(p) && it.children.length === 0) return
            // (A line between two links, "|", is only an ornament.)
            if (it.font !== undefined && it.contentItem === undefined && it.text && it.text.trim() !== "|") out.push({ what: it.text, text: true, item: it })
            // (A file type's picture, ft-*, has colours of its own.)
            else if (it.sourceSize !== undefined && it.name && it.color !== undefined && it.name.indexOf("ft-") !== 0) out.push({ what: "icon " + it.name, text: false, item: it })
            // (A person's picture has colours of its own.)
            if (it.photoId === undefined) for (const c of it.children) go(c)
        }
        go(root)
        return out
    }
    /// What in `root` can't be read, as "what ratio", in one line; the parts
    /// named in `expected` have to be among those measured.
    function faint(root, expected) {
        // (All of the window: grabImage cuts an item out at its own x and y,
        // which are right only for one that lies in the window itself.)
        let win = root
        while (win.parent) win = win.parent
        const img = grabImage(win), all = parts(root), out = []
        for (const e of expected || []) verify(all.some(p => p.what === e), "\"" + e + "\" shows, among " + all.map(p => p.what).join(", "))
        for (const p of all) {
            const ratio = drawn(img, win, p.item)
            if (ratio < (p.text ? 4.5 : 3)) out.push(p.what + " " + ratio.toFixed(1))
        }
        return out.join(", ")
    }
    /// The first item that shows in `root` and passes `test`.
    function find(root, test) {
        const go = it => {
            if (!it.visible) return null
            if (test(it)) return it
            for (const c of it.children) { const f = go(c); if (f) return f }
            return null
        }
        return go(root)
    }
    /// The view in ../qml/`file`, made in `stage` with `props`.
    property Item stage
    function make(file, props) {
        const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + file))
        compare(c.status, Component.Ready, c.errorString())
        const v = createTemporaryObject(c, stage, props)
        verify(v)
        return v
    }
    /// The text in `root` that shows `words`.
    function text(root, words) {
        const it = find(root, i => i.font !== undefined && typeof i.text === "string" && i.text.replace(/<[^>]*>/g, "") === words)
        verify(it, "\"" + words + "\" shows")
        return it
    }
    /// The fills a row draws, itself and beside its texts.
    function drawnFills(it) { return [it, ...it.children].filter(i => i.visible && i.color !== undefined && i.radius !== undefined).map(i => String(i.color)) }
    /// Nothing that shows in `it` is faint with the pointer on it, at x, y
    /// or in its middle; the pointer lights it (High contrast's #1AEBFF).
    function readable(it, expected, x, y) {
        // (A popup's rows get their places with its first picture.)
        waitForRendering(stage, 200)
        mouseMove(it, 1, 1)
        mouseMove(it, x === undefined ? it.width / 2 : x, y === undefined ? it.height / 2 : y)
        waitForRendering(stage, 200)
        tryVerify(() => drawnFills(it).indexOf("#1aebff") >= 0, 1000, "the pointer lights it")
        waitForRendering(stage, 200)
        compare(faint(it, expected), "", (expected || []).join(", ") + " under the pointer")
    }
    function button(root, name) {
        const it = find(root, i => i.Accessible && i.Accessible.role === Accessible.Button && i.Accessible.name === name)
        verify(it, name)
        return it
    }
}
