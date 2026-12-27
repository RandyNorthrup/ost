// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// Qt's own choice list, looking as it does, whose list's presses don't reach
// what lies beneath it (PopupShield, TASK-1288).
ComboBox {
    id: root
    popup.background: Rectangle {
        color: root.palette.window
        PopupShield {}
    }
}
