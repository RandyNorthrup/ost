// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "focus_scroll.mjs" as FocusScroll

// Scrolls `view` to what the keyboard puts the focus on (focus_scroll.mjs).
// A press that gives a half-hidden field or button the focus doesn't: the page
// would move under the pointer, and the release would land beside it. Lies over
// the view, so that it sees a press before what is pressed takes the focus; it
// takes nothing itself.
Item {
    id: follow
    required property Flickable view
    parent: view
    anchors.fill: parent
    z: 1
    readonly property Item focusedItem: Window.activeFocusItem
    onFocusedItemChanged: if (!press.active) FocusScroll.reveal(view, focusedItem)
    PointHandler { id: press; acceptedButtons: Qt.AllButtons }
}
