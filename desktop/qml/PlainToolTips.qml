// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls

// Every `ToolTip.text: ...` shows in one tooltip the app shares, drawn by the
// Controls style's Text, which has no textFormat: Qt would guess rich text
// and load an <img> in a name someone typed. This makes that shared
// tooltip's text plain, as the app's own Texts are (TASK-0459, security
// review H-05; desktop/tests/qml_text_format.mjs).
Item {
    Component.onCompleted: {
        const tip = ToolTip.toolTip
        if (tip && tip.contentItem && tip.contentItem.textFormat !== undefined)
            tip.contentItem.textFormat = Text.PlainText
    }
}
