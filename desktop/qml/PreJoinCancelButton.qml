// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic as QC

// The pre-join's Cancel: Teams' secondary button, 96 x 32 in the wide layout
// (PreJoin.qml places and sizes it). A button so Tab stops on it, Space and
// Enter press it and screen readers read it; Fluent's 2 px focus ring, inside
// its edge, shows for keyboard focus only (visualFocus), not after a click or
// when Connecting puts the focus here.
QC.AbstractButton {
    id: root
    /// The app's Theme.
    required property var th
    /// Its fill at rest: Teams 26334's pre-join Cancel takes the page's
    /// colour (#F5F5F5, Dark #1F1F1F; s40, 2026-12-19).
    property color restColor: th.input
    /// Its fill on hover: Teams 26334's keeps the page's colour in Light,
    /// #3D3D3D in Dark, #1AEBFF in High contrast (s42, 2026-12-19).
    property color hoverColor: th.rowHover
    readonly property Item focusRing: ring

    implicitWidth: 96
    implicitHeight: 32
    padding: 0
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    text: qsTr("Cancel")
    Accessible.role: Accessible.Button
    Accessible.name: text
    Keys.onReturnPressed: root.click()
    Keys.onEnterPressed: root.click()

    // Teams' secondary button: its edge NeutralStroke1 (Hover on hover) and
    // Fluent's shadow 4, none in High contrast (s42, 2026-12-19).
    background: FluentSurface {
        id: hcFill1
        depth: root.th.highContrast ? 0 : 4
        radius: root.th.radius
        color: root.hovered ? root.hoverColor : root.restColor
        borderColor: root.hovered ? root.th.strokeHover : root.th.stroke
        Rectangle {
            id: ring
            visible: root.visualFocus
            anchors.fill: parent
            radius: root.th.radius
            color: "transparent"
            border.width: 2
            border.color: root.th.onFill(hcFill1, root.th.pick("#000000", "#FFFFFF", "#FFFFFF"))
        }
    }
    contentItem: Text {
        textFormat: Text.PlainText
        text: root.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        font.family: root.th.font
        font.pixelSize: root.th.base
        font.weight: Font.DemiBold
        color: root.th.onFill(hcFill1, root.th.text)
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
}
