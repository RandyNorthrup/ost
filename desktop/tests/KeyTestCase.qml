// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest

// What the keyboard tests of TASK-0857 share: where the focus is, by the
// focused item's accessible name (or its objectName), with Fluent's outline
// on it; and items found by name in a file that has no ids to reach.
//
// on() and tabs() want Fluent's outline: a child of the focused item, 2 px
// and nothing inside. For a stop that shows its focus another way, or a
// stand-in, use onStop().
//
// Every test function is guarded against script errors by init(). A test case
// with an init() of its own calls guard() first in it, and one with a cleanup()
// of its own calls guarded() in that; without guard() each function fails.
TestCase {
    id: walk
    when: windowShown
    /// Any item of the window under test.
    property Item scene: walk.parent

    function focused() { return scene.Window.activeFocusItem }
    function focusName() {
        const a = focused()
        return !a ? "" : String(a.Accessible.name) || a.objectName
    }
    /// The outline of `it`, if it has one: 2 px and nothing inside.
    function outline(it) {
        for (const c of it.children)
            if (c.border && c.border.width === 2 && c.color.a === 0) return c
        return null
    }
    /// The contrast of two colours (WCAG): 1 to 21.
    function contrast(one, other) {
        const light = c => {
            const f = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)
            return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        }
        const a = light(Qt.color(one)), b = light(Qt.color(other))
        return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
    }
    /// Whether the outline of what has the focus stands out from the fill it
    /// is drawn on, 3:1 or more (WCAG 1.4.11): white on High contrast's light
    /// blue or on a white button doesn't.
    function ringSeenOn(fill) {
        const ratio = contrast(outline(focused()).border.color, fill)
        verify(ratio >= 3, "the outline of \"" + focusName() + "\" on " + fill + ": " + ratio.toFixed(1) + " to 1")
    }
    /// An outline (a border of 2 px) as drawn against what it lies on, also as
    /// drawn: what is right inside it, or right outside one that goes
    /// `around` its control.
    function drawnContrast(ring, around, what) {
        const all = scene.Window.contentItem
        let at = null
        // (Once it's drawn where it is: a dialog that just opened may still
        // move. In a window's middle it can lie on half a pixel: the second
        // one is the outline's either way.)
        tryVerify(() => {
            const p = ring.mapToItem(all, 0, 0), img = grabImage(all)
            at = x => img.pixel(Math.floor(p.x) + x, Math.round(p.y + ring.height / 2))
            return Qt.colorEqual(at(1), ring.border.color)
        }, 1000, what + ": its outline is drawn")
        return contrast(at(1), at(around ? -2 : 4))
    }
    /// The icons and texts of `it` that stand out less than 3 to 1 from the
    /// fill drawn behind them (read at its left edge, inside an outline; a
    /// text's above its letters). One on a tile of its own isn't on that fill.
    function faintInk(it) {
        const all = scene.Window.contentItem, p = it.mapToItem(all, 0, 0), out = []
        const fill = grabImage(all).pixel(Math.ceil(p.x) + 3, Math.round(p.y + (it.font !== undefined ? 2 : it.height / 2)))
        const go = i => {
            if (!i.visible || i.opacity === 0 || i !== it && i.border && i.color.a > 0.5) return
            const ink = i.color === undefined ? "" : i.font !== undefined ? i.text : i.sourceSize !== undefined ? i.name : ""
            if (ink && contrast(i.color, fill) < 3) out.push(ink + " " + contrast(i.color, fill).toFixed(1))
            for (const c of i.children) go(c)
        }
        go(it)
        return out
    }
    /// The focus is on `name`, and shows.
    function on(name, why) {
        tryVerify(() => focusName() === name, 1000, (why ? why + ": " : "") + "on \"" + name + "\"")
        const ring = outline(focused())
        verify(ring && ring.visible, "\"" + name + "\" shows the focus outline")
    }
    /// The focus is on the item of this objectName (a stand-in's stop).
    function onStop(name, why) {
        tryVerify(() => focusName() === name, 1000, (why ? why + ": " : "") + "on " + name)
    }
    /// Tab from here goes through these, in order.
    function tabs(names) {
        for (const n of names) { keyClick(Qt.Key_Tab); on(n, "Tab") }
    }
    /// The shown items under `from` named `name` (of `role`, if given).
    function named(from, name, role) {
        const out = []
        const go = it => {
            if (!it || !it.visible) return
            if (it.Accessible.name === name && (role === undefined || it.Accessible.role === role)) out.push(it)
            for (const c of it.children) go(c)
        }
        go(from)
        return out
    }
    /// What no test may see: script errors, and a Tab stop taken off what
    /// has the focus (Qt refuses).
    readonly property var faults: /TypeError|ReferenceError|Unable to assign|Cannot assign|is not a function|Cannot set activeFocusOnTab/
    property bool _guard: false
    /// From here to the function's end a warning that matches fails it.
    function guard(pattern) { failOnWarning(pattern || faults); _guard = true }
    function guarded() {
        const was = _guard
        _guard = false
        verify(was, "the test case's own init() calls guard()")
    }
    function init() { guard() }
    function cleanup() { guarded() }
}
