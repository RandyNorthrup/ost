pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Teams' forward card (forward-message-card, measured in the client's
// forward dialog): white, a 1 px NeutralStroke1 border with a 4 px left
// edge, radius 4, padding 12. The header has the forward arrow (16), the
// original sender's avatar (20), their name and the original's date and time
// (12 px, NeutralForeground3). Under it is the original's text (14/20). The
// time links to the original ("Go to original message").
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property var forward
    property real maxWidth: 535
    signal openOriginal()
    readonly property string stamp: forward && forward.arrival_ms ? root.th.dateTime(new Date(forward.arrival_ms)) : ""
    // The header ends at 68 + name + 9 + time; the card 12 px after its
    // widest line.
    readonly property real headerRight: 68 + nameText.implicitWidth + 9 + timeText.implicitWidth
    width: Math.min(maxWidth, Math.max(headerRight, 16 + bodyText.implicitWidth) + 12)
    height: 40 + Math.max(20, bodyText.implicitHeight) + 13
    radius: 4
    color: root.th.surface
    border.color: root.th.stroke
    Rectangle { x: 0; y: 0; width: 4; height: parent.height; color: root.th.stroke; radius: 4 }
    Rectangle { x: 2; y: 0; width: 2; height: parent.height; color: root.th.stroke }
    FluentIcon { x: 16; y: 14; name: "arrow-forward-16"; size: 16; color: root.th.textStrong }
    Avatar {
        x: 40; y: 12; size: 20
        name: root.forward ? root.forward.sender_name : ""
        photoId: root.forward ? root.forward.sender_mri : ""
    }
    Text {
        id: nameText
        x: 68; y: 14; height: 16; verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText
        text: root.forward ? root.forward.sender_name : ""
        font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.textSecondary
    }
    Text {
        id: timeText
        x: nameText.x + nameText.implicitWidth + 9; y: 14; height: 16; verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText
        text: root.stamp
        // A link to the original (Teams: underlined, BrandForeground2).
        font.family: root.th.font; font.pixelSize: root.th.small; font.underline: true; color: root.th.brandForeground2
        HoverHandler { id: timeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.openOriginal() }
        Accessible.role: Accessible.Link
        Accessible.name: qsTr("Go to original message")
    }
    Text {
        id: bodyText
        x: 16; y: 40
        width: Math.min(implicitWidth, root.maxWidth - 32)
        // Links as in the chat (MessageText).
        text: !root.forward ? "" : root.forward.deleted ? "<i>" + qsTr("This message was deleted.") + "</i>" : root.th.linkCss(root.th.link, true) + (root.forward.html || root.th.esc(root.forward.text))
        textFormat: Text.RichText
        wrapMode: Text.Wrap
        lineHeight: 20; lineHeightMode: Text.FixedHeight
        font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.text
    }
    Accessible.role: Accessible.Grouping
    Accessible.name: qsTr("Begin Reference, %1, %2, %3, End reference").arg(forward ? forward.text : "").arg(forward ? forward.sender_name : "").arg(stamp)
}
