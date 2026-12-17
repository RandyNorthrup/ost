// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// OST's status line (Main.qml's statusBar: "Loading…", "Saving…", an
// error), 24 px while there's text, nothing otherwise. It takes layout
// space under the app banners at the top, as Teams' app-level banners do
// (TASK-0854): views anchor below it, so it never covers a scrolled page's
// last lines.
//
// API (shared with #671, which decides what goes in the line):
//   text         what it says; "" hides it (height 0)
//   kind         "error" (Teams' error tint, the text in danger red; the
//                default) or "info" (neutral, the text in secondary)
//   dismissible  shows a 16 px dismiss button at the right (a Tab stop;
//                Enter or Space presses it; Accessible "Dismiss")
//   dismissRequested()  the button was pressed (the owner clears `text`)
Rectangle {
    id: root
    property string text: ""
    property string kind: "error"
    property bool dismissible: false
    signal dismissRequested()
    /// The window's theme (Main.qml's), handed in.
    required property Theme th
    readonly property bool error: root.kind !== "info"
    height: root.text ? 24 : 0
    visible: height > 0
    color: root.error ? root.th.unreadTint : root.th.pick("#F5F5F5", "#292929", "#000000")
    Text {
        x: 12; anchors.verticalCenter: parent.verticalCenter
        width: (root.dismissible ? dismiss.x - 8 : parent.width - 12) - x; elide: Text.ElideRight
        textFormat: Text.PlainText
        text: root.text
        font.family: root.th.font; font.pixelSize: root.th.small
        color: root.error ? root.th.danger : root.th.textSecondary
    }
    // The dismiss button: a Tab stop (a click doesn't take the focus),
    // Space or Enter presses it, and Fluent's focus ring shows for the
    // keyboard only (visualFocus: Tab, Shift+Tab or a shortcut).
    AbstractButton {
        id: dismiss
        objectName: "dismissButton"
        visible: root.dismissible
        anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
        width: 20; height: 20
        padding: 0
        focusPolicy: Qt.TabFocus
        hoverEnabled: true
        text: qsTr("Dismiss")
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Dismiss")
        Keys.onReturnPressed: root.dismissRequested()
        Keys.onEnterPressed: root.dismissRequested()
        onClicked: root.dismissRequested()
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        background: Rectangle {
            radius: 4
            color: dismiss.hovered ? root.th.hover : "transparent"
            // Fluent's focus ring: 2 px, inside the button's edge.
            Rectangle {
                objectName: "focusRing"
                visible: dismiss.visualFocus
                anchors.fill: parent; radius: parent.radius
                color: "transparent"; border.width: 2; border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
            }
        }
        contentItem: Item {
            FluentIcon { anchors.centerIn: parent; name: "dismiss-16"; size: 16; color: root.th.textSecondary }
        }
    }
}
