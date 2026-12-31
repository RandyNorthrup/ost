// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "key_press.mjs" as KeyPress

// Something drawn by hand that a click presses, by keyboard as by mouse
// (TASK-0857.03): a Tab stop with the focus ring, pressed once by Enter,
// Return or Space, with a role and a name. What it looks like is the
// caller's: its colour, radius and what lies in it.
// `KeyStop { th: dlg.th; label: qsTr("Close"); width: 32; height: 32; onClicked: dlg.close(); FluentIcon { … } }`
// Another role: `Accessible.role: Accessible.CheckBox` where it's used.
Rectangle {
    id: stop
    required property Theme th
    /// Its name for a screen reader.
    property string label
    /// Off, it is no stop and takes neither click nor key.
    property bool enabledState: true
    readonly property bool hovered: hover.hovered
    /// While clicked() runs: the mouse (or a finger) pressed it, no key and no
    /// screen reader. (A list opened by the mouse leaves the keyboard alone.)
    property bool byMouse: false
    signal clicked()
    color: "transparent"
    // (Or while it has the focus: Qt keeps the active focus item a stop, so
    // one turned off by its own press goes once the focus moves on.)
    activeFocusOnTab: stop.enabledState || stop.activeFocus
    Keys.onReturnPressed: e => { if (KeyPress.acts(e, stop.enabledState)) stop.clicked() }
    Keys.onEnterPressed: e => { if (KeyPress.acts(e, stop.enabledState)) stop.clicked() }
    Keys.onSpacePressed: e => { if (KeyPress.acts(e, stop.enabledState)) stop.clicked() }
    HoverHandler { id: hover; enabled: stop.enabledState; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: stop.enabledState; onTapped: { stop.byMouse = true; stop.clicked(); stop.byMouse = false } }
    FocusRing { th: stop.th; radius: stop.radius + 2 }
    Accessible.role: Accessible.Button
    Accessible.name: stop.label
    Accessible.focusable: stop.enabledState
    Accessible.onPressAction: if (stop.enabledState) stop.clicked()
}
