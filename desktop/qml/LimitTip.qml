// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// Teams' reaction-limit-tooltip.
ToolTip {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    delay: 500
    y: -height - 4; padding: 8
    background: FluentSurface { depth: 16; radius: 4 }
    contentItem: Text { textFormat: Text.PlainText; text: qsTr("You’ve reached the %1-reaction limit. Remove one to add another.").arg(20); font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
}
