// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A dialog's button (Cancel, Save), Fluent's Button: 96 wide or more, 32
// tall, outlined, or filled when `primary`; by keyboard as by mouse
// (KeyStop, TASK-1419).
KeyStop {
    id: btn
    property bool primary: false
    width: Math.max(96, words.implicitWidth + 24); height: 32; radius: 4
    color: !btn.enabledState ? th.bgDisabled
        : btn.primary ? (btn.hovered ? th.brandHover : th.brandFill)
        : btn.hovered ? th.menuHover : th.surface
    border.color: btn.primary || !btn.enabledState ? "transparent" : th.stroke
    border.width: 0.67
    Text {
        id: words
        anchors.centerIn: parent
        textFormat: Text.PlainText
        text: btn.label
        font.family: btn.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
        color: btn.th.onFill(btn, !btn.enabledState ? btn.th.disabled : btn.primary ? btn.th.textOnBrand : btn.th.text)
    }
}
