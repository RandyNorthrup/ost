// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage team ▸ Settings by keyboard (TeamSettingsView.qml, TASK-0857): the
// sections' headers, the buttons, the check boxes, the Giphy filter and its
// list, the Shifts switch and the full-screen code's Close. A change makes
// the settings anew: the box keeps the focus. Generate and the code's own
// buttons take turns, and the keyboard goes along. Real key events, offscreen
// (tools/ci/qml-tests.sh).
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
        sourceComponent: Ost.TeamSettingsView { teamId: "team-1"; teamThread: "19:t"; team: ({ name: "Team", owner: true }) }
    }
    Rectangle { id: after; objectName: "after"; y: 860; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "TeamSettingsKeys"
        scene: top
        readonly property var v: made.item
        property int answers: 0

        function answer(op, data, ok) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: "19:t", ok: ok !== false, data: data, n: ++answers })
        }
        /// The view with only these sections open, the settings loaded.
        function show(open, code) {
            made.active = false
            made.active = true
            const o = {}
            open.forEach(k => o[k] = true)
            v.open = o
            answer("team-settings-load", { settings: { userSettings: {}, guestSettings: {} }, tags: { only_owners: false, disallowed_sources: [] }, code: code || "" })
            before.forceActiveFocus()
            waitForRendering(v)
            chatBackend.mockCalls = []
            backend.mockCalls = []
        }
        function asked(op) { return chatBackend.mockCalls.filter(c => c[1] === op).map(c => c[4]) }
        /// Tab until the focus is on `name`.
        function reach(name) {
            for (let i = 0; i < 40 && focusName() !== name; i++) keyClick(Qt.Key_Tab)
            on(name)
        }

        readonly property var heads: ["Team details, Edit team name, description, privacy, and picture",
            "Member permissions, Enable channel creation, adding apps, and more", "Guest permissions, Enable channel creation",
            "@mentions, Choose who can use team, channel, and group @mentions",
            "Team code, Share this code so people can join the team directly - you won't get join requests",
            "Fun stuff, Allow memes, GIFs, or stickers", "Tags, Automatically apply tags from other apps"]

        function test_headers_in_order_and_open_once() {
            show([])
            tabs(heads)
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on(heads[6])
            keyClick(Qt.Key_Space)
            compare(v.open.tags, true, "one press opens it")
            tabs(["Automatically apply tags from other apps. Shifts"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            compare(v.open.tags, false)
        }

        function test_details_buttons_open_their_dialogs() {
            show(["details"])
            tabs([heads[0], "Edit"])
            keyClick(Qt.Key_Return)
            tryVerify(() => v.editDialogForTest().opened)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !v.editDialogForTest().visible)
            on("Edit", "Esc: back")
            tabs(["Change picture"])
            keyClick(Qt.Key_Space)
            tryVerify(() => v.pictureDialogForTest().opened)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !v.pictureDialogForTest().visible)
            on("Change picture")
        }

        function test_a_box_keeps_the_focus_as_the_settings_change() {
            show(["guests"])
            const box = "Allow guests to create and update channels"
            reach(box)
            compare(focused().Accessible.checked, false)
            keyClick(Qt.Key_Space)
            compare(asked("team-settings"), [JSON.stringify({ guestSettings: { createTopic: true, updateTopic: true } })])
            on(box, "shown at once: still on it")
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Space)
            compare(asked("team-settings").length, 1, "nothing while it saves, as a click")
            answer("team-settings", { settings: { userSettings: {}, guestSettings: { createTopic: true } } })
            on(box, "saved: still on it")
            keyClick(Qt.Key_Return)
            compare(asked("team-settings").length, 2)
            answer("team-settings", { settings: { userSettings: {}, guestSettings: {} } })
            tabs(["Allow guests to delete channels"])
        }

        function test_the_code_buttons_take_turns() {
            show(["code"])
            reach("Generate")
            keyClick(Qt.Key_Return)
            compare(asked("team-code"), ["generate"])
            answer("team-code", { code: "abc123" })
            on("Full screen", "Generate went: on to the code's buttons")
            tabs(["Reset", "Remove", "Copy"])
            keyClick(Qt.Key_Space)
            compare(backend.mockCalls.filter(c => c[0] === "copyText"), [["copyText", "abc123"]])
            keyClick(Qt.Key_Backtab)
            on("Remove")
            keyClick(Qt.Key_Space)
            compare(asked("team-code"), ["generate", "remove"])
            answer("team-code", { code: "" })
            tryVerify(() => focusName().startsWith("Team code, "), 1000, "removed: up to the section, not on Generate")
            keyClick(Qt.Key_Tab)
            on("Generate")
            compare(asked("team-code"), ["generate", "remove"])
        }

        function test_the_code_full_screen() {
            show(["code"], "abc123")
            reach("Full screen")
            keyClick(Qt.Key_Return)
            tabs(["Close"])
            keyClick(Qt.Key_Space)
            on("Full screen")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Escape)
            on("Full screen", "Esc too")
        }

        function test_the_giphy_filters_list() {
            show(["fun"])
            const filter = "Filter out inappropriate content using one of the settings below:"
            const g = "G (based on the GIPHY Content Rating)", pg = "PG (based on the GIPHY Content Rating)"
            reach("Enable Giphy for this team")
            tabs([filter])
            keyClick(Qt.Key_Down)
            on(pg, "on the one it has")
            keyClick(Qt.Key_Escape)
            on(filter)
            keyClick(Qt.Key_Space)
            on(pg)
            keyClick(Qt.Key_Up)
            on(g)
            keyClick(Qt.Key_Tab)
            on(filter, "Tab closes the list")
            compare(asked("team-settings").length, 0)
            keyClick(Qt.Key_Return)
            on(pg)
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Return)
            on(filter)
            compare(asked("team-settings"), [JSON.stringify({ userSettings: { giphyRating: 0 } })])
            tabs(["Enable stickers and memes", "Allow memes to be uploaded"])
        }

        function test_shifts_once() {
            show(["tags"])
            reach("Automatically apply tags from other apps. Shifts")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Return)
            compare(asked("team-tag-settings"), [JSON.stringify({ shifts: false }), JSON.stringify({ shifts: false })])
        }

        function test_not_an_owner_the_headers_alone() {
            show(["details", "members", "tags", "fun"])
            v.team = { name: "Team", owner: false }
            tabs(heads)
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_scrolls_and_a_section_closed_around_the_keyboard() {
            show(["members", "fun"])
            v.height = 300
            reach("Give members the option to edit their messages")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 0 && y + focused().height <= v.height, "in sight: " + y)
            v.toggle("members")
            on(heads[1])
        }
    }
}
