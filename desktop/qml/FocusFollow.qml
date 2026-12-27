// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "focus_scroll.mjs" as FocusScroll

// Scrolls `view` to what the keyboard puts the focus on (focus_scroll.mjs), and
// again when a layout moves that, until the page is pressed or scrolled by
// hand: Qt Quick places what has changed at the next frame only, and a list
// that arrives above would push the focused row out of sight.
// A press that gives a half-hidden field or button the focus doesn't: the page
// would move under the pointer, and the release would land beside it. Lies over
// the view, so that it sees a press before what is pressed takes the focus; it
// takes nothing itself.
Item {
    id: follow
    required property Flickable view
    /// Room kept around it (a menu's rows: none).
    property real margin: 8
    parent: view
    anchors.fill: parent
    z: 1
    readonly property Item focusedItem: Window.activeFocusItem
    /// Where reveal() left the page and the focused item, while it's followed.
    property var shown: null
    /// A layout may have moved it since.
    property bool due: false
    onFocusedItemChanged: { shown = press.active ? null : FocusScroll.reveal(view, focusedItem, margin); due = shown !== null }
    PointHandler { id: press; acceptedButtons: Qt.AllButtons; onActiveChanged: if (active) follow.shown = null }
    Connections {
        target: follow.view
        function onContentHeightChanged() { follow.due = follow.shown !== null }
    }
    // (Laid out and not drawn yet: the frame shows the page where it belongs.)
    Connections {
        target: follow.Window.window
        enabled: follow.due
        function onAfterAnimating() {
            follow.due = false
            follow.shown = FocusScroll.laidOut(follow.view, follow.focusedItem, follow.shown)
        }
    }
}
