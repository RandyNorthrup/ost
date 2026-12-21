// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// Teams' reaction picker (reaction-picker-root, measured in the client):
// 317 x 372, the emoji panel on a Fluent surface (depth 16, radius 4).
// Picking an emoticon emits picked(key, on) and closes.
Popup {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    // (No meeting's people: reactions; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    property string messageId
    // Our reactions on the message (pills with mine set).
    property var mine: []
    // Choosing a default reaction (Customize): no customize button, no undo.
    property bool customizing: false
    signal picked(string key, bool on)
    signal customize()
    signal addCustomEmoji()
    width: 317; height: 372; padding: 0
    modal: false; focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
    onOpened: panel.reset()
    // Test hook (the tones of an emoticon in Recent's first row).
    function tonesForTest(id) { panel.tonesForTest(id) }
    contentItem: EmojiPanel {
        id: panel
        active: root.visible
        messageId: root.messageId
        mine: root.mine
        customizing: root.customizing
        // The org's custom emoji react too (not when choosing defaults).
        customSection: !root.customizing
        onAddCustomEmoji: { root.close(); root.addCustomEmoji() }
        onPicked: (key, on) => root.picked(key, on)
        onCustomize: root.customize()
        onDone: root.close()
    }
}
