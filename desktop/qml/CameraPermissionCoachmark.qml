// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic as QC

// Teams' device permission coachmark (PreJoinDevicePermissionCoachmark) for
// a camera the desktop's privacy settings block (TASK-0825): a bold title
// and its close button, the text saying where to allow it, and "Open
// privacy settings" where the desktop has that page. Both buttons work by
// keyboard as Fluent's do: Tab reaches them, Enter and Space press them,
// and the 2 px focus outline (strokeFocus2) shows only for keyboard focus.
QC.Popup {
    id: cm
    /// The text under the title (where to allow it).
    property string detail: ""
    /// The desktop has the page "Open privacy settings" opens.
    property bool canOpenSettings: false
    /// "Open privacy settings" was pressed (the coachmark then closes).
    signal openSettings()
    /// The window's cm.th.
    required property Theme th

    width: 296; padding: 16
    closePolicy: QC.Popup.CloseOnEscape
    // (Tab moves between its buttons; Esc closes it.)
    focus: true
    background: FluentSurface { depth: 16; radius: 4; color: cm.th.surface }

    /// Fluent's keyboard focus outline colour.
    readonly property color focusStroke: cm.th.pick("#000000", "#FFFFFF", "#FFFFFF")

    Column {
        width: 264; spacing: 12
        Item {
            width: 264; height: Math.max(coachTitle.implicitHeight, 24)
            Text {
                id: coachTitle
                width: 264 - 32
                text: qsTr("Allow OST to access your camera")
                wrapMode: Text.Wrap
                font.family: cm.th.font; font.pixelSize: 16; font.weight: Font.Bold
                color: cm.th.text
                Accessible.role: Accessible.Heading
                Accessible.name: text
            }
            QC.AbstractButton {
                id: closeButton
                objectName: "coachmarkClose"
                x: 264 - 24; width: 24; height: 24
                focusPolicy: Qt.StrongFocus
                hoverEnabled: true
                background: Rectangle {
                    id: closeFill
                    radius: 4
                    color: closeButton.hovered ? cm.th.hover : "transparent"
                    border.width: closeButton.visualFocus ? 2 : 0
                    border.color: cm.focusStroke
                }
                contentItem: Item {
                    FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 16; color: cm.th.onFill(closeFill, cm.th.textStrong) }
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                onClicked: cm.close()
                Keys.onReturnPressed: closeButton.clicked()
                Keys.onEnterPressed: closeButton.clicked()
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Close permission coachmark")
            }
        }
        Text {
            width: 264
            text: cm.detail
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            font.family: cm.th.font; font.pixelSize: 12
            color: cm.th.text
        }
        QC.AbstractButton {
            id: openButton
            objectName: "coachmarkOpenSettings"
            visible: cm.canOpenSettings
            width: openLabel.implicitWidth + 24; height: 32
            focusPolicy: Qt.StrongFocus
            hoverEnabled: true
            background: Rectangle {
                id: openFill
                radius: 4
                color: openButton.hovered ? cm.th.rowHover : cm.th.surface
                border.width: openButton.visualFocus ? 2 : 0.67
                border.color: openButton.visualFocus ? cm.focusStroke : cm.th.stroke
            }
            contentItem: Text {
                id: openLabel
                text: qsTr("Open privacy settings", "calling:k7i01ka16")
                horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                font.family: cm.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                color: cm.th.onFill(openFill, cm.th.text)
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            onClicked: { cm.openSettings(); cm.close() }
            Keys.onReturnPressed: openButton.clicked()
            Keys.onEnterPressed: openButton.clicked()
            Accessible.role: Accessible.Button
            Accessible.name: openLabel.text
        }
    }
}
