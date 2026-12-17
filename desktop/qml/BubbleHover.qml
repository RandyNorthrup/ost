// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The pointer over a message's bubble: Teams' region for its hover bar
// (TASK-0852; it was the message's whole row). Put it in the bubble. When
// the pointer leaves while the message's bar is up, `zone` (SafeZone) holds
// that bar while the pointer heads for it; back on the bubble, it's the
// hover's again. Nothing runs as the pointer moves over the bubble: only as
// it comes in and goes out (a HoverHandler's point, as the hover ends, is
// the last place it was on the bubble).
HoverHandler {
    id: hover
    property string messageId: ""
    property SafeZone zone: null
    /// The message's hover bar, while it's made.
    property Item bar: null
    onHoveredChanged: {
        if (!zone) return
        if (hovered) zone.entered(messageId, point.scenePosition)
        else if (bar && bar.visible) zone.begin(messageId, point.scenePosition, bar)
    }
}
