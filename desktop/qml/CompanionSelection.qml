pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Effects

// Teams' "How would you like to join on this device?" (CallingCompanion-
// SelectionScreen, calling-app bundle; Teams 26304, TASK-0408): what the
// "Meeting join" window shows instead of the pre-join when this account is
// already in the meeting (or call) on another device, from the other-device
// banner's Join call or any other join of that meeting.
// - Add this device ("Join without audio on this device and keep your other
//   devices in the meeting."): Teams joins at once with no audio either way
//   and the camera off (joinCall {outgoingAudio, outgoingVideo,
//   incomingAudio: false}); the other device stays in.
// - Transfer to this device ("Join with audio on this device and leave the
//   meeting on your other devices automatically."): Teams' pre-join
//   (TransferPreJoin), then once connected it removes this account's other
//   endpoints (removeParticipant, scope "all" with this endpoint).
// Layout (Teams' makeStyles, 1rem = 10px): one column centred in the
// window under the title row, padded 0 20; the heading (24/32 bold #252423,
// centred) in a 100 tall box 32 above the choices, both at most 440 wide;
// the choices 10 apart, each a Fluent Button 80 tall, full width, white
// with a 0.67 #E0E0E0 edge (hovered #F5F5F5 and #C7C7C7), radius 4, the
// shadow 0 2px 4px -0.75px rgba(0,0,0,.1), padded 0 24, its icon
// (PhoneDesktop / TvArrowRight, 40, #616161) 16 before the title (14/20)
// over the subtitle (12/16 #616161, two lines at most). Add this device has
// the focus, without a ring. (Measured in Teams 26304 on winpc,
// 2026-11-30: a 1280 x 680 window, the heading box 420,205 440x100, the
// choices at 337 and 427.)
Rectangle {
    id: cs
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// "meeting" or "call" (Teams' {{screenType}}).
    property bool meeting: true
    signal addDevice()
    signal transfer()
    color: cs.th.pane

    readonly property string screenType: meeting ? qsTr("meeting", "calling:kajb6167h") : qsTr("call", "calling:k2yy7dghg")
    readonly property real columnWidth: Math.min(440, width - 40)
    // The pre-join under it takes no pointer: only the two choices act.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        hoverEnabled: true
        onWheel: w => w.accepted = true
    }
    /// The focus ring shows once the keyboard moves the focus (Fluent's
    /// focus-visible).
    property bool keyboardNav: false
    onVisibleChanged: if (visible) addButton.forceActiveFocus()

    Column {
        anchors.centerIn: parent
        width: cs.columnWidth
        Item {
            width: parent.width; height: 100
            Text {
                anchors.centerIn: parent
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: qsTr("How would you like to join on this device?")
                font.family: cs.th.font; font.pixelSize: 24; font.weight: Font.Bold
                lineHeight: 32; lineHeightMode: Text.FixedHeight
                // (Teams' Northstar Text: #252423.)
                color: cs.th.pick("#252423", "#FFFFFF", "#FFFFFF")
                Accessible.role: Accessible.Heading
                Accessible.name: text
            }
        }
        Item { width: 1; height: 32 }
        Column {
            width: parent.width
            spacing: 10
            Choice {
                id: addButton
                icon: "phone-desktop-20"
                title: qsTr("Add this device")
                subtitle: qsTr("Join without audio on this device and keep your other devices in the %1.").arg(cs.screenType)
                onClicked: cs.addDevice()
                KeyNavigation.down: transferButton
            }
            Choice {
                id: transferButton
                icon: "tv-arrow-right-20"
                title: qsTr("Transfer to this device")
                subtitle: qsTr("Join with audio on this device and leave the %1 on your other devices automatically.").arg(cs.screenType)
                onClicked: cs.transfer()
                KeyNavigation.up: addButton
            }
        }
    }
    function addButtonForTest() { return addButton }
    function transferButtonForTest() { return transferButton }

    component Choice: Item {
        id: choice
        property string icon
        property string title
        property string subtitle
        signal clicked()
        width: parent.width; height: 80
        activeFocusOnTab: true
        RectangularShadow {
            anchors.fill: parent
            offset.y: 2; blur: 4; spread: -0.75
            radius: 4
            color: Qt.rgba(0, 0, 0, cs.th.dark ? 0.28 : 0.1)
        }
        Rectangle {
            id: face
            anchors.fill: parent
            radius: 4
            color: tap.pressed ? cs.th.pressed : hover.hovered ? cs.th.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : cs.th.surface
            border.width: cs.th.highContrast ? 1 : 0.67
            border.color: tap.pressed ? cs.th.pick("#B3B3B3", "#6B6B6B", "#1AEBFF") : hover.hovered ? cs.th.strokeHover : cs.th.divider
        }
        // Fluent's focus ring (keyboard focus only).
        Rectangle {
            visible: choice.activeFocus && cs.keyboardNav
            anchors.fill: parent
            radius: 4
            color: "transparent"
            border.width: 2
            border.color: cs.th.onFill(face, cs.th.text)
        }
        Row {
            x: 24
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 48
            spacing: 16
            FluentIcon {
                anchors.verticalCenter: parent.verticalCenter
                name: choice.icon; size: 40
                color: cs.th.onFill(face, cs.th.textSecondary)
            }
            Column {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - 40 - 16
                Text {
                    width: parent.width
                    textFormat: Text.PlainText
                    text: choice.title
                    elide: Text.ElideRight
                    font.family: cs.th.font; font.pixelSize: 14
                    lineHeight: 20; lineHeightMode: Text.FixedHeight
                    color: cs.th.onFill(face, cs.th.text)
                }
                Text {
                    width: parent.width
                    textFormat: Text.PlainText
                    text: choice.subtitle
                    wrapMode: Text.Wrap
                    maximumLineCount: 2
                    elide: Text.ElideRight
                    font.family: cs.th.font; font.pixelSize: 12
                    lineHeight: 16; lineHeightMode: Text.FixedHeight
                    color: cs.th.onFill(face, cs.th.textSecondary)
                }
            }
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler {
            id: tap
            onTapped: { cs.keyboardNav = false; choice.forceActiveFocus(Qt.MouseFocusReason); choice.clicked() }
        }
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { e.accepted = true; choice.clicked() }
            else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab || e.key === Qt.Key_Up || e.key === Qt.Key_Down) cs.keyboardNav = true
        }
        Accessible.role: Accessible.Button
        Accessible.name: choice.title
        Accessible.description: choice.subtitle
        Accessible.onPressAction: choice.clicked()
    }
}
