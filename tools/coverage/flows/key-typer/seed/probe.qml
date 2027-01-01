// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import com.ost.desktop

// What the key-typer flow types into and clicks: a text field and a mouse
// area under a KeyTyper, over everything in the app's window (its overlay:
// an open dialog takes the mouse from what is under it). The probe itself
// stays in the window's content item, where the steps find it by its name.
Item {
    id: probe
    objectName: "keyTyperProbe"
    readonly property string text: field.text
    readonly property string selected: field.selectedText
    property int entered: 0
    property int clicked: 0
    /// [the pointer is over the area, times it came in, clicks]
    readonly property var mouse: [area.containsMouse, entered, clicked]

    function type(text) { field.forceActiveFocus(); typer.typeText(text) }
    /// Drag over the field's text, from before it to past its end.
    function select() {
        const y = field.y + field.height / 2, x = field.x + field.leftPadding
        typer.drag(x, y, x + field.contentWidth + 20, y)
    }
    /// `press` as KeyTyper.hover's: 0 none, 1 press, 2 release.
    function over(press) { typer.hover(area.x + area.width / 2, area.y + area.height / 2, press) }
    function away() { typer.hover(area.x + area.width + 50, area.y, 0) }

    Item {
        parent: Overlay.overlay
        anchors.fill: parent
        TextField { id: field; x: 40; y: 120; width: 260; height: 36; selectByMouse: true }
        MouseArea {
            id: area
            x: 40; y: 180; width: 120; height: 50
            hoverEnabled: true
            onEntered: probe.entered++
            onClicked: probe.clicked++
        }
        KeyTyper { id: typer; anchors.fill: parent }
    }
}
