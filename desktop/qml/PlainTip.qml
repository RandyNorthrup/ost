// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// Qt's own tooltip, looking as it does, whose presses don't reach what lies
// beneath it (PopupShield, TASK-1288).
ToolTip {
    id: root
    background: Rectangle {
        color: root.palette.toolTipBase
        border.color: root.palette.dark
        PopupShield {}
    }
}
