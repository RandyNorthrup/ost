// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage channel ▸ Settings ▸ Moderation by keyboard (ChannelModeration.qml,
// TASK-0857): the dropdown opens its list on the chosen row; the radios are
// one Tab stop; the moderators' card opens by keyboard too, its people an
// arrow away; Manage and the check boxes a stop each. A change that fails
// hides all but the dropdown while it loads: the focus waits there. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: page
        active: false
        y: 100; width: 800; height: 400
        sourceComponent: Ost.ChannelModeration { teamId: "team-1"; channelId: "ch" }
    }
    Rectangle { id: after; objectName: "after"; y: 700; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ChannelModerationKeys"
        scene: top

        property int answers: 0
        function answer(op, data, ok) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: "ch", ok: ok !== false, data: data, n: ++answers })
        }
        function load(post, canChange) {
            page.active = false
            page.active = true
            page.item.canChange = canChange !== false
            answer("channel-settings-load", {
                settings: { post: post, replies: true, pins: true, bots: true, connectors: true },
                owners: [{ mri: "8:orgid:o1", name: "Olga" }],
                moderators: [{ mri: "8:orgid:m1", name: "Mo" }, { mri: "8:orgid:m2", name: "Max" }]
            })
            chatBackend.mockCalls = []
            before.forceActiveFocus()
            waitForRendering(page.item)
        }
        /// What the channel was asked to change, each as written.
        function changes() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "channel-settings").map(c => JSON.parse(c[4])) }

        function test_moderation_off_two_stops() {
            load(0)
            tabs(["Channel moderation", "Everyone can start a new post"])
            keyClick(Qt.Key_Tab)
            onStop("after", "the radios are one stop")
            keyClick(Qt.Key_Backtab)
            on("Everyone can start a new post")
            keyClick(Qt.Key_Backtab)
            on("Channel moderation")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_radios_arrows_move_and_a_press_picks_once() {
            load(2)
            tabs(["Channel moderation", "Everyone except guests can start a new post"])
            keyClick(Qt.Key_Up)
            on("Everyone can start a new post")
            compare(changes().length, 0, "the arrows write nothing")
            keyClick(Qt.Key_Space)
            compare(changes(), [{ post: 0 }])
            keyClick(Qt.Key_Space)
            compare(changes().length, 1, "chosen already")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(changes().length, 1, "nothing while it saves, as a click")
            answer("channel-settings", { settings: { post: 0 }, moderators: [] })
            on("Everyone except guests can start a new post", "saved: the focus stays")
            keyClick(Qt.Key_Return)
            compare(changes(), [{ post: 0 }, { post: 2 }])
        }

        function test_the_dropdowns_list() {
            load(0)
            tabs(["Channel moderation"])
            const opts = page.item.data.find(d => d.contentItem && d.parent.Accessible && d.parent.Accessible.name === "Channel moderation")
            keyClick(Qt.Key_Return)
            tryVerify(() => opts.opened)
            on("Off", "on the chosen row")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !opts.visible)
            on("Channel moderation", "Esc: back on the dropdown")
            keyClick(Qt.Key_Down)
            tryVerify(() => opts.opened)
            on("Off")
            keyClick(Qt.Key_Tab)
            tryVerify(() => !opts.visible)
            on("Channel moderation", "Tab closes the list")
            keyClick(Qt.Key_Space)
            tryVerify(() => opts.opened)
            on("Off")
            keyClick(Qt.Key_Up)
            on("On")
            compare(changes().length, 0)
            keyClick(Qt.Key_Return)
            tryVerify(() => !opts.visible)
            on("Channel moderation", "picked: back on the dropdown")
            compare(changes().length, 1)
            compare(changes()[0].post, 1)
        }

        function test_moderation_on_order_and_boxes() {
            load(1)
            tabs(["Channel moderation", "Team owners, Mo, Max", "Manage", "Allow members to reply to channel messages",
                  "Allow members to pin channel messages", "Allow bots to submit channel messages"])
            keyClick(Qt.Key_Space)
            compare(changes(), [{ bots: false }])
            compare(focused().Accessible.checked, false)
            answer("channel-settings", { settings: { post: 1, replies: true, pins: true, bots: false }, moderators: [] })
            on("Allow bots to submit channel messages", "saved: the focus stays")
            keyClick(Qt.Key_Return)
            compare(changes(), [{ bots: false }, { bots: true }])
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_the_moderators_card() {
            load(1)
            tabs(["Channel moderation", "Team owners, Mo, Max"])
            keyClick(Qt.Key_Return)
            on("Olga", "the card, on its first person")
            keyClick(Qt.Key_Down)
            on("Mo", "Down goes on into the next group")
            keyClick(Qt.Key_End)
            on("Max")
            keyClick(Qt.Key_Escape)
            on("Team owners, Mo, Max", "Esc: back on who they are")
            keyClick(Qt.Key_Space)
            on("Olga", "from the top again")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Space)
            compare(chatBackend.mockCalls.filter(c => c[0] === "openChatWith"), [["openChatWith", "m1", "Mo"]])
            on("Team owners, Mo, Max")
        }

        // The pointer rests on who they are, and the card is open for it.
        function test_the_card_open_by_the_mouse() {
            load(1)
            tabs(["Channel moderation", "Team owners, Mo, Max"])
            page.item.openCardForTest()
            tryVerify(() => named(top.Window.contentItem, "Olga").length === 1)
            on("Team owners, Mo, Max", "the mouse's card takes no focus")
            keyClick(Qt.Key_Return)
            on("Olga", "by keyboard now, on its first person")
            keyClick(Qt.Key_Escape)
            on("Team owners, Mo, Max")
        }

        function test_manage_opens_the_dialog_and_esc_comes_back() {
            load(1)
            tabs(["Channel moderation", "Team owners, Mo, Max", "Manage"])
            keyClick(Qt.Key_Return)
            const d = page.item.dialogForTest()
            tryVerify(() => d.opened)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !d.visible)
            on("Manage")
        }

        function test_a_failed_change_keeps_the_keyboard_on_the_dropdown() {
            load(1)
            tabs(["Channel moderation", "Team owners, Mo, Max", "Manage", "Allow members to reply to channel messages"])
            keyClick(Qt.Key_Space)
            answer("channel-settings", null, false)
            on("Channel moderation", "all else is hidden while it loads")
            keyClick(Qt.Key_Return)
            on("Channel moderation", "no list while it loads")
        }

        // Nothing to change: no stop but the moderators.
        function test_not_an_owner() {
            load(1, false)
            tabs(["Team owners, Mo, Max"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            load(0, false)
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_the_mouse_takes_no_focus() {
            load(1)
            const box = named(page.item, "Allow bots to submit channel messages")[0]
            mouseClick(box, 16, 16)
            compare(changes(), [{ bots: false }])
            verify(before.activeFocus)
        }
    }
}
