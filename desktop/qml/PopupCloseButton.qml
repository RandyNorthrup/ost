// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// A popover's Close (the RSVP popover's, TASK-0863): Teams' 32 px button with
// its 20 px dismiss glyph. A Tab stop (a click doesn't take the focus),
// pressed by Space, Enter or Return, Accessible role Button named "Close",
// with Fluent's 2 px focus ring for the keyboard's focus only (visualFocus:
// Tab, Shift+Tab or a shortcut). Its popover keeps Escape.
AbstractButton {
    id: cb
    required property Theme th
    implicitWidth: 32; implicitHeight: 32
    focusPolicy: Qt.TabFocus
    hoverEnabled: true
    Keys.onReturnPressed: cb.clicked()
    Keys.onEnterPressed: cb.clicked()
    background: Rectangle {
        radius: 4
        color: cb.hovered ? cb.th.rowHover : "transparent"
        Rectangle {
            objectName: "focusRing"
            visible: cb.visualFocus
            anchors.fill: parent; radius: parent.radius
            color: "transparent"; border.width: 2; border.color: cb.th.pick("#000000", "#FFFFFF", "#FFFFFF")
        }
    }
    contentItem: Item {
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: cb.th.textSecondary }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    Accessible.role: Accessible.Button
    Accessible.name: qsTr("Close")
}
