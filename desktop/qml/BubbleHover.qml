// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The pointer over a message's bubble: Teams' region for its hover bar
// (TASK-0852; it was the message's whole row). Put it in the bubble. When
// the pointer leaves while the message's bar is up, `zone` (SafeZone) holds
// that bar while the pointer heads for it; back on the bubble, it's the
// hover's again.
HoverHandler {
    id: hover
    property string messageId: ""
    property SafeZone zone: null
    /// The message's hover bar, while it's made.
    property Item bar: null
    // Where the pointer last was on the bubble (scene): where it left.
    property point last: Qt.point(0, 0)
    // (Over another message's bubble while the zone holds a bar: whether
    // the pointer is still heading for that bar, at once, so this bubble's
    // own bar shows in the same frame when it isn't.)
    onPointChanged: if (hovered) { last = point.scenePosition; if (zone && zone.holding !== "" && zone.holding !== messageId) zone.track(last) }
    onHoveredChanged: {
        if (!zone) return
        if (hovered) {
            last = point.scenePosition
            if (zone.holding === messageId) zone.end()
            else if (zone.holding !== "") zone.track(last)
        } else if (bar && bar.visible) {
            zone.begin(messageId, last, bar)
        }
    }
}
