// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// The open chat's messages couldn't load (issue #671): why (the cause first,
// as the status bar says it), when they're asked for again by themselves,
// and Retry. With nothing shown, in the middle of the pane; over a timeline
// kept from an earlier visit (which stays), a bar at its top.
Item {
    id: root
    /// The window's theme (the conversation's).
    required property Theme th
    /// The cause (chatBackend.messagesError); nothing shows while empty.
    property string error: ""
    /// When the automatic retry is due (ms since the epoch; 0: none).
    property real retryAt: 0
    /// Messages are shown (a kept timeline): the bar, not the middle.
    property bool overMessages: false
    signal retry()
    visible: error.length > 0

    property real now: Date.now()
    Timer {
        running: root.visible && root.retryAt > 0
        interval: 1000; repeat: true; triggeredOnStart: true
        onTriggered: root.now = Date.now()
    }
    readonly property int secondsLeft: retryAt > 0 ? Math.max(0, Math.ceil((retryAt - now) / 1000)) : -1
    readonly property string retryText: secondsLeft < 0 ? ""
        : secondsLeft >= 60 ? qsTr("Trying again in %1:%2").arg(Math.floor(secondsLeft / 60)).arg((secondsLeft % 60 < 10 ? "0" : "") + (secondsLeft % 60))
        : qsTr("Trying again in %1 s").arg(secondsLeft)

    // A button (TASK-0871): a Tab stop (a click doesn't take the focus),
    // pressed by Space, Enter or Return, with Fluent's focus ring for the
    // keyboard's focus only (visualFocus: Tab, Shift+Tab or a shortcut).
    component RetryButton: AbstractButton {
        id: rb
        required property Theme th
        signal activated()
        text: qsTr("Retry")
        implicitWidth: retryLabel.implicitWidth + 24; implicitHeight: 32
        focusPolicy: Qt.TabFocus
        hoverEnabled: true
        onClicked: rb.activated()
        Keys.onReturnPressed: rb.activated()
        Keys.onEnterPressed: rb.activated()
        background: Rectangle {
            radius: 4
            color: rb.hovered ? rb.th.brandHover : rb.th.brandFill
            // Fluent's focus ring: 2 px, inside the button's edge.
            Rectangle {
                visible: rb.visualFocus
                anchors.fill: parent; radius: parent.radius
                color: "transparent"; border.width: 2; border.color: rb.th.pick("#000000", "#FFFFFF", "#FFFFFF")
            }
        }
        contentItem: Text {
            id: retryLabel
            textFormat: Text.PlainText
            text: rb.text
            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
            font.family: rb.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: rb.th.textOnBrand
        }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        Accessible.role: Accessible.Button
        Accessible.name: rb.text
    }

    // Nothing shown: in the middle of the pane.
    Column {
        visible: !root.overMessages
        anchors.centerIn: parent
        width: Math.min(parent.width - 40, 480)
        spacing: 8
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: qsTr("Couldn't load messages")
            lineHeight: 22; lineHeightMode: Text.FixedHeight
            font.family: root.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.th.text
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: root.error + (root.retryText ? "\n" + root.retryText : "")
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary
        }
        Item { width: 1; height: 4 }
        RetryButton { anchors.horizontalCenter: parent.horizontalCenter; th: root.th; onActivated: root.retry() }
    }

    // Over a kept timeline: a bar at its top.
    Rectangle {
        visible: root.overMessages
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: barRow.implicitHeight + 16
        color: root.th.redBackground1
        border.color: root.th.stroke; border.width: root.th.highContrast ? 1 : 0
        Row {
            id: barRow
            anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; leftMargin: 16; rightMargin: 16 }
            spacing: 12
            Text {
                width: parent.width - barRetry.width - parent.spacing
                anchors.verticalCenter: parent.verticalCenter
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: qsTr("Couldn't refresh this chat: %1").arg(root.error) + (root.retryText ? ". " + root.retryText : "")
                lineHeight: 20; lineHeightMode: Text.FixedHeight
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text
            }
            RetryButton { id: barRetry; anchors.verticalCenter: parent.verticalCenter; th: root.th; onActivated: root.retry() }
        }
    }
}
