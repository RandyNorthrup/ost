// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// Qt's own menu, looking as it does, whose presses don't reach what lies
// beneath it (PopupShield, TASK-1288).
Menu {
    id: root
    background: Rectangle {
        implicitWidth: 200
        implicitHeight: 40
        color: root.palette.window
        border.color: root.palette.dark
        PopupShield {}
    }
}
