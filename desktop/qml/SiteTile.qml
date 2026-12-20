// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

/// A SharePoint library's tile, as Quick access draws it: the site's acronym
/// on its site colour (SharePoint's generated site logo), radius 4.
Rectangle {
    id: hcFill1
    /// The window's theme, typed: read it as hcFill1.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property string acronym
    property string tint
    property int size: 20
    width: size; height: size; radius: 4
    color: tint || hcFill1.th.hc("#7a7574", "#000000")
    Text {
        anchors.centerIn: parent
        textFormat: Text.PlainText
        text: parent.acronym
        color: hcFill1.th.onFill(hcFill1, "white")
        font.family: hcFill1.th.font; font.pixelSize: Math.round(parent.size * 0.4); font.weight: Font.DemiBold
    }
}
