pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Teams' forward-multiselect-footer (828024; measured on Teams on the web
// 2026-11-27, a 1172 wide pane): it takes the compose box's place while
// messages are being picked to forward. A 1 px colorNeutralStrokeAlpha
// line on top; padding 16 24 12, 24 48 20 from 480 px and 32 64 24 from
// 1024; the forward arrow (20) and "{n} selected" (14/20) at the start;
// Cancel (secondary) and Next (primary, off with nothing picked), 32 tall
// and 8 apart, at the end.
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property int count: 0
    signal cancelled()
    signal next()
    readonly property real padX: width >= 1024 ? 64 : width >= 480 ? 48 : 24
    readonly property real padTop: width >= 1024 ? 32 : width >= 480 ? 24 : 16
    readonly property real padBottom: width >= 1024 ? 24 : width >= 480 ? 20 : 12
    height: padTop + 32 + padBottom + 1
    color: root.th.surface
    Rectangle { width: parent.width; height: 1; color: root.th.pick(Qt.rgba(0, 0, 0, 0.05), Qt.rgba(1, 1, 1, 0.1), "#FFFFFF") }
    Row {
        x: root.padX; y: 1 + root.padTop; height: 32; spacing: 8
        FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "share-forward-20"; size: 20; color: root.th.text }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: qsTr("%1 selected").arg(root.count)
            font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.text
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
    Row {
        x: root.width - root.padX - width; y: 1 + root.padTop; spacing: 8
        Rectangle {
            id: hcFill1
            width: Math.max(65, cancelText.implicitWidth + 24); height: 32; radius: 4
            color: cancelHover.hovered ? root.th.menuHover : root.th.surface; border.color: root.th.stroke
            Text { id: cancelText; anchors.centerIn: parent; text: qsTr("Cancel"); font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold; color: root.th.onFill(hcFill1, root.th.text) }
            HoverHandler { id: cancelHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.cancelled() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Cancel")
            Accessible.onPressAction: root.cancelled()
        }
        Rectangle {
            id: hcFill2
            readonly property bool on: root.count > 0
            width: Math.max(65, nextText.implicitWidth + 24); height: 32; radius: 4
            color: !on ? root.th.hc(root.th.bgDisabled, root.th.hcHighlight) : nextHover.hovered ? root.th.brandHover : root.th.checkedFill
            Text { id: nextText; anchors.centerIn: parent; text: qsTr("Next"); font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold; color: root.th.onFill(hcFill2, parent.on ? "white" : root.th.disabledStrong) }
            HoverHandler { id: nextHover; cursorShape: parent.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
            TapHandler { enabled: hcFill2.on; onTapped: root.next() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Next")
            Accessible.onPressAction: if (hcFill2.on) root.next()
        }
    }
}
