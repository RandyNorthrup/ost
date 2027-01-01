// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage channel by keyboard (ManageChannel.qml, TASK-0857): the tabs are one
// Tab stop, on the open one, the arrows moving and Enter or Space opening;
// General's radios one; the sections' headers and the buttons one each. What
// comes in anew (members, invites) leaves the keyboard where it was, or next
// to it. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1000; height: 800
        property string channelId: ""
        sourceComponent: Ost.ManageChannel { teamId: "team-1"; teamName: "Team"; channelId: made.channelId }
    }
    Rectangle { id: after; objectName: "after"; y: 860; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ManageChannelKeys"
        scene: top
        readonly property var v: made.item
        property int answers: 0

        function answer(op, data, ok) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: made.channelId, ok: ok !== false, data: data, n: ++answers })
        }
        function show(channel) {
            made.active = false
            chatBackend.teamsJson = JSON.stringify([{ id: "team-1", name: "Team", owner: true, channels: [
                { id: "gen", name: "General", general: true }, { id: "priv", name: "Private", channel_type: 1, owner: true },
                { id: "shared", name: "Shared", channel_type: 2, owner: true }] }])
            made.channelId = channel
            made.active = true
            waitForRendering(v)
            before.forceActiveFocus()
            chatBackend.mockCalls = []
        }
        function asked(op) { return chatBackend.mockCalls.filter(c => c[1] === op).map(c => c[4]) }

        function test_tabs_one_stop() {
            show("priv")
            compare(v.tab, "members")
            tabs(["Members"])
            keyClick(Qt.Key_Right)
            on("Settings")
            keyClick(Qt.Key_End)
            on("Tags")
            keyClick(Qt.Key_Right)
            on("Tags", "no round")
            compare(v.tab, "members", "the arrows open nothing")
            tabs(["More options"])
            keyClick(Qt.Key_Backtab)
            on("Members", "back on the open tab, not on the one left")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(v.tab, "settings")
            on("Settings", "the focus stays on the tab")
            tabs(["More options", "Channel details"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("Settings")
        }

        function test_more_options() {
            show("gen")
            tabs(["Settings", "More options"])
            keyClick(Qt.Key_Return)
            onStop("Go to channel", "the menu, on its first row")
            keyClick(Qt.Key_Escape)
            on("More options")
        }

        function test_generals_settings() {
            show("gen")
            answer("moderation-load", { general: 1 })
            const recommended = "Anyone can post; show alert that posting will notify everyone (recommended for large teams)"
            tabs(["Settings", "More options", "Channel details", "Edit channel name, description, and layout", "Moderation", recommended])
            keyClick(Qt.Key_Tab)
            onStop("after", "the radios are one stop")
            keyClick(Qt.Key_Backtab)
            on(recommended)
            keyClick(Qt.Key_Down)
            on("Only owners can post messages")
            compare(asked("moderation").length, 0)
            keyClick(Qt.Key_Space)
            compare(asked("moderation"), ["2"])
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            compare(asked("moderation").length, 1, "nothing while it saves, as a click")
            answer("moderation", { general: 2 })
            on(recommended, "saved: the focus stays")
            keyClick(Qt.Key_Return)
            compare(asked("moderation"), ["2", "1"])
        }

        function test_edit_and_a_section_once() {
            show("gen")
            tabs(["Settings", "More options", "Channel details"])
            keyClick(Qt.Key_Space)
            compare(v.detailsOpen, false)
            tabs(["Moderation"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            compare(v.detailsOpen, true)
            tabs(["Edit channel name, description, and layout"])
            keyClick(Qt.Key_Return)
            tryVerify(() => named(top.Window.contentItem, "Cancel").length > 0 || focusName() !== "Edit channel name, description, and layout")
            keyClick(Qt.Key_Escape)
            on("Edit channel name, description, and layout", "Esc out of the dialog: back")
            v.detailsOpen = false
            on("Channel details", "closed around the keyboard")
        }

        function test_members_keep_the_keyboard_as_they_come_in() {
            show("priv")
            answer("channel-members", { members: [{ name: "Ola", mri: "1", owner: true }, { name: "Ann", mri: "2" }] })
            tabs(["Members", "More options", "Add member"])
            keyClick(Qt.Key_Tab)
            onStop("Search members")
            tabs(["Owners (1)", "Members and guests (1)"])
            keyClick(Qt.Key_Space)
            compare(named(v, "Members and guests (1)")[0].parent.open, true)
            answer("channel-members", { members: [{ name: "Ola", mri: "1", owner: true }, { name: "Ann", mri: "2" }, { name: "Bob", mri: "3" }] })
            on("Members and guests (2)", "still on the section")
            compare(named(v, "Members and guests (2)")[0].parent.open, true, "still open")
            keyClick(Qt.Key_Return)
            compare(named(v, "Members and guests (2)")[0].parent.open, false)
        }

        function test_the_ways_to_share() {
            show("shared")
            tabs(["Members", "More options", "Share with people", "More ways to share"])
            keyClick(Qt.Key_Return)
            onStop("Share with people", "the menu, on its first row")
            verify(focused().Accessible.role === Accessible.MenuItem)
            keyClick(Qt.Key_Escape)
            on("More ways to share")
        }

        function test_invites_answered() {
            show("shared")
            v.tab = "invites"
            const inv = (id, state) => ({ id: id, inviteeMri: "8:orgid:" + id, state: state })
            const load = l => answer("shared-with", { invitations: { invitations: l } })
            load([inv("a", "Sent"), inv("b", "Pending"), inv("c", "Pending"), inv("d", "Pending")])
            waitForRendering(v)
            const row = () => { for (let p = focused(); p; p = p.parent) if (p.buttons) return p.modelData.id; return "" }
            tabs(["Invites and requests", "More options", "Deny", "Approve"])
            compare(row(), "b", "an invite only sent has nothing to press")
            keyClick(Qt.Key_Space)
            compare(asked("channel-invitation"), [JSON.stringify({ id: "b", action: "approve" })])
            load([inv("a", "Sent"), inv("b", "Pending"), inv("c", "Pending"), inv("d", "Pending")])
            on("Approve")
            compare(row(), "b", "the same list again: the same button")
            load([inv("a", "Sent"), inv("c", "Pending"), inv("d", "Pending")])
            on("Invites and requests", "answered: the tabs, not the next one's Approve")
            tabs(["More options", "Deny"])
            compare(row(), "c")
            load([inv("a", "Sent")])
            on("Invites and requests", "none left")
            compare(asked("channel-invitation").length, 1)
        }

        function test_a_tab_closed_around_the_keyboard() {
            show("gen")
            tabs(["Settings", "More options", "Channel details"])
            v.tab = "analytics"
            on("Analytics")
        }
    }
}
