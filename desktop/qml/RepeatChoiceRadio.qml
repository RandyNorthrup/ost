// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// One of a monthly or yearly repeat's day choices in the event form
// (TASK-1098): a 20 px radio (a 1 px ring, a 10 px brand dot once picked)
// and its words 32 in, 14 px, one 34 px row each, as Teams 26334's time
// panel lists "On day 24", "On the fourth Thursday", "On the last
// Thursday" under each other. Space or Enter picks it, as a click does.
Item {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    property Theme th: null
    property string text: ""
    property bool on: false
    signal picked()
    width: label.x + label.implicitWidth + 6; height: 34
    activeFocusOnTab: true
    Rectangle {
        x: 6; anchors.verticalCenter: parent.verticalCenter; width: 20; height: 20; radius: 10
        color: "transparent"; border.width: root.activeFocus ? 2 : 1
        border.color: root.th && root.on ? root.th.brand : root.th ? root.th.textSecondary : "gray"
        Rectangle { anchors.centerIn: parent; width: 10; height: 10; radius: 5; color: root.th ? root.th.brand : "gray"; visible: root.on }
    }
    Text {
        id: label
        x: 32; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.text
        font.family: root.th ? root.th.font : ""; font.pixelSize: 14; color: root.th ? root.th.textSecondary : "gray"
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: root.picked() }
    Keys.onSpacePressed: root.picked()
    Keys.onReturnPressed: root.picked()
    Keys.onEnterPressed: root.picked()
    Accessible.role: Accessible.RadioButton
    Accessible.name: root.text
    Accessible.checked: root.on
    Accessible.onPressAction: root.picked()
}
