// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "key_press.mjs" as KeyPress

// Retry and Cancel for a channel's post or reply whose delete was refused
// (TASK-1253), beside its DeleteFailedNotice. As Teams 26334's code has them
// (70380 `eU`, not seen live): a reply's are two small icons at the end of
// its header row, after Edited and the saved mark; a post's stand with their
// words in its action bar ("post-message-actions"), 48 tall under the post
// with a hairline on top. Transparent, RedForeground3; the pointer turns an
// icon to its filled glyph and, but for the post's Retry, to the brand color.
Item {
    id: root
    required property Theme th
    /// The view's MessageHost, which deletes again or gives the delete up.
    required property var host
    required property string messageId
    /// A reply's (its two icons), else a post's (its bar, as wide as the card
    /// and after the post in its column).
    property bool inHeader: false
    /// Where a reply's status line ends: in a narrow window the icons keep
    /// off it, as far as the card goes.
    property real lineEnd: 0
    x: inHeader ? Math.min(parent.width - width, Math.max(parent.width - 18 - width, lineEnd + 8)) : 0
    width: inHeader ? row.width : parent.width
    height: inHeader ? 24 : 48

    // Pressed from the keyboard they go, and the focus stays in their place,
    // as in a browser: Tab goes on from there, and a delete refused again has
    // it on Retry. (The stop before could be the box's Send.) While they are
    // gone no key acts.
    component Action: Item {
        id: action
        required property Theme th
        required property bool small
        required property string icon
        required property string label
        property color hoverColor: action.th.brand
        readonly property color ink: hover.hovered ? action.hoverColor : action.th.redForeground3
        signal clicked()
        function press(e) { if (KeyPress.acts(e, action.visible)) action.clicked() }
        width: small ? 24 : Math.max(96, content.implicitWidth + 24)
        height: small ? 24 : 32
        Row {
            id: content
            anchors.centerIn: parent; spacing: 6
            FluentIcon { anchors.verticalCenter: parent.verticalCenter; size: 20; name: hover.hovered ? action.icon + "-filled" : action.icon; color: action.ink }
            Text {
                visible: !action.small
                anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: action.label
                font.family: action.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                color: action.ink
            }
        }
        Rectangle {
            visible: action.activeFocus
            anchors.fill: parent; radius: 4; color: "transparent"
            border.width: 2; border.color: action.th.focusRing(null)
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        // (The click isn't the post's behind it as well: TASK-1217.)
        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: action.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => action.press(e)
        Keys.onEnterPressed: e => action.press(e)
        Keys.onSpacePressed: e => action.press(e)
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: action.clicked()
    }

    Rectangle { visible: !root.inHeader; width: parent.width; height: 1; color: root.th.bgDisabled }
    Row {
        id: row
        y: root.inHeader ? 0 : 8.5
        spacing: root.inHeader ? 8 : 10
        Action {
            th: root.th; small: root.inHeader
            icon: "arrow-clockwise-20"; label: qsTr("Retry", "messaging:k9rgeysck")
            hoverColor: root.inHeader ? root.th.brand : root.th.redForeground3
            onClicked: root.host.deleteRequested(root.messageId)
        }
        Action {
            th: root.th; small: root.inHeader
            icon: "dismiss-20"; label: qsTr("Cancel", "messaging:k9vfrtgvg")
            onClicked: root.host.cancelDelete(root.messageId)
        }
    }
}
