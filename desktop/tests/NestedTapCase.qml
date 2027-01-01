// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest

// What the nested-tap tests share (tst_nested_taps_*.qml, TASK-1235): finding
// an item, and the presses that aren't a plain click.
TestCase {
    id: tap
    when: windowShown

    /// The first item in `scope` (itself, then its children) `pred` takes.
    function find(scope, pred) {
        if (!scope) return null
        if (pred(scope)) return scope
        for (let i = 0; i < scope.children.length; ++i) {
            const f = find(scope.children[i], pred)
            if (f) return f
        }
        return null
    }
    /// The TapHandlers on `item` and on everything around it.
    function tapHandlers(item) {
        const out = []
        for (let cur = item; cur; cur = cur.parent) {
            if (!cur.resources) continue
            for (let i = 0; i < cur.resources.length; ++i) {
                if (cur.resources[i] instanceof TapHandler) out.push(cur.resources[i])
            }
        }
        return out
    }
    /// A tap by touch. On a busy machine the press alone can take longer than a
    /// long press needs (a second and more were seen), and then it's no tap:
    /// so every handler here gets a minute.
    function touchTap(item, x, y) {
        const below = i => {
            for (let k = 0; k < i.resources.length; ++k) if (i.resources[k] instanceof TapHandler) i.resources[k].longPressThreshold = 60
            for (let k = 0; k < i.children.length; ++k) below(i.children[k])
        }
        below(item)
        for (const h of tapHandlers(item)) h.longPressThreshold = 60
        const t = touchEvent(item)
        t.press(0, item, x, y).commit()
        t.release(0, item, x, y).commit()
    }
    property int framesDrawn: 0
    Connections { target: tap.Window.window; function onFrameSwapped() { tap.framesDrawn++ } }
    /// A finger's drag down (or up) by `dy`, 10 px a frame: Qt Quick hands on
    /// only the last of the moves that come within one frame. On a busy
    /// machine that can be all of them, and then nothing scrolls.
    function fingerDrag(item, x, y, dy) {
        const t = touchEvent(item), steps = Math.abs(dy) / 10
        t.press(0, item, x, y).commit()
        for (let i = 1; i <= steps; ++i) {
            const before = framesDrawn
            t.move(0, item, x, y + dy * i / steps).commit()
            tryVerify(() => framesDrawn > before, 5000, "the move's frame")
        }
        t.release(0, item, x, y + dy).commit()
    }
    /// A press held until every handler that took it calls it a long one, then
    /// let go. (Their own signal, not `timeHeld`: on a busy machine the time
    /// can be up before the handler's timer has run, and it's a tap after all.)
    function longPress(item, x, y, button = Qt.LeftButton) {
        const hs = tapHandlers(item)
        const saved = hs.map(h => h.longPressThreshold)
        const held = hs.map(() => false)
        const noted = hs.map((h, i) => () => { held[i] = true })
        for (let i = 0; i < hs.length; ++i) { hs[i].longPressThreshold = 0.01; hs[i].longPressed.connect(noted[i]) }
        try {
            mousePress(item, x, y, button)
            verify(hs.some(h => h.pressed), "a handler took the press")
            tryVerify(() => hs.every((h, i) => !h.pressed || held[i]), 5000, "it became a long press")
            mouseRelease(item, x, y, button)
        } finally {
            for (let i = 0; i < hs.length; ++i) { hs[i].longPressThreshold = saved[i]; hs[i].longPressed.disconnect(noted[i]) }
        }
    }
    function dragAway(item, x, y, dx, dy, button = Qt.LeftButton) {
        mousePress(item, x, y, button)
        mouseMove(item, x + dx, y + dy)
        mouseRelease(item, x + dx, y + dy, button)
    }
}
