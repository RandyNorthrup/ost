// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A channel's menu by keyboard (ChannelMenu.qml, TASK-0857): Manage
// notifications' flyout is a submenu (Enter or Right in, Up and Down round,
// Left or Esc back on its row, Tab out of the menu); the Archive, Delete and
// Leave dialogs' buttons and check box are a Tab stop each, and Esc gives the
// focus back. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { id: opener; objectName: "opener"; x: 500; width: 20; height: 20; activeFocusOnTab: true }
    Rectangle { id: after; objectName: "after"; x: 540; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        sourceComponent: Ost.ChannelMenu {
            teamId: "team-1"; teamName: "Team"
            channel: ({ id: "ch", name: "Channel", owner: true, channel_type: 1, notify: "mentions" })
        }
    }

    KeyTestCase {
        id: t
        name: "ChannelMenuKeys"
        scene: top
        readonly property var cm: made.item
        readonly property var flyout: cm.data.find(d => d.choices !== undefined)

        function acts(op) { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && (!op || c[1] === op)) }
        /// The menu open by keyboard, on Manage notifications.
        function onNotifyRow() {
            opener.forceActiveFocus()
            cm.showFor(opener)
            tryVerify(() => cm.menu.opened)
            const i = cm.menu.items.findIndex(m => m.key === "notify")
            verify(i > 0)
            for (let n = 0; n < cm.menu.items.length && cm.menu.current !== i; n++) keyClick(Qt.Key_Down)
            compare(cm.menu.current, i)
            chatBackend.mockCalls = []
        }
        function cleanup() {
            guarded()
            cm.closeAllForTest()
            cm.leaveDialogForTest().close()
            tryVerify(() => !cm.menu.visible && !flyout.visible)
        }

        function test_the_flyout_as_a_submenu() {
            onNotifyRow()
            keyClick(Qt.Key_Right)
            on("All new messages", "Right: into the flyout")
            keyClick(Qt.Key_Down)
            on("@mentions and replies")
            keyClick(Qt.Key_Down)
            on("Mute")
            keyClick(Qt.Key_Down)
            on("Customize")
            keyClick(Qt.Key_Down)
            on("All new messages", "round, as menus go")
            keyClick(Qt.Key_Left)
            tryVerify(() => !flyout.visible)
            verify(cm.menu.opened, "Left closes the flyout alone")
            onStop("Manage notifications", "back on its row")
            keyClick(Qt.Key_Return)
            on("All new messages", "Enter: from the first again")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !flyout.visible)
            verify(cm.menu.opened, "Esc too")
            onStop("Manage notifications")
            compare(acts().length, 0)
        }

        function test_a_choice_acts_once_and_closes_all() {
            onNotifyRow()
            keyClick(Qt.Key_Space)
            on("All new messages")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            on("Mute")
            keyClick(Qt.Key_Return)
            tryVerify(() => !cm.menu.visible && !flyout.visible)
            compare(acts().map(c => [c[1], c[4]]), [["notify", "mute"]])
            tryVerify(() => opener.activeFocus, 1000, "the focus back on what opened the menu")
        }

        function test_customize_opens_its_dialog() {
            onNotifyRow()
            keyClick(Qt.Key_Return)
            on("All new messages")
            keyClick(Qt.Key_End)
            on("Customize")
            keyClick(Qt.Key_Space)
            tryVerify(() => cm.notifyDialog && cm.notifyDialog.opened)
            tryVerify(() => !cm.menu.visible)
            compare(acts("notify-load").length, 1, "once")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !cm.notifyDialog.visible)
            tryVerify(() => opener.activeFocus)
        }

        function test_tab_leaves_the_menu() {
            onNotifyRow()
            keyClick(Qt.Key_Return)
            on("All new messages")
            keyClick(Qt.Key_Tab)
            tryVerify(() => !cm.menu.visible && !flyout.visible)
            onStop("after", "on from what opened the menu")
        }

        // The mouse opens it as before: the menu keeps the keyboard.
        function test_opened_by_the_mouse() {
            opener.forceActiveFocus()
            cm.showFor(opener)
            tryVerify(() => cm.menu.opened)
            const row = named(cm.menu.contentItem, "Manage notifications")[0]
            mouseClick(row, 20, 10)
            tryVerify(() => flyout.opened)
            verify(cm.menu.owns(focused()), "the focus stays in the menu")
            const choice = named(flyout.contentItem, "Mute")[0]
            mouseClick(choice, 60, 20)
            compare(acts("notify").length, 1)
        }

        function test_archive() {
            opener.forceActiveFocus()
            cm.archiveForTest()
            tabs(["Make the SharePoint folder read-only for team members", "Cancel", "Archive"])
            keyClick(Qt.Key_Tab)
            on("Make the SharePoint folder read-only for team members", "round in the dialog")
            keyClick(Qt.Key_Space)
            compare(focused().Accessible.checked, true, "toggled once")
            keyClick(Qt.Key_Backtab)
            on("Archive")
            keyClick(Qt.Key_Return)
            compare(acts("archive").map(c => c[4]), [JSON.stringify({ readOnly: true })])
            tryVerify(() => opener.activeFocus)
        }

        function test_delete_cancel_and_esc() {
            opener.forceActiveFocus()
            cm.deleteForTest()
            tabs(["Cancel"])
            keyClick(Qt.Key_Space)
            tryVerify(() => opener.activeFocus)
            cm.deleteForTest()
            tabs(["Cancel", "Delete"])
            keyClick(Qt.Key_Escape)
            tryVerify(() => opener.activeFocus)
            compare(acts("delete-channel").length, 0)
        }

        // The last owner can't leave: the button under the keyboard goes.
        function test_leave_gone_under_the_focus() {
            opener.forceActiveFocus()
            const d = cm.leaveDialogForTest()
            d.start(cm.channel)
            tabs(["Cancel", "Leave channel"])
            chatBackend.channelActionResult = JSON.stringify({ op: "channel-members", channel: "ch", ok: true, data: { members: [{ owner: true }, {}] } })
            compare(d.lastOwner, true)
            on("OK")
            keyClick(Qt.Key_Return)
            tryVerify(() => opener.activeFocus)
            compare(acts("leave-channel").length, 0)
        }

        function init() {
            guard()
            chatBackend.mockCalls = []
        }
    }
}
