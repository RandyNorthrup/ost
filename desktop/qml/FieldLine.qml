// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A line of text to type in, as Fluent's Input (TASK-1419): a Tab stop, which
// Qt's own TextInput isn't, with its placeholder and, in `box`, the line that
// shows the focus. The box, its colour and what else lies in it are the
// caller's:
// `Rectangle { id: b; … FieldLine { th: dlg.th; box: b; label: qsTr("Name"); hint: qsTr("Give it a name"); … } }`
TextInput {
    id: field
    required property Theme th
    /// Its name for a screen reader.
    property string label
    /// The placeholder.
    property string hint
    property color hintColor: th.textTertiary
    /// What is typed is refused: the line is red.
    property bool bad: false
    /// The box it stands in, for the line along its lower edge.
    property Item box: null
    activeFocusOnTab: true
    verticalAlignment: TextInput.AlignVCenter
    font.family: th.font; font.pixelSize: 14
    color: th.text
    clip: true
    selectByMouse: true
    Text {
        visible: !field.text && !field.preeditText
        x: field.leftPadding; width: field.width - field.leftPadding - field.rightPadding
        anchors.verticalCenter: parent.verticalCenter
        textFormat: Text.PlainText
        elide: Text.ElideRight
        text: field.hint
        font: field.font
        color: field.hintColor
    }
    FieldUnderline { th: field.th; field: field; box: field.box; bad: field.bad }
    Accessible.role: Accessible.EditableText
    Accessible.name: field.label
}
