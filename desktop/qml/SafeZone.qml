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
// The message list calls track() as the pointer moves over it.
QtObject {
    id: zone
    /// The message whose bar the zone holds, "" when none.
    property string holding: ""
    property real exitX: 0
    property real exitY: 0
    property rect barRect: Qt.rect(0, 0, 0, 0)
    /// Where the pointer is (scene), as the list last saw it: a move's
    /// leaving one bubble comes after the list and the next bubble have
    /// seen it, so the zone can judge that move at once.
    property point pointer: Qt.point(-1, -1)
    property Timer timeout: Timer { interval: 1500; onTriggered: zone.end() }

    /// The pointer left `id`'s bubble at `exit` (scene coordinates) while
    /// its `bar` was up.
    function begin(id, exit, bar) {
        if (!bar || !bar.visible) return
        const r = bar.mapToItem(null, 0, 0, bar.width, bar.height)
        exitX = exit.x; exitY = exit.y
        barRect = Qt.rect(r.x, r.y, r.width, r.height)
        holding = id
        timeout.restart()
        if (pointer.x >= 0) track(pointer)
    }
    /// The pointer is at `p` (scene coordinates).
    function track(p) {
        pointer = p
        if (holding !== "" && !HoverPlace.inSafeZone(p.x, p.y, exitX, exitY, barRect.x, barRect.y, barRect.width, barRect.height))
            end()
    }
    function end() {
        timeout.stop()
        holding = ""
    }
}
