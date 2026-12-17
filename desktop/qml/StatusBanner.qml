// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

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
//   dismissible  shows a 16 px dismiss button at the right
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
    Rectangle {
        id: dismiss
        visible: root.dismissible
        anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
        width: 20; height: 20; radius: 4
        color: dismissHover.hovered ? root.th.hover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-16"; size: 16; color: root.th.textSecondary }
        HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.dismissRequested() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Dismiss")
        Accessible.onPressAction: root.dismissRequested()
    }
}
