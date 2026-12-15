// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// Teams' compose autocomplete list (autocomplete-picker-list), as its `:`
// emoji suggestions and `/` commands show it (measured on Teams web
// 2026-12-09, OST Test 3):
// - emoji: 300 wide, "Emoji" (12 px NeutralForeground2) at (20, 9) in a 36
//   px header, then 38 px rows from 37 (at most 300 of them, then they
//   scroll): the 20 px emoticon at 21, ":name:" at 49 (14 px, the typed
//   part bold). Its left edge is at the typed ":", its bottom on the line.
// - commands: 378 wide, at most 400 tall, "Recently used" (or
//   "Suggestions" once letters are typed; 14 px) at (21, 11) in a 41 px
//   header, then 57 px rows (Teams desktop 26304, 2026-12-11): a 32 px
//   icon square (NeutralBackground2, NeutralStroke2, radius 4) at (20,
//   12.5), "/name" at (64, 8.5) (14/20) and its description at 30.5
//   (12/16). 14 in from the box, its bottom on the line.
// The picked row is NeutralBackground1Selected (#E6E6E6), 2.5 in from the
// row's top and bottom, radius 2.5. Enter or Tab picks it, Up and Down
// move, Escape closes.
Popup {
    id: root
    /// The window's theme (its compose box's).
    required property Theme th
    /// "emoji" or "slash".
    property string mode: "emoji"
    /// emoji: [{id, key (with your skin tone), label, match_at, match_len,
    /// description, diverse}];
    /// slash: [{name, label, icon}].
    property var rows: []
    property string header: mode === "emoji" ? qsTr("Emoji") : qsTr("Recently used")
    property int current: 0
    signal picked(int index)
    readonly property bool slash: mode === "slash"
    readonly property real headerH: slash ? 41 : 37
    readonly property real rowH: slash ? 57 : 38
    readonly property real listMax: slash ? 400 - 41 : 300
    readonly property real listH: Math.min(listMax, rows.length * rowH)
    width: slash ? 378 : 300
    height: headerH + listH + (slash ? 0 : 1)
    padding: 0
    focus: false
    closePolicy: Popup.CloseOnPressOutside | Popup.CloseOnEscape
    background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
    function move(d) { if (rows.length) current = (current + d + rows.length) % rows.length }
    function pick() { if (rows.length) picked(Math.max(0, Math.min(current, rows.length - 1))); else close() }
    onRowsChanged: { current = 0; list.contentY = 0 }
    onCurrentChanged: {
        const top = current * rowH
        if (top < list.contentY) list.contentY = top
        else if (top + rowH > list.contentY + list.height) list.contentY = top + rowH - list.height
    }
    Text {
        x: root.slash ? 21 : 20; y: root.slash ? 11 : 9; height: 20
        width: root.width - x - 8
        verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText
        text: root.header
        font.family: root.th.font; font.pixelSize: root.slash ? 14 : 12
        color: root.th.pick("#424242", "#D6D6D6", "#FFFFFF")
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
    ListView {
        id: list
        x: 1; y: root.headerH
        width: root.width - 2; height: root.listH
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: root.rows
        ScrollBar.vertical: ScrollBar { policy: list.contentHeight > list.height ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff }
        Accessible.role: Accessible.List
        Accessible.name: root.header
        delegate: Item {
            id: row
            required property var modelData
            required property int index
            readonly property bool on: index === root.current
            width: list.width - (list.contentHeight > list.height ? 14 : 0)
            height: root.rowH
            Rectangle {
                id: hcFill
                y: 2.5; width: parent.width; height: parent.height - 5; radius: 2.5
                color: row.on ? root.th.pick("#E6E6E6", "#3D3D3D", "#1AEBFF") : rowHover.hovered ? root.th.menuHover : "transparent"
            }
            // Emoji row: the emoticon and ":name:" with the typed part bold.
            Emoticon {
                visible: !root.slash
                x: 20; y: 8.5; size: 20
                key: root.slash ? "" : (row.modelData.key || row.modelData.id); named: "small"
            }
            Text {
                visible: !root.slash
                x: 48; y: 9; height: 20; width: parent.width - x - 8
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
                textFormat: Text.StyledText
                readonly property string label: root.slash ? "" : String(row.modelData.label || "")
                readonly property int at: root.slash ? -1 : row.modelData.match_at
                readonly property int len: root.slash ? 0 : row.modelData.match_len
                text: at < 0 ? root.th.esc(label)
                    : root.th.esc(label.slice(0, at)) + "<b>" + root.th.esc(label.slice(at, at + len)) + "</b>" + root.th.esc(label.slice(at + len))
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.onFill(hcFill, root.th.text)
            }
            // Command row: the icon square, the command and what it does.
            Rectangle {
                visible: root.slash
                x: 20; y: 12.5; width: 32; height: 32; radius: 4
                color: root.th.pick("#FAFAFA", "#141414", "#000000")
                border.color: root.th.pick("#E0E0E0", "#3D3D3D", "#FFFFFF"); border.width: 0.67
                FluentIcon { anchors.centerIn: parent; size: 20; name: root.slash ? row.modelData.icon : ""; color: root.th.textStrong }
            }
            Text {
                visible: root.slash
                x: 64; y: 8.5; height: 20
                verticalAlignment: Text.AlignVCenter
                textFormat: Text.PlainText
                text: root.slash ? row.modelData.name : ""
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.onFill(hcFill, root.th.text)
            }
            Text {
                visible: root.slash
                x: 64; y: 30.5; height: 16; width: parent.width - x - 8
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
                textFormat: Text.PlainText
                text: root.slash ? row.modelData.label : ""
                font.family: root.th.font; font.pixelSize: 12
                color: root.th.onFill(hcFill, root.th.text)
            }
            HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: { root.current = row.index; root.picked(row.index) } }
            Accessible.role: Accessible.ListItem
            Accessible.name: root.slash ? row.modelData.name + ", " + row.modelData.label : (row.modelData.description || row.modelData.label)
            Accessible.selected: row.on
        }
    }
}
