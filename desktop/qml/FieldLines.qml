// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Several lines of text to type in, as Fluent's Textarea (TASK-1419): a Tab
// stop, which Qt's own TextEdit isn't, that Tab and Shift+Tab leave again
// (no tab is typed), with its placeholder and, in `box`, the line that shows
// the focus. The box is the caller's, as for FieldLine.
TextEdit {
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
    /// On to the next stop, or back. (Ctrl+Tab isn't the field's.)
    function leave(e: KeyEvent, forward: bool) {
        if (e.modifiers & Qt.ControlModifier) { e.accepted = false; return }
        const to = field.nextItemInFocusChain(forward)
        if (to && to !== field) to.forceActiveFocus(forward ? Qt.TabFocusReason : Qt.BacktabFocusReason)
    }
    activeFocusOnTab: true
    Keys.onTabPressed: e => field.leave(e, true)
    Keys.onBacktabPressed: e => field.leave(e, false)
    wrapMode: TextEdit.Wrap
    textFormat: TextEdit.PlainText
    font.family: th.font; font.pixelSize: 14
    color: th.text
    selectByMouse: true
    Text {
        visible: !field.text && !field.preeditText
        x: field.leftPadding; y: field.topPadding
        width: field.width - field.leftPadding - field.rightPadding
        textFormat: Text.PlainText
        elide: Text.ElideRight
        text: field.hint
        font: field.font
        color: field.hintColor
    }
    FieldUnderline { th: field.th; field: field; box: field.box; bad: field.bad }
    Accessible.role: Accessible.EditableText
    Accessible.multiLine: true
    Accessible.name: field.label
}
