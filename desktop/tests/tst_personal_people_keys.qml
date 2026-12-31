// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A personal account's People by keyboard (PersonalPeopleView.qml,
// TASK-0857): the two views, the contacts and the blocked people are one Tab
// stop each, the rest one apiece; in a list Up and Down go from person to
// person, Left and Right along their row. The contacts come in anew every
// minute: the keyboard stays with its person, or goes to who took their
// place. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    // (The app's window, as the view reads it.)
    id: window
    property string myPresence: "Available"
    width: 1300
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; userName: "Me"; userMri: "8:live:me" }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1200; height: 700
        sourceComponent: Ost.PersonalPeopleView {}
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "PersonalPeopleKeys"
        scene: window
        readonly property var v: made.item
        /// What the view asked for: [signal, arguments…].
        property var asked: []
        Connections {
            target: t.v
            function onChatWith(mri, name) { t.asked = t.asked.concat([["chat", mri]]) }
            function onCallPerson(mri, name) { t.asked = t.asked.concat([["call", mri]]) }
            function onOpenProfile(mri) { t.asked = t.asked.concat([["profile", mri]]) }
            function onChange(op, json) { t.asked = t.asked.concat([[op, JSON.parse(json).mri]]) }
        }

        readonly property var people: [
            { mri: "ann", name: "Ann", presence: "Available", email: "ann@example.com" },
            { mri: "bob", name: "Bob", presence: "Offline" },
            { mri: "cat", name: "Cat", off_network: true, email: "cat@example.com" }
        ]
        function load(contacts, blocked) { v.data_ = { personal: true, contacts: contacts, blocked: blocked || [] } }
        function init() {
            // (Presence.qml is a singleton only in the app's own module: its
            // badges and labels can't be made here.)
            guard(new RegExp("^(?![\\s\\S]*Presence)[\\s\\S]*(" + faults.source + ")"))
            theme.highContrast = false
            made.active = false
            made.active = true
            load(people, [{ mri: "x", name: "Xi" }, { mri: "y", name: "Yo" }, { mri: "z", name: "Zed" }])
            waitForRendering(v)
            before.forceActiveFocus()
            chatBackend.mockCalls = []
            backend.mockCalls = []
            asked = []
        }
        /// The person whose row the focus is in, and on what.
        function inRow(mri, name, why) {
            tryVerify(() => { for (let p = focused(); p; p = p.parent) if (p.cells) return p.modelData.mri === mri && focusName() === name; return false }, 1000, (why || "") + " " + mri + ": " + name)
            on(name)
        }
        readonly property var pane: ["People settings", "All contacts", "Me, Your profile", "More options", "Invite to Teams"]
        function toRows() {
            tabs(pane)
            keyClick(Qt.Key_Tab)
            onStop("Find a contact")
            tabs(["Name"])
            keyClick(Qt.Key_Tab)
            inRow("ann", "View profile")
        }

        function test_order_and_the_contacts_one_stop() {
            toRows()
            compare(focused().Accessible.description, "Ann")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("ann", "View profile")
            keyClick(Qt.Key_Backtab)
            on("Name")
        }

        // High contrast fills the row under the mouse with its light blue:
        // the outlines of what lies on it are black there.
        function test_the_outlines_on_a_row_under_the_mouse() {
            theme.highContrast = true
            toRows()
            ringSeenOn("#000000")
            const row = focused().parent
            mouseMove(row, row.width / 2, 20)
            tryVerify(() => Qt.colorEqual(row.color, theme.rowHover))
            for (const name of ["View profile", "Chat", "Call", "More options", "ann@example.com", "Copy"]) {
                inRow("ann", name)
                ringSeenOn(row.color)
                compare(faintInk(focused()), [], name + " on the row (TASK-1280)")
                keyClick(Qt.Key_Right)
            }
        }

        function test_the_pane() {
            tabs(["People settings", "All contacts"])
            keyClick(Qt.Key_Down)
            on("Active now")
            compare(v.view, "all", "the arrows open nothing")
            keyClick(Qt.Key_Space)
            compare(v.view, "active")
            tabs(["Me, Your profile"])
            keyClick(Qt.Key_Backtab)
            on("Active now", "the open view")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(asked, [["profile", "8:live:me"]])
            tabs(["More options"])
            keyClick(Qt.Key_Return)
            onStop("Edit name", "the menu, on its first row")
            keyClick(Qt.Key_Escape)
            on("More options")
            compare(asked.length, 1, "the button in it isn't the profile's")
            tabs(["Invite to Teams"])
            keyClick(Qt.Key_Space)
            compare(chatBackend.mockCalls.filter(c => c[0] === "peopleInviteLink").length, 1)
        }

        function test_sorting_once() {
            tabs(pane)
            keyClick(Qt.Key_Tab)
            tabs(["Name"])
            keyClick(Qt.Key_Return)
            compare(v.descending, true)
            keyClick(Qt.Key_Space)
            compare(v.descending, false)
        }

        function test_a_persons_row() {
            toRows()
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            inRow("ann", "Chat")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Right)
            inRow("ann", "Call")
            keyClick(Qt.Key_Return)
            compare(asked, [["profile", "ann"], ["chat", "ann"], ["call", "ann"]], "each once")
            keyClick(Qt.Key_Right)
            inRow("ann", "More options")
            keyClick(Qt.Key_Right)
            inRow("ann", "ann@example.com")
            keyClick(Qt.Key_Space)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal"), [["openExternal", "mailto:ann@example.com"]])
            keyClick(Qt.Key_Right)
            inRow("ann", "Copy")
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "copyHtml").length, 1)
            keyClick(Qt.Key_Down)
            inRow("bob", "More options", "no address: his last")
            keyClick(Qt.Key_End)
            inRow("cat", "Copy")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Left)
            inRow("cat", "Invite", "not on Teams: Invite alone")
            keyClick(Qt.Key_Return)
            compare(chatBackend.mockCalls.filter(c => c[0] === "peopleInviteLink").length, 1)
        }

        function test_the_contacts_come_in_again() {
            toRows()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            inRow("bob", "Chat")
            load(people.map(p => Object.assign({}, p)))
            inRow("bob", "Chat", "the same again")
            load([{ mri: "aa", name: "Aa" }].concat(people))
            inRow("bob", "Chat", "one more before him")
            load(people.filter(p => p.mri !== "bob").concat([{ mri: "dan", name: "Dan" }, { mri: "eve", name: "Eve" }]))
            inRow("dan", "View profile", "gone: who took his place, not their Chat")
            load([])
            on("All contacts", "none left")
        }

        function test_block_by_its_menu() {
            toRows()
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Right)
            inRow("ann", "More options")
            keyClick(Qt.Key_Return)
            onStop("Block")
            keyClick(Qt.Key_Escape)
            inRow("ann", "More options")
        }

        function test_settings_and_the_blocked() {
            tabs(["People settings"])
            keyClick(Qt.Key_Return)
            compare(v.view, "settings")
            on("People settings")
            tabs(["All contacts", "Me, Your profile", "More options", "Invite to Teams", "Manage", "Manage"])
            compare(focused().Accessible.description, "Blocked users")
            keyClick(Qt.Key_Space)
            compare(v.view, "blocked")
            on("People", "its button went: on to the way back")
            keyClick(Qt.Key_Tab)
            inRow("x", "Unblock")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            inRow("y", "Delete")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Return)
            compare(asked, [["tflBlock", "y"]])
            load(people, [{ mri: "x", name: "Xi" }, { mri: "z", name: "Zed" }])
            on("People", "unblocked: up, not on the next one's Unblock")
            keyClick(Qt.Key_Tab)
            inRow("z", "Unblock")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("z", "Unblock")
            load(people, [])
            on("People", "none left")
            keyClick(Qt.Key_Return)
            compare(v.view, "settings")
            on("Manage", "back where it came from")
            compare(focused().Accessible.description, "Blocked users")
        }

        function test_sync_device_contacts() {
            load([])
            tabs(pane)
            keyClick(Qt.Key_Tab)
            tabs(["Sync device contacts"])
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() !== "Sync device contacts")
            keyClick(Qt.Key_Escape)
            on("Sync device contacts")
            load(people)
            on("All contacts", "contacts came in: the button went")
        }
    }
}
