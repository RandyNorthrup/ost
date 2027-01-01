// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// Teams' breakout rooms dialogs with one text box (measured on winpc
// 2026-11-11), padding 24.67, radius 8:
// - "Rename Room 1?" (500 x 200): the 20/28 title with a 32 x 31.33
//   Close at its end, a filled (#F5F5F5) box holding the room's name at
//   y 94.67, then Cancel and Rename (disabled until the name changes).
// - "Announcement" (450 x 154.67): no Close; an underlined box ("Make an
//   announcement") at 61.33, then Cancel and Send (disabled while empty).
Popup {
    id: root
    // (No meeting's people: a room's name or a message to the rooms; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: rename ? 500 : 450; height: rename ? 200 : 154.67
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
    property bool rename: true
    property string title
    property string initial: ""
    property string placeholder: ""
    property string confirmText: rename ? qsTr("Rename") : qsTr("Send")
    signal confirmed(string text)
    readonly property bool ready: field.text.trim().length > 0 && (!rename || field.text.trim() !== initial)
    function show() { field.text = initial; open(); field.forceActiveFocus(); field.selectAll() }

    Text {
        x: 24.67; y: 24.67; width: root.width - 49.33 - (root.rename ? 40 : 0); height: root.rename ? 31.33 : 28
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        textFormat: Text.PlainText
        text: root.title
        font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
        color: root.th.text
    }
    KeyStop {
        id: closeStop
        th: root.th; label: qsTr("Close")
        visible: root.rename
        x: root.width - 56.67; y: 24.67; width: 32; height: 31.33; radius: 4
        color: hovered ? root.th.menuHover : "transparent"
        onClicked: root.close()
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(closeStop, root.th.textStrong) }
    }
    Rectangle {
        id: hcFill2
        x: 24.67; y: root.rename ? 94.67 : 61.33; width: root.width - 49.33; height: 32; radius: 4
        color: root.rename ? root.th.inputFilled : root.th.surface
        border.color: root.rename ? "transparent" : root.th.stroke; border.width: 0.67
        Rectangle {
            anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter
            width: parent.width - 2; height: field.activeFocus ? 2 : (root.rename ? 0 : root.th.tableBorder)
            color: field.activeFocus ? root.th.brand : root.th.textSecondary
        }
        FieldLine {
            id: field
            th: root.th
            x: 12; width: parent.width - 24; height: 32
            label: root.rename ? root.title : qsTr("Make an announcement")
            hint: root.placeholder
            hintColor: root.th.onFill(hcFill2, root.th.textSecondary)
            color: root.th.onFill(hcFill2, root.th.text)
            onAccepted: if (root.ready) { root.close(); root.confirmed(text.trim()) }
        }
    }
    Row {
        x: root.width - 24.67 - width; y: root.height - 24.67 - 31.33; spacing: 8
        DialogStop { th: root.th; label: qsTr("Cancel"); height: 31.33; onClicked: root.close() }
        DialogStop {
            th: root.th; label: root.confirmText; primary: true; enabledState: root.ready
            height: 31.33
            onClicked: { root.close(); root.confirmed(field.text.trim()) }
        }
    }
}
