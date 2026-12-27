// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "popup_press.mjs" as Press

// Every DragHandler of the app: one that leaves a press alone that was made in
// a popup above it (popup_press.mjs, TASK-1288). A plain one takes it, also
// from the popup's own buttons and lists: scrolling a dialog moved the chat
// beneath it.
DragHandler {
    id: root
    /// (One property, no signal handler: every row of a list has one of these.)
    readonly property bool known: Press.enrol(root)
}
