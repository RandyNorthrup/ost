// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "hover_bar.js" as HoverPlace

// Fluent's safe zone for the message hover bar (useSafeZoneArea; Teams'
// hover bar, 318259 `Xc`; TASK-0645, TASK-0852). When the pointer leaves a
// message's bubble while its bar is up, the zone holds that bar, and keeps
// the bar of the message it then crosses down, while the pointer stays in
// the triangle from where it left to the bar (HoverPlace.inSafeZone), for
// at most 1500 ms (Fluent's timeout). Anywhere else, at once, it lets go.
// The bubbles (BubbleHover) tell it where the pointer comes in and goes
// out; the message list calls track() as the pointer moves, but only while
// the zone holds a bar: otherwise a move costs nothing more.
QtObject {
    id: zone
    /// The message whose bar the zone holds, "" when none.
    property string holding: ""
    property real exitX: 0
    property real exitY: 0
    property rect barRect: Qt.rect(0, 0, 0, 0)
    property Timer timeout: Timer { interval: 1500; onTriggered: zone.end() }
    // The bubble the pointer just came into, and where (scene): a move's
    // coming into one bubble reaches us before its leaving another, so the
    // zone can judge that move as it begins.
    property string enteredId: ""
    property point enteredAt: Qt.point(0, 0)

    /// The pointer came into `id`'s bubble at `p` (scene coordinates).
    function entered(id, p) {
        if (holding === id) {
            end()
        } else if (holding !== "") {
            track(p)
        } else {
            enteredId = id
            enteredAt = p
        }
    }
    /// The pointer left `id`'s bubble from `exit` (the last place it was on
    /// it, scene coordinates) while its `bar` was up.
    function begin(id, exit, bar) {
        const into = enteredId !== "" && enteredId !== id
        const at = enteredAt
        enteredId = ""
        if (!bar || !bar.visible) return
        const r = bar.mapToItem(null, 0, 0, bar.width, bar.height)
        exitX = exit.x; exitY = exit.y
        barRect = Qt.rect(r.x, r.y, r.width, r.height)
        holding = id
        timeout.restart()
        if (into) track(at)
    }
    /// The pointer is at `p` (scene coordinates).
    function track(p) {
        if (holding !== "" && !HoverPlace.inSafeZone(p.x, p.y, exitX, exitY, barRect.x, barRect.y, barRect.width, barRect.height))
            end()
    }
    function end() {
        timeout.stop()
        holding = ""
    }
}
