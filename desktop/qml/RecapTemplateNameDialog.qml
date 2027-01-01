// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "key_press.mjs" as KeyPress

// Teams' "Save as a template" (the recap's Custom summary: Create
// template's Save and Apply, and a template's Rename; Teams 26304's
// customize-notes panel, an alert dialog): 41.7 % of the window wide (at
// most 600), the Fluent dialog's padding 24 and 20/28 title with its Close
// (32, 20 from the right); "Template name" (10 above, 5 below) over a
// 35-tall input (padding 0 5, a 1 px NeutralStroke1 edge, radius 4, a 2 px
// brand line while focused), Teams' message under it (12,
// StatusDangerForeground1, 20 tall at least), then Cancel and Save.
// The name is checked as you type: none of " * : < > ? / \ |, not one of
// your templates' names; Save says "This field cannot be blank" for none
// and is off while there's a message or no name.
// By keyboard (TASK-0857): it opens on the name; Cancel, Save (while it's on)
// and Close are a Tab stop each, and Esc closes.
Popup {
    id: root
    // (No meeting's people: a template's name; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// Your templates ({id, name}) a name mustn't repeat.
    property var templates: []
    property string error: ""
    signal confirmed(string name)
    function openFor(name, list) {
        templates = list || []
        field.text = name || ""
        error = ""
        open()
        field.forceActiveFocus()
    }
    function check(t) {
        if (/["*:<>?\/\\|]/.test(t)) return qsTr("Please enter a name that doesn't include any of these characters: \" * : < > ? / \\ |")
        return templates.some(x => String(x.name || "").trim() === t.trim()) ? qsTr("Template name already exists!") : ""
    }
    function save() {
        if (field.text.trim().length === 0) { error = qsTr("This field cannot be blank", "meetingRecap:k2xmqdy8"); return }
        if (error) return
        const name = field.text.trim()
        close()
        confirmed(name)
    }
    parent: Overlay.overlay
    modal: true; focus: true
    z: 10
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    width: Math.min(parent ? parent.width * 0.417 : 600, 600)
    height: 216
    padding: 0
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: root.th.dialogScrim }

    Text {
        x: 24; y: 24; width: root.width - 48 - 40; height: 28
        verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight
        text: qsTr("Save as a template")
        font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text
        Accessible.role: Accessible.Heading; Accessible.name: text
    }
    Rectangle {
        id: closeBtn
        x: root.width - 20 - 32; y: 22; width: 32; height: 32; radius: 4
        color: closeHover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(closeBtn, root.th.textStrong) }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.close() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.close() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.close() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.close() }
        FocusOutline {}
        Accessible.role: Accessible.Button; Accessible.name: qsTr("Close")
        Accessible.onPressAction: root.close()
    }
    Text {
        x: 24; y: 70; height: 20; verticalAlignment: Text.AlignVCenter
        text: qsTr("Template name", "meetingRecap:k1244ssdf")
        font.family: root.th.font; font.pixelSize: 14; color: root.th.text
    }
    Rectangle {
        x: 24; y: 95; width: root.width - 48; height: 35; radius: 4
        color: root.th.surface
        border.color: root.th.stroke; border.width: 1
        Rectangle { visible: field.activeFocus; anchors.bottom: parent.bottom; width: parent.width; height: 2; radius: 1; color: root.th.brandForeground1 }
        TextInput {
            id: field
            x: 5; width: parent.width - 10; anchors.verticalCenter: parent.verticalCenter
            clip: true
            activeFocusOnTab: true
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
            selectionColor: root.th.selectionFill; selectedTextColor: root.th.text
            onTextEdited: root.error = root.check(text)
            Text {
                visible: !field.text
                text: qsTr("Give your template a name", "meetingRecap:k55y38ci7")
                font: field.font; color: root.th.textTertiary
            }
            Accessible.role: Accessible.EditableText; Accessible.name: qsTr("Template name", "meetingRecap:k1244ssdf")
        }
    }
    Text {
        x: 24; y: 132; width: root.width - 48
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        text: root.error
        font.family: root.th.font; font.pixelSize: 12; color: root.th.pick("#B10E1C", "#DC626D", "#FFFFFF")
        Accessible.role: Accessible.AlertMessage; Accessible.name: text
    }
    Row {
        anchors { right: parent.right; rightMargin: 24 }
        y: 160; spacing: 8
        DialogButton { label: qsTr("Cancel"); onClicked: root.close() }
        DialogButton { label: qsTr("Save"); primary: true; enabled: !root.error && field.text.trim().length > 0; onClicked: root.save() }
    }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }
    // Fluent's medium button (32 tall, at least 96 wide, padding 0 12,
    // 14/600): secondary, or primary (brand; disabled greys).
    component DialogButton: Rectangle {
        id: db
        property string label
        property bool primary: false
        signal clicked()
        width: Math.max(96, dbText.implicitWidth + 24); height: 32; radius: 4
        color: !enabled ? root.th.bgDisabled : primary ? (dbHover.hovered ? root.th.brandHover : root.th.brandFill) : (dbHover.hovered ? root.th.menuHover : root.th.surface)
        border.color: !enabled ? root.th.pick("#E0E0E0", "#424242", "#3FF23F") : primary ? "transparent" : root.th.stroke; border.width: primary && enabled ? 0 : 1
        Text {
            id: dbText
            anchors.centerIn: parent
            textFormat: Text.PlainText
            text: db.label
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: !db.enabled ? root.th.disabled : root.th.onFill(db, db.primary ? root.th.textOnBrand : root.th.text)
        }
        HoverHandler { id: dbHover; enabled: db.enabled; cursorShape: Qt.PointingHandCursor }
        TapHandler { enabled: db.enabled; onTapped: db.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) db.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) db.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) db.clicked() }
        // (Clear of Save's own blue, as Fluent's on a brand button.)
        FocusOutline { anchors.margins: db.primary ? -3 : 0; radius: db.primary ? 7 : 4 }
        Accessible.onPressAction: db.clicked()
        Accessible.role: Accessible.Button; Accessible.name: label
    }

    // The harness's (--recap-window-test=template) typing.
    function typeForTest(t) { field.text = t; root.error = root.check(t) }
    function stateForTest() { return { name: field.text, error: root.error, opened: root.opened } }
}
