// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "key_press.mjs" as KeyPress

// The Events app's button (Fluent's, 32 tall): transparent, `outlined` or
// `primary`, an icon before its text or alone. A Tab stop while it is
// `usable`; Enter or Space presses it. EventsView's and the webinar and town
// hall window's (EventFormWindow).
Rectangle {
    id: b
    /// The window's theme.
    required property Theme th
    property string text
    property string icon
    property bool primary: false
    property bool outlined: false
    property bool usable: true
    property int fontSize: 14
    property real pad: 12
    signal clicked()
    height: 32; radius: 4
    implicitWidth: (icon ? 20 + (text ? 6 : 0) : 0) + bt.implicitWidth + pad * 2
    width: implicitWidth
    color: !usable ? b.th.bgDisabled : primary ? (bh.hovered ? b.th.brandHover : b.th.brandFill) : outlined ? (bh.hovered ? b.th.menuHover : b.th.surface) : (bh.hovered ? b.th.hover : "transparent")
    border.width: outlined && usable ? 1 : 0
    border.color: b.th.stroke
    Row {
        anchors.centerIn: parent
        spacing: 6
        FluentIcon { visible: !!b.icon; name: b.icon; size: 20; anchors.verticalCenter: parent.verticalCenter; color: !b.usable ? b.th.disabled : b.primary ? b.th.textOnBrand : b.th.textStrong }
        Text {
            id: bt
            textFormat: Text.PlainText
            text: b.text; visible: !!b.text
            anchors.verticalCenter: parent.verticalCenter
            font.family: b.th.font; font.pixelSize: b.fontSize; font.weight: b.fontSize >= 14 ? Font.DemiBold : Font.Normal
            color: !b.usable ? b.th.disabledStrong : b.primary ? b.th.textOnBrand : b.outlined ? b.th.text : b.th.textStrong
        }
    }
    HoverHandler { id: bh; cursorShape: b.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
    TapHandler { enabled: b.usable; gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: b.clicked() }
    activeFocusOnTab: b.usable || b.activeFocus
    Keys.onPressed: e => {
        if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.ShiftModifier)) return
        if (e.key !== Qt.Key_Space && e.key !== Qt.Key_Return && e.key !== Qt.Key_Enter) return
        if (KeyPress.acts(e, b.usable)) b.clicked()
        e.accepted = true
    }
    // The keyboard's outline.
    Rectangle { visible: b.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: b.radius + 2; color: "transparent"; border.width: 2; border.color: b.th.text }
    Accessible.role: Accessible.Button
    Accessible.name: b.text
    Accessible.onPressAction: if (b.usable) b.clicked()
}
