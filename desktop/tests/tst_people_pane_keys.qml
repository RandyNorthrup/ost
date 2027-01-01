// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A meeting's People pane by keyboard (PeoplePane.qml, TASK-0857): the roster
// is one Tab stop, Up and Down through its sections and people, Right to a
// row's buttons, which show then as on hover. People mute, join and leave all
// the time: the keyboard stays with its person, and nobody is admitted, denied
// or rung in somebody else's place. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; dialPlanReady: true }
    CallBackend { id: callBackend }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        x: 40; width: 360; height: 640
        sourceComponent: Ost.PeoplePane { visible: false; onClosed: visible = false }
    }
    Rectangle { id: after; objectName: "after"; y: 670; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "PeoplePaneKeys"
        scene: top
        readonly property var v: made.item
        property var asked: []
        function note(a) { asked = asked.concat([a]) }
        Connections {
            target: t.v
            function onAdmit(id) { t.note(["admit", id]) }
            function onDeny(id) { t.note(["deny", id]) }
            function onAdmitAll() { t.note(["admitAll"]) }
            function onAdmitSuspected(id) { t.note(["suspected", id]) }
            function onMuteAll() { t.note(["muteAll"]) }
            function onInvite(mri) { t.note(["invite", mri]) }
            function onShareInvite() { t.note(["share"]) }
            function onMoreAction(k) { t.note(["more", k]) }
            function onParticipantAction(action, id) { t.note([action, id]) }
        }
        function person(id, more) { return Object.assign({ id: "8:orgid:" + id, name: id.charAt(0).toUpperCase() + id.slice(1), mutedNow: false, role: "" }, more || {}) }
        readonly property var three: [person("ann"), person("bob"), person("cat")]
        function init() {
            // (Presence.qml is a singleton only in the app's own module.)
            guard(new RegExp("^(?![\\s\\S]*Presence)[\\s\\S]*(" + faults.source + ")"))
            made.active = false
            made.active = true
            v.people = three
            v.canManage = true
            v.visible = true
            waitForRendering(v)
            // (Open, the pane puts the focus in its search box.)
            onStop("Type a name")
            backend.mockCalls = []
            asked = []
        }
        /// The row the focus is in, by its name.
        function inRow(row, name, why) {
            const rowOf = () => { for (let p = focused(); p; p = p.parent) if (p.cells) return p.cells[0].Accessible.name; return "" }
            tryVerify(() => rowOf() === row && focusName() === name, 1000, (why || "") + " " + row + ": " + name + ", not " + rowOf() + ": " + focusName())
            on(name)
        }
        readonly property string here: "In this meeting, 3 total"
        function toRoster() { keyClick(Qt.Key_Tab); inRow(here, here) }

        function test_order() {
            v.moreItems = [{ k: "lock", t: "Lock the meeting", icon: "lock-closed-20" }]
            v.inviteUrl = "https://example.com/m"
            before.forceActiveFocus()
            tabs(["More actions", "Close participants pane"])
            keyClick(Qt.Key_Tab)
            onStop("Type a name")
            tabs(["Share invite"])
            keyClick(Qt.Key_Space)
            compare(asked, [["share"]])
            toRoster()
            keyClick(Qt.Key_Down)
            inRow("Ann", "Ann")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("Ann", "Ann", "the one left")
            keyClick(Qt.Key_Backtab)
            on("Share invite")
        }

        function test_sections() {
            v.canMuteAll = true
            toRoster()
            keyClick(Qt.Key_Return)
            compare(v.collapsed.here, true)
            inRow(here, here)
            keyClick(Qt.Key_Down)
            inRow(here, here, "shut: the last row")
            keyClick(Qt.Key_Space)
            compare(v.collapsed.here, false)
            keyClick(Qt.Key_Right)
            inRow(here, "Mute all")
            keyClick(Qt.Key_Return)
            compare(asked, [["muteAll"]])
            compare(v.collapsed.here, false, "the button isn't the header's too")
        }

        function test_a_persons_menu() {
            toRoster()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            inRow("Bob", "Bob")
            compare(named(v, "More options").length, 1, "only the keyboard's row shows it")
            keyClick(Qt.Key_Return)
            compare(asked, [], "the row itself does nothing")
            keyClick(Qt.Key_Right)
            inRow("Bob", "More options")
            keyClick(Qt.Key_Down)
            inRow("Cat", "More options", "the same button of the next")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            on("Mute participant")
            keyClick(Qt.Key_Down)
            on("Pin for me")
            keyClick(Qt.Key_Escape)
            inRow("Bob", "More options")
            keyClick(Qt.Key_Space)
            on("Mute participant", "on its first again")
            keyClick(Qt.Key_End)
            on("Remove from meeting", "past the line")
            keyClick(Qt.Key_Up)
            on("Make an attendee")
            keyClick(Qt.Key_Space)
            compare(asked, [["attendee", "8:orgid:bob"]])
            inRow("Bob", "More options")
            keyClick(Qt.Key_Left)
            inRow("Bob", "Bob")
        }

        function test_a_row_of_the_menu_that_is_off() {
            v.people = [person("ann", { mutedNow: true })]
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Mute participant")
            keyClick(Qt.Key_Return)
            on("Mute participant", "nothing to mute: still open")
            compare(asked, [])
            keyClick(Qt.Key_Tab)
            inRow("Ann, muted", "More options", "Tab shuts it")
        }

        // A right that comes or goes while the menu is open moves its rows:
        // the keyboard goes along with its own.
        function test_a_right_taken_away_under_the_menu() {
            v.canReport = true
            toRoster()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Mute participant")
            keyClick(Qt.Key_End)
            on("Report")
            v.canManage = false
            compare(named(v.Window.contentItem, "Mute participant").length, 0, "no more to manage")
            on("Report", "five rows above it went")
            v.canManage = true
            on("Report", "and came back")
            keyClick(Qt.Key_Up)
            on("Remove from meeting")
            v.canManage = false
            inRow("Bob", "More options", "Remove went: the menu shuts")
            compare(asked, [])
            keyClick(Qt.Key_Return)
            on("Pin for me", "opened again, on its first")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            compare(asked, [["report", "8:orgid:bob"]])
        }

        // A meeting that hides its attendees' names, or shows them again, says
        // the same people's names anew: in the rows that stay, in the menu's
        // person and to a screen reader.
        function test_names_hidden_and_shown_again() {
            v.canRequestJoin = true
            v.lobby = [{ id: "x", name: "Xi" }]
            v.invited = [{ id: "8:orgid:dee", name: "Dee", email: "", rsvp: "accepted" }]
            keyClick(Qt.Key_Tab)
            for (let i = 0; i < 4; i++) keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            inRow("Bob", "More options")
            const button = focused()
            // Every text and spoken word the pane shows.
            const said = () => {
                const out = []
                const go = it => {
                    if (!it || !it.visible) return
                    out.push(String(it.Accessible.name), String(it.Accessible.description), typeof it.text === "string" ? it.text : "", typeof it.name === "string" ? it.name : "")
                    for (const c of it.children) go(c)
                }
                go(v)
                return out.join("\n")
            }
            verify(/Ann/.test(said()) && /Bob/.test(said()) && /Cat/.test(said()) && /Xi/.test(said()) && /Dee/.test(said()))
            v.people = three.map((p, i) => Object.assign({}, p, { name: "Attendee (" + (i + 1) + ")" }))
            v.lobby = [{ id: "x", name: "Attendee (4)" }]
            v.invited = [{ id: "8:orgid:dee", name: "Attendee (5)", email: "", rsvp: "accepted" }]
            inRow("Attendee (2)", "More options")
            verify(focused() === button, "the same row, not one made anew")
            compare(focused().Accessible.description, "Attendee (2)")
            compare((said().match(/Ann|Bob|Cat|Xi|Dee/) || [""])[0], "", "no name left")
            v.people = three
            inRow("Bob", "More options", "shown again")
            compare(focused().Accessible.description, "Bob")
        }

        function test_people_mute_join_and_leave() {
            toRoster()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            inRow("Bob", "More options")
            const button = focused()
            v.people = [person("ann", { mutedNow: true }), person("bob", { mutedNow: true }), person("cat")]
            inRow("Bob, muted", "More options")
            verify(focused() === button, "the same row, not one made anew")
            v.people = [person("al")].concat(v.people)
            inRow("Bob, muted", "More options", "one more before him")
            keyClick(Qt.Key_Up)
            inRow("Ann, muted", "More options", "from where he is now")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            on("Mute participant")
            v.people = v.people.filter(p => p.id !== "8:orgid:bob")
            on("Mute participant", "he left with his menu open")
            keyClick(Qt.Key_Escape)
            inRow("Cat", "Cat", "who took his place, not their button")
            v.people = []
            tryVerify(() => focused() && focused().visible)
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Tab)
            verify(focusName() !== "Cat")
        }

        function test_the_lobby() {
            v.lobby = [{ id: "x", name: "Xi" }, { id: "y", name: "Yo" }]
            keyClick(Qt.Key_Tab)
            const head = "Waiting in lobby, 2 total"
            inRow(head, head)
            keyClick(Qt.Key_Down)
            inRow("Xi", "Xi")
            keyClick(Qt.Key_Right)
            inRow("Xi", "Admit participant in lobby")
            compare(focused().Accessible.description, "Xi")
            keyClick(Qt.Key_Return)
            compare(asked, [["admit", "x"]])
            v.lobby = [{ id: "y", name: "Yo" }]
            inRow("Yo", "Yo", "admitted: on the next one, not on their Admit")
            keyClick(Qt.Key_Return)
            compare(asked, [["admit", "x"]], "a second Enter admits nobody")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            inRow("Yo", "Deny participant in lobby")
            keyClick(Qt.Key_Space)
            compare(asked, [["admit", "x"], ["deny", "y"]])
        }

        function test_request_to_join_cancel_and_retry() {
            v.canRequestJoin = true
            v.invited = [{ id: "8:orgid:dee", name: "Dee", email: "", rsvp: "accepted" }]
            v.people = [person("ann", { calling: true }), person("bob", { failed: "declined" })]
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Down)
            inRow("Ann", "Ann")
            keyClick(Qt.Key_Right)
            inRow("Ann", "Cancel")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            inRow("Bob", "Retry")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_End)
            inRow("Dee, Accepted", "Request to join")
            keyClick(Qt.Key_Return)
            compare(asked, [["cancelInvite", "8:orgid:ann"], ["invite", "8:orgid:bob"], ["invite", "8:orgid:dee"]])
        }

        function test_see_more_and_back() {
            v.people = Array.from({ length: 25 }, (_, i) => person("p" + (10 + i)))
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_End)
            on("See more")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y > 0 && y + focused().height <= v.height, "in sight")
            keyClick(Qt.Key_Return)
            compare(v.drill, "here")
            on("Return to main Participants panel")
            tabs(["Close participants pane"])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_End)
            inRow("P34", "P34")
            before.forceActiveFocus()
            tabs(["Return to main Participants panel"])
            keyClick(Qt.Key_Return)
            compare(v.drill, "")
            onStop("Type a name", "back: in the search box, as when it opens")
        }

        function test_more_actions() {
            v.moreItems = [{ k: "lock", t: "Lock the meeting", icon: "a" }, { k: "attendance", t: "Attendance", icon: "b" }]
            keyClick(Qt.Key_Backtab)
            on("Close participants pane")
            keyClick(Qt.Key_Backtab)
            on("More actions")
            keyClick(Qt.Key_Return)
            on("Lock the meeting")
            keyClick(Qt.Key_Escape)
            on("More actions")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Down)
            on("Attendance")
            v.moreItems = [{ k: "admit", t: "Admit all", icon: "c" }].concat(v.moreItems)
            on("Attendance", "one more above it")
            keyClick(Qt.Key_Return)
            compare(asked, [["more", "attendance"]])
            on("More actions")
            keyClick(Qt.Key_Return)
            on("Admit all")
            v.moreItems = v.moreItems.slice(1)
            on("More actions", "it went: the menu shuts")
            compare(asked, [["more", "attendance"]], "Lock the meeting isn't pressed for it")
        }

        function test_closed() {
            keyClick(Qt.Key_Backtab)
            on("Close participants pane")
            keyClick(Qt.Key_Return)
            verify(!v.visible)
            onStop("after", "on to what follows")
        }

        function found(people) {
            tryVerify(() => backend.mockCalls.some(c => c[0] === "eventsRequest" && c[1] === "contactsSearch"))
            const c = backend.mockCalls.filter(x => x[0] === "eventsRequest").pop()
            backend.eventsReply(c[2], JSON.stringify({ q: JSON.parse(c[3]).q, people: people }))
        }
        function test_the_picker_keeps_its_mark() {
            v.meeting = false
            v.canInvite = true
            keyClick(Qt.Key_D)
            found([{ mri: "8:orgid:da", name: "Da", detail: "DA" }, { mri: "8:orgid:de", name: "De", detail: "DE" }, { mri: "8:orgid:di", name: "Di", detail: "DI" }])
            compare(focused().Accessible.description, "", "no arrow yet")
            keyClick(Qt.Key_Down)
            compare(focused().Accessible.description, "De, DE")
            v.people = three.concat([person("da")])
            compare(focused().Accessible.description, "De, DE", "Da joined: the mark stays with De")
            v.people = v.people.concat([person("de")])
            compare(focused().Accessible.description, "", "De joined too: gone with the mark")
            keyClick(Qt.Key_Return)
            compare(asked, [], "nobody else is rung")
            compare(focused().Accessible.description, "Di, DI", "marked first, and read out")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(asked, [["invite", "8:orgid:di"]])
        }

        function test_the_mouse_moves_no_focus() {
            const row = named(v, "Bob", Accessible.ListItem)[0]
            mouseMove(row, 100, 20)
            tryVerify(() => named(row, "More options").length === 1)
            mouseClick(named(row, "More options")[0])
            tryVerify(() => named(v.Window.contentItem, "Pin for me").length === 1)
            compare(focusName(), "Type a name")
            waitForRendering(v)
            mouseClick(named(v.Window.contentItem, "Pin for me")[0])
            compare(asked, [["pin", "8:orgid:bob"]])
            compare(focusName(), "Type a name")
        }
    }
}
