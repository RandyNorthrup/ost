// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "focus_within.mjs" as FocusWithin

// A group chat's Manage notifications ▸ flyout (Teams' conversation
// notification settings popover), as the chat list's row menu has it, for
// the conversation header's More chat options (TASK-0613): "Select what
// content notifies you", All new messages and Mute ("Customized" after the
// current one when you changed its parts), a line, Customize.
// By keyboard (TASK-0857) it is a submenu, as MenuPopup's are: Enter, Space or
// Right on its row open it on the first choice, Up and Down go round, Enter or
// Space picks (the arrows alone don't: a choice goes to Teams at once), Left
// or Esc is back on the row, and Tab leaves the menu.
Popup {
    id: chatNotifyFlyout
    /// The group chat (an id) and whether it's muted.
    property string chatId
    property bool muted: false
    /// The window's theme and chat backend (its creator passes them in).
    property Theme th
    property var backend: null
    /// A choice made: close the menu it came from.
    signal done()
    /// Customize: the chat's notification dialog.
    signal customize()
    padding: 4
    width: 290 + 8
    background: FluentSurface { depth: 16; radius: 4; color: chatNotifyFlyout.th.surface }
    property var state_: null
    function load() {
        state_ = null; chatNotifyFlyout.backend.channelAction("chat-notify-load", "", chatNotifyFlyout.chatId, "")
        // (Asked for again by its row's keys while the pointer has it open:
        // the keys go into it, as into a submenu.)
        byKeys = rowHasRing()
        if (opened) toFirst()
    }
    /// Opened by keyboard it takes the focus, and closing gives it back (Qt's
    /// Popup does); by the mouse the menu keeps it.
    property bool byKeys: false
    focus: byKeys
    onOpened: toFirst()
    onClosed: byKeys = false
    /// Whether the menu it opens from is used by keyboard: its row under the
    /// focus shows the outline, the one thing in it that starts outside it.
    /// (Reading its border would arm QTBUG-137166.)
    function rowHasRing() {
        const row = parent ? parent.Window.activeFocusItem : null
        if (!row || !FocusWithin.within(row, parent)) return false
        return Array.from(row.children).some(c => c.visible && c.x === -2 && c.y === -2)
    }
    function toFirst() {
        if (!byKeys) return
        rows.current = null
        rows.lastIndex = -1
        rows.forceActiveFocus(Qt.TabFocusReason)
    }
    /// Tab: out of the menu too, on past what opened it (Shift+Tab: onto it).
    function tabOut(forward) {
        const w = contentItem.Window.window
        close(); done()
        const on = forward && w && w.activeFocusItem ? w.activeFocusItem.nextItemInFocusChain(true) : null
        if (on) on.forceActiveFocus(Qt.TabFocusReason)
    }
    function choose(mode, now) { close(); done(); if (!now) chatNotifyFlyout.backend.channelAction("chat-notify", "", chatId, mode) }
    function pickCustomize() { close(); done(); customize() }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: chatNotifyFlyout.th.focusRing(over)
    }
    Connections {
        target: chatNotifyFlyout.backend
        enabled: chatNotifyFlyout.visible
        function onChannelActionResultChanged() {
            const r = JSON.parse(chatNotifyFlyout.backend.channelActionResult || "{}")
            if (r.op === "chat-notify-load" && r.channel === chatNotifyFlyout.chatId && r.ok) chatNotifyFlyout.state_ = r.data
        }
    }
    readonly property string current: state_ ? state_.preset : (chatNotifyFlyout.muted ? "mute" : "all")
    readonly property var choices: [
        { mode: "all", icon: "alert-on-20", label: qsTr("All new messages"), hint: qsTr("New messages, all @mentions, and replies to followed threads") },
        { mode: "mute", icon: "alert-off-20", label: qsTr("Mute"), hint: qsTr("You'll still be notified for personal mentions and replies to followed threads") }
    ]
    contentItem: RovingColumn {
        id: rows
        readonly property int backKey: Application.layoutDirection === Qt.RightToLeft ? Qt.Key_Right : Qt.Key_Left
        items: [choiceRep, nCustom]
        wrap: true
        Keys.onTabPressed: chatNotifyFlyout.tabOut(true)
        Keys.onBacktabPressed: chatNotifyFlyout.tabOut(false)
        Keys.onLeftPressed: e => { e.accepted = e.key === rows.backKey; if (e.accepted) chatNotifyFlyout.close() }
        Keys.onRightPressed: e => { e.accepted = e.key === rows.backKey; if (e.accepted) chatNotifyFlyout.close() }
        spacing: 2
        Text {
            width: 290; height: 32
            leftPadding: 8; rightPadding: 8
            verticalAlignment: Text.AlignVCenter
            text: qsTr("Select what content notifies you")
            font.family: chatNotifyFlyout.th.font; font.pixelSize: 12; font.weight: Font.DemiBold
            color: chatNotifyFlyout.th.textSecondary
        }
        Repeater {
            id: choiceRep
            model: chatNotifyFlyout.choices
            Rectangle {
                id: nChoice
                required property var modelData
                readonly property bool current: chatNotifyFlyout.current === modelData.mode
                width: 290; height: 64; radius: 4
                color: nHover.hovered ? chatNotifyFlyout.th.menuHover : "transparent"
                FluentIcon { visible: nChoice.current; x: 4; y: 8; size: 16; name: "checkmark-16"; color: chatNotifyFlyout.th.onFill(nChoice, chatNotifyFlyout.th.textStrong) }
                FluentIcon { x: 24; y: 6; size: 20; name: nChoice.modelData.icon; color: chatNotifyFlyout.th.onFill(nChoice, nHover.hovered ? chatNotifyFlyout.th.text : chatNotifyFlyout.th.textStrong) }
                Column {
                    x: 50; y: 6; width: 232
                    Row {
                        spacing: 4
                        Text { textFormat: Text.PlainText; text: nChoice.modelData.label; font.family: chatNotifyFlyout.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: chatNotifyFlyout.th.onFill(nChoice, nHover.hovered ? chatNotifyFlyout.th.text : chatNotifyFlyout.th.textStrong) }
                        // Teams' "Customized" label after the
                        // current preset.
                        Rectangle {
                            visible: nChoice.current && !!chatNotifyFlyout.state_ && chatNotifyFlyout.state_.customized
                            anchors.verticalCenter: parent.verticalCenter
                            width: custText.implicitWidth + 8; height: 18; radius: 4
                            color: "transparent"; border.color: chatNotifyFlyout.th.divider; border.width: 0.67
                            Text { id: custText; anchors.centerIn: parent; text: qsTr("Customized"); font.family: chatNotifyFlyout.th.font; font.pixelSize: 12; color: chatNotifyFlyout.th.onFill(nChoice, chatNotifyFlyout.th.textSecondary) }
                        }
                    }
                    Text { width: 232; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: nChoice.modelData.hint; font.family: chatNotifyFlyout.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight; color: chatNotifyFlyout.th.onFill(nChoice, chatNotifyFlyout.th.textSecondary) }
                }
                HoverHandler { id: nHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: chatNotifyFlyout.choose(nChoice.modelData.mode, nChoice.current) }
                FocusOutline {}
                Accessible.onPressAction: chatNotifyFlyout.choose(nChoice.modelData.mode, nChoice.current)
                Accessible.role: Accessible.RadioButton
                Accessible.checked: nChoice.current
                Accessible.name: modelData.label
            }
        }
        Item {
            width: 290; height: 5
            Rectangle { anchors.verticalCenter: parent.verticalCenter; x: -5; width: 300; height: chatNotifyFlyout.th.tableBorder; color: chatNotifyFlyout.th.divider }
        }
        Rectangle {
            id: nCustom
            width: 290; height: 32; radius: 4
            color: nCustomHover.hovered ? chatNotifyFlyout.th.menuHover : "transparent"
            FluentIcon { x: 24; anchors.verticalCenter: parent.verticalCenter; size: 20; name: "options-20"; color: chatNotifyFlyout.th.onFill(nCustom, nCustomHover.hovered ? chatNotifyFlyout.th.text : chatNotifyFlyout.th.textStrong) }
            Text { x: 48; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Customize"); font.family: chatNotifyFlyout.th.font; font.pixelSize: 14; color: chatNotifyFlyout.th.onFill(nCustom, nCustomHover.hovered ? chatNotifyFlyout.th.text : chatNotifyFlyout.th.textStrong) }
            HoverHandler { id: nCustomHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: chatNotifyFlyout.pickCustomize() }
            FocusOutline {}
            Accessible.onPressAction: chatNotifyFlyout.pickCustomize()
            Accessible.role: Accessible.MenuItem
            Accessible.name: qsTr("Customize")
        }
    }
}
