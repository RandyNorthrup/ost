// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// OST's status line (Main.qml's statusBar: "Loading…", "Saving…", an
// error), 24 px on Teams' error tint while there's text, nothing
// otherwise. It takes layout space under the app banners at the top, as
// Teams' app-level banners do (TASK-0854): views anchor below it, so it
// never covers a scrolled page's last lines.
Rectangle {
    id: root
    property string text: ""
    /// The window's theme (Main.qml's), handed in.
    required property Theme th
    height: root.text ? 24 : 0
    visible: height > 0
    color: root.th.unreadTint
    Text {
        x: 12; anchors.verticalCenter: parent.verticalCenter
        width: parent.width - 24; elide: Text.ElideRight
        textFormat: Text.PlainText
        text: root.text
        font.family: root.th.font; font.pixelSize: root.th.small
        color: root.th.danger
    }
}
