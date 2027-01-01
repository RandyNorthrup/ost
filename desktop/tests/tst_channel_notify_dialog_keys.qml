// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Manage notifications ▸ Customize by keyboard (ChannelNotifyDialog.qml,
// TASK-0857): the cards are one Tab stop, on the chosen one; Up and Down
// move along them without choosing, Enter and Space choose; the chosen
// card's boxes, Cancel and Save are a stop each, Save only while there is
// something to save; Esc closes, the focus back where it was. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.ChannelNotifyDialog { id: dlg; teamId: "team-1"; teamName: "Team" }

    KeyTestCase {
        name: "ChannelNotifyDialogKeys"

        /// (An answer is a new one each time, as the backend's.)
        property int answers: 0
        function answer(op, data, ok) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: "ch", ok: ok !== false, data: data, n: ++answers })
        }
        /// Opened from the stop outside it, its settings loaded.
        function start(mode) {
            dlg.chat = false
            opener.forceActiveFocus()
            dlg.start({ id: "ch", name: "Channel" })
            tryVerify(() => dlg.opened)
            answer("notify-load", { mode: mode || "mentions", follow_all: false, tag: true, channel_team: true, dsk: "" })
            compare(dlg.changed, false)
            chatBackend.mockCalls = []
        }
        function saves() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "customize") }

        function cleanup() { guarded(); theme.highContrast = false; dlg.close(); tryVerify(() => !dlg.visible) }

        function test_tab_order_and_the_cards_one_stop() {
            start("mentions")
            keyClick(Qt.Key_Tab)
            on("@mentions and replies", "Tab: the chosen card")
            keyClick(Qt.Key_Tab)
            on("Follow all new threads", "its first box")
            keyClick(Qt.Key_Tab)
            on("Tag mentions")
            keyClick(Qt.Key_Tab)
            on("Channel and team mentions")
            keyClick(Qt.Key_Tab)
            on("Cancel", "nothing changed: Save, last, is no stop")
            keyClick(Qt.Key_Tab)
            on("@mentions and replies", "round to the cards")
            keyClick(Qt.Key_Backtab)
            on("Cancel")
        }

        // High contrast fills Save with its light blue, once it is on.
        function test_the_outline_in_high_contrast() {
            theme.highContrast = true
            start("mentions")
            keyClick(Qt.Key_Tab)
            verify(Qt.colorEqual(outline(focused()).border.color, "#FFFFFF"), "on a black card")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Backtab)
            on("Save")
            ringSeenOn(focused().color)
        }

        function test_backtab_from_a_box_is_back_on_its_card() {
            start("mentions")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("Follow all new threads")
            keyClick(Qt.Key_Backtab)
            on("@mentions and replies")
        }

        // As Teams' radio group; only Save writes.
        function test_the_arrows_choose() {
            start("mentions")
            keyClick(Qt.Key_Tab)
            compare(dlg.mode, "mentions", "Tab alone chooses nothing")
            keyClick(Qt.Key_Down)
            on("Mute", "Down: the next card")
            compare(dlg.mode, "mute")
            keyClick(Qt.Key_Down)
            on("All new messages", "Down on the last goes round")
            compare(dlg.mode, "all")
            keyClick(Qt.Key_Up)
            on("Mute", "and Up back")
            keyClick(Qt.Key_Up)
            on("@mentions and replies")
            compare(dlg.mode, "mentions")
            compare(dlg.changed, false, "back where it was")
            keyClick(Qt.Key_Home)
            compare(dlg.mode, "all")
            keyClick(Qt.Key_Tab)
            on("Cancel", "Tab leaves the cards")
            keyClick(Qt.Key_Backtab)
            on("All new messages", "Shift+Tab: the chosen card")
            compare(saves().length, 0, "nothing is written")
        }
        // Before the settings are in, the arrows only move.
        function test_the_arrows_before_the_settings() {
            dlg.chat = false
            opener.forceActiveFocus()
            dlg.start({ id: "ch", name: "Channel" })
            tryVerify(() => dlg.opened)
            const was = dlg.mode
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Down)
            compare(dlg.mode, was)
            answer("notify-load", { mode: "all", follow_all: false, tag: true, channel_team: true, dsk: "" })
            compare(dlg.mode, "all")
            compare(dlg.changed, false)
        }

        // One press, one toggle; a box's arrows don't move to another card.
        function test_a_box_toggles_once_a_press() {
            start("mentions")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Space)
            compare(dlg.followAll, true)
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Return)
            compare(dlg.followAll, false)
            keyClick(Qt.Key_Down)
            on("Follow all new threads", "Down stays on the box")
            compare(dlg.mode, "mentions")
        }

        function test_save_once_and_kept_while_saving() {
            start("mentions")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("Cancel")
            keyClick(Qt.Key_Tab)
            on("Save", "something changed: a stop")
            keyClick(Qt.Key_Return)
            compare(saves().length, 1, "Enter saves")
            keyClick(Qt.Key_Space)
            compare(saves().length, 1, "not again while it saves")
            on("Save", "it keeps the focus while saving")
            answer("customize", null, false)
            keyClick(Qt.Key_Space)
            compare(saves().length, 2, "Space saves, once the first failed")
            answer("customize", null)
            tryVerify(() => !dlg.visible)
            tryVerify(() => opener.activeFocus, 1000, "saved: the focus back where it was")
        }

        function test_cancel_and_esc_close() {
            start("mentions")
            keyClick(Qt.Key_Backtab)
            on("Cancel")
            keyClick(Qt.Key_Space)
            tryVerify(() => !dlg.visible)
            tryVerify(() => opener.activeFocus)
            start("mentions")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Up)
            on("All new messages")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dlg.visible)
            tryVerify(() => opener.activeFocus)
            compare(saves().length, 0)
            // Opened again, the card the arrows left is forgotten.
            start("mentions")
            keyClick(Qt.Key_Tab)
            on("@mentions and replies")
        }

        // A chat's dialog has two cards; the arrows pass over the hidden one.
        function test_a_chats_two_cards() {
            dlg.chat = true
            opener.forceActiveFocus()
            dlg.start({ id: "ch", name: "Chat", muted: false })
            tryVerify(() => dlg.opened)
            keyClick(Qt.Key_Tab)
            on("All new messages")
            keyClick(Qt.Key_Down)
            on("Mute")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Tab)
            on("Follow all new threads")
            keyClick(Qt.Key_Tab)
            on("Everyone mentions")
        }

        // The settings arrive as Mute: the box under the focus goes with its card.
        function test_a_box_hidden_under_the_focus() {
            dlg.chat = false
            opener.forceActiveFocus()
            dlg.start({ id: "ch", name: "Channel" })
            tryVerify(() => dlg.opened)
            dlg.mode = "mentions"
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("Follow all new threads")
            answer("notify-load", { mode: "mute", follow_all: false, tag: true, channel_team: true, dsk: "" })
            on("Mute", "on to the chosen card")
            keyClick(Qt.Key_Tab)
            on("Cancel")
        }

        // In a low window the dialog scrolls to what gets the focus.
        function test_the_focus_scrolls_into_sight() {
            start("mentions")
            const flick = dlg.contentItem.children[0]
            flick.height = 150
            keyClick(Qt.Key_Tab)
            on("@mentions and replies")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("Tag mentions")
            const y = focused().mapToItem(flick, 0, 0).y
            verify(y >= 0 && y + focused().height <= flick.height, "in sight: " + y)
            dlg.contentItem.children[0].height = Qt.binding(() => dlg.contentItem.height - 24 - 31.3)
        }

        function test_the_mouse_still_works_without_an_outline() {
            start("mentions")
            const cards = []
            const walk = it => { if (it.Accessible.role === Accessible.RadioButton) cards.push(it); for (const c of it.children) walk(c) }
            walk(dlg.contentItem)
            mouseClick(cards[2], 100, 20)
            compare(dlg.mode, "mute")
            verify(!cards[2].activeFocus, "a click takes no focus")
        }
    }
}
