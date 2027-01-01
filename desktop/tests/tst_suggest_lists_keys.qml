// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The meeting form's lists of suggestions by keyboard (TASK-0857.01 #3):
// people in the required, the optional and Outlook's attendees box, channels,
// and people in the forward dialog. The keyboard stays in the box, as in
// Teams (its Recipient Picker, 26334): Up and Down move the marked row, a
// screen reader hears its name, Enter takes it, Esc closes the list alone.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Component.onCompleted: Backends.core = backend

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
    }

    SignalSpy { id: closed; target: form; signalName: "closed" }
    Component { id: heard; SignalSpy { signalName: "spoken" } }

    TestCase {
        name: "SuggestListsKeys"
        when: windowShown

        readonly property var found: [
            { id: "1", name: "Ann Lee", mail: "ann@example.com" },
            { id: "2", name: "Anna Berg", mail: "anna@example.com" },
            { id: "3", name: "Ann Lee", mail: "annlee@example.com" }
        ]
        readonly property var teamList: [
            { id: "t1", name: "Sales", channels: [{ id: "c1", name: "General" }, { id: "c2", name: "Offers" }] },
            { id: "t2", name: "Works", channels: [{ id: "c3", name: "General" }] }
        ]

        function event(mine) {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "suggest-" + mine, subject: "OST-TEST lists", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: mine, organizer: "Test 4", organizer_address: "t4@example.com",
                response: mine ? "organizer" : "accepted", response_requested: true, is_cancelled: false, attendees: []
            }
        }
        function find(item, test) {
            if (!item || item.visible === false) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; i++) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        function box(name) { return find(root.Window.contentItem, it => it.text !== undefined && it.cursorPosition !== undefined && String(it.Accessible.name) === name) }
        function rows() {
            const out = []
            const look = it => {
                if (!it || it.visible === false) return
                if (it.Accessible.role === Accessible.ListItem && it.Accessible.selectable === true) out.push(it)
                for (let i = 0; i < it.children.length; i++) look(it.children[i])
            }
            look(root.Window.contentItem)
            return out
        }
        function marked() { return rows().map((r, i) => r.Accessible.selected ? i : -1).filter(i => i >= 0) }
        function focused() { return root.Window.activeFocusItem }
        function type(field, words) {
            field.forceActiveFocus(Qt.TabFocusReason)
            for (const c of words) keyClick(c)
        }

        function init() {
            form.people = found
            form.teams = teamList
        }
        // (A list or dialog a failed function left open doesn't spill into
        // the next.)
        function cleanup() {
            for (let i = 0; i < 3 && rows().length; i++) { keyClick(Qt.Key_Escape); wait(50) }
            compare(rows().length, 0, "no list left open")
            for (let i = 0; i < 3 && form.forwardForTest.open; i++) { keyClick(Qt.Key_Escape); wait(50) }
            verify(!form.forwardForTest.open, "no dialog left open")
            closed.clear()
        }

        // Each box of people: how it is opened, and whom it has then.
        function test_people_data() {
            return [
                { tag: "required", box: "Add required attendees", mark: "people", open: () => { form.teamsPage = true; form.openNew(null, [], null) }, has: () => form.required },
                { tag: "optional", box: "Add optional attendees", mark: "people", open: () => { form.teamsPage = true; form.openNew(null, [], null); form.showOptional = true }, has: () => form.optional },
                { tag: "Outlook's page", box: "Invite required attendees", mark: "people", open: () => { form.teamsPage = false; form.openEvent(event(true), true) }, has: () => form.required },
                { tag: "forward", box: "Add people", mark: "forward", open: () => { form.teamsPage = true; form.openEvent(event(false), false); form.openForwardForTest() }, has: () => form.forwardForTest.people }
            ]
        }
        function test_people(d) {
            d.open()
            wait(100)
            const field = box(d.box)
            verify(field, "the box")
            const said = createTemporaryObject(heard, root, { target: form.suggestMarksForTest[d.mark] })
            type(field, "ann")
            tryVerify(() => rows().length === 3, 2000, "three suggestions")
            compare(marked(), [0], "the first is marked")
            tryCompare(said, "count", 1, 2000)
            compare(said.signalArguments[0][0], "Ann Lee (ANN)", "and said, once the typing paused")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(marked(), [2])
            keyClick(Qt.Key_Down)
            compare(marked(), [2], "the last keeps it")
            keyClick(Qt.Key_Up)
            compare(marked(), [1])
            compare(said.signalArguments.slice(1).map(a => a[0]), ["Anna Berg (ANNA)", "Ann Lee (ANNLEE)", "Ann Lee (ANNLEE)", "Anna Berg (ANNA)"], "each by name and alias")
            compare(focused(), field, "the keyboard stays in the box")
            keyClick(Qt.Key_Return)
            compare(d.has().map(p => p.address), ["anna@example.com"], "Enter takes the marked one")
            compare(field.text, "")
            compare(rows().length, 0, "the list is shut")

            // Esc closes the list, not what it is in.
            type(field, "ann")
            tryVerify(() => rows().length === 2, 2000, "the two others")
            keyClick(Qt.Key_Escape)
            compare(rows().length, 0, "Esc shuts the list")
            compare(closed.count, 0, "and leaves the form")
            if (d.mark === "forward") verify(form.forwardForTest.open, "and the dialog")
            compare(focused(), field)
            verify(!form.suggestMarksForTest[d.mark].step(1), "the arrows are the box's again")
            keyClick("a")
            tryVerify(() => rows().length === 2, 2000, "more typed: it's back")
        }

        // An answer that comes late changes the rows: the mark stays on the
        // person. Gone, Enter marks the first and takes nobody yet.
        function test_the_mark_stays_on_the_person() {
            form.teamsPage = true
            form.openNew(null, [], null)
            wait(100)
            const field = box("Add required attendees")
            type(field, "ann")
            tryVerify(() => rows().length === 3, 2000)
            keyClick(Qt.Key_Down)
            form.people = [{ id: "4", name: "Annika", mail: "annika@example.com" }].concat(found)
            compare(marked(), [2], "still Anna Berg")
            form.people = [found[0], found[2]]
            compare(marked(), [], "she is gone")
            keyClick(Qt.Key_Return)
            compare(form.required.length, 0, "nobody taken unheard")
            compare(marked(), [0])
            keyClick(Qt.Key_Return)
            compare(form.required.map(p => p.address), ["ann@example.com"])
        }

        function test_other_words_start_at_the_first_again() {
            form.teamsPage = true
            form.openNew(null, [], null)
            wait(100)
            const field = box("Add required attendees")
            type(field, "ann")
            tryVerify(() => rows().length === 3, 2000)
            keyClick(Qt.Key_Down)
            compare(marked(), [1])
            keyClick("a")
            compare(marked(), [0])
        }

        // Channels: the arrows pass the teams' rows by; two channels may
        // share a name, so the team is said too.
        function test_channels() {
            form.teamsPage = true
            form.openNew(null, [], null)
            wait(100)
            const field = box("Add channel")
            verify(field, "the channel box")
            const said = createTemporaryObject(heard, root, { target: form.suggestMarksForTest.channel })
            field.forceActiveFocus(Qt.TabFocusReason)
            tryVerify(() => rows().length === 3, 2000, "three channels")
            compare(marked(), [0])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(marked(), [2])
            compare(said.signalArguments.map(a => a[0]), ["Offers, Sales", "General, Works"])
            keyClick(Qt.Key_Escape)
            compare(rows().length, 0, "Esc shuts the list")
            compare(closed.count, 0, "and leaves the form")
            keyClick("g")
            tryVerify(() => rows().length === 2, 2000, "both General")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(form.channel.channelId, "c3", "Enter takes the marked one")
        }
    }
}
