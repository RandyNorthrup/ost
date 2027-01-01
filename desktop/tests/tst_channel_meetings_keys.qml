// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "../qml" as Ost

// A channel's Meetings pane by keyboard (ChannelMeetingsPane.qml, TASK-0857):
// the filters are one Tab stop, the meetings another, Left and Right along a
// meeting's buttons; Date's list and fields, Organizer's field with a mark that
// stays on its person as the search's answers come in; other meetings coming in
// under the keyboard. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 600

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        x: 40; width: 420; height: 600
        sourceComponent: Item {
            property alias pane: pane
            Ost.ChannelMeetingsPane {
                id: pane
                anchors.fill: parent
                teamId: "team"; channelId: "ch"
                onOpenMeeting: m => t.asked.push("open " + m.id)
                onEditMeeting: m => t.asked.push("edit " + m.id)
                onOpenChat: m => t.asked.push("chat " + m.id)
                onClosed: visible = false
            }
        }
    }
    Rectangle { id: after; objectName: "after"; x: 600; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ChannelMeetingsPaneKeys"
        scene: top
        readonly property Ost.ChannelMeetingsPane v: made.item ? made.item.pane : null
        property var asked: []

        function meeting(id, month, day, more) {
            return Object.assign({ id: id, subject: id, start: new Date(2026, month, day, 9, 0).toISOString(), end: new Date(2026, month, day, 10, 0).toISOString() }, more)
        }
        readonly property var mine: ({ organizer_mri: "8:orgid:me", join_url: "https://example.com/join" })
        readonly property var all: [meeting("one", 9, 5), meeting("two", 9, 6, mine), meeting("three", 10, 7, mine), meeting("four", 10, 8), meeting("five", 10, 9), meeting("six", 11, 10)]
        function answer(meetings, past) {
            chatBackend.channelActionResult = JSON.stringify({ op: "channel-meetings", channel: "ch", ok: true, data: { gen: v.generation, pane: v.instanceKey, meetings: meetings, past: past || 0 } })
        }
        function loads() { return chatBackend.mockCalls.filter(c => c[1] === "channel-meetings").length }
        function init() {
            guard()
            made.active = false
            made.active = true
            v.roster = [{ mri: "8:orgid:me", name: "Me", mail: "" }, { mri: "8:orgid:ann", name: "Ann", mail: "ann@example.com" }, { mri: "8:orgid:bob", name: "Bob", mail: "bob@example.com" }]
            v.load()
            answer(all, 2)
            waitForRendering(v)
            chatBackend.mockCalls = []
            asked = []
            before.forceActiveFocus()
        }
        /// On `name` of the meeting `id`, in sight ("" its own row).
        function onMeeting(id, name, why) {
            if (name) on(name, why)
            else tryVerify(() => focusName().indexOf(id + ", ") === 0, 1000, (why ? why + ": " : "") + "on " + id)
            verify(outline(focused()).visible)
            let p = focused()
            while (p && !(p.modelData && p.modelData.id)) p = p.parent
            compare(p ? p.modelData.id : "", id, why)
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 106 && y + focused().height <= 600 - 36, id + " in sight: " + y)
        }
        function toMeetings() { tabs(["Close Meetings", "Date filter"]); keyClick(Qt.Key_Tab) }

        function test_tab_order() {
            toMeetings()
            onMeeting("one")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            onMeeting("one")
            keyClick(Qt.Key_Backtab)
            on("Date filter")
            keyClick(Qt.Key_Right)
            on("Organizer filter")
            answer([])
            keyClick(Qt.Key_Tab)
            onStop("after", "no meetings, no stop")
        }

        function test_close() {
            tabs(["Close Meetings"])
            keyClick(Qt.Key_Return)
            verify(!v.visible)
            onStop("after", "on after the pane")
        }

        function test_along_the_meetings() {
            toMeetings()
            keyClick(Qt.Key_Right)
            onMeeting("one", "", "nothing to its right")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            onMeeting("two")
            keyClick(Qt.Key_Right)
            onMeeting("two", "Edit two")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Down)
            onMeeting("three", "Chat with participants", "past the heading and Now")
            keyClick(Qt.Key_Return)
            compare(asked, ["open one", "edit two", "chat three"], "each once, and none its row's too")
            keyClick(Qt.Key_End)
            onMeeting("six")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            onMeeting("six", "", "back on the one left")
            keyClick(Qt.Key_Home)
            onMeeting("one")
            verify(focused().mapToItem(v, 0, 0).y > 120, "with its month")
        }

        function test_more_options() {
            toMeetings()
            keyClick(Qt.Key_Down)
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Right)
            onMeeting("two", "More options")
            keyClick(Qt.Key_Return)
            on("Copy link")
            keyClick(Qt.Key_Escape)
            onMeeting("two", "More options", "Esc")
            keyClick(Qt.Key_Space)
            on("Copy link")
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "copyHtml").length, 1)
            onMeeting("two", "More options", "picked")
        }

        function test_other_meetings_come_in() {
            toMeetings()
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); keyClick(Qt.Key_Right)
            onMeeting("three", "Edit three")
            answer([meeting("new", 8, 1)].concat(all))
            onMeeting("three", "Edit three", "the same meeting")
            answer(all.filter(m => m.id !== "three"))
            onMeeting("five", "", "gone: the one in its place, not on a button")
            answer([])
            on("Date filter", "none left")
            answer(all)
            on("Date filter")
            after.forceActiveFocus()
            answer(all.slice(1))
            verify(after.activeFocus, "no focus taken from elsewhere")
        }

        function test_date_list() {
            tabs(["Close Meetings", "Date filter"])
            keyClick(Qt.Key_Return)
            on("Today", "its list")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            on("This week")
            compare(v.dateKey, "", "the arrows only move")
            keyClick(Qt.Key_Escape)
            on("Date filter")
            compare(loads(), 0)
            keyClick(Qt.Key_Space)
            on("Today", "from the start again")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Space)
            compare(v.dateKey, "month")
            compare(loads(), 1)
            on("Date This month.")
            keyClick(Qt.Key_Return)
            on("This month", "on the one chosen")
            keyClick(Qt.Key_Escape)
            keyClick(Qt.Key_Right)
            on("Clear")
            keyClick(Qt.Key_Return)
            compare(v.dateKey, "")
            on("Date filter", "cleared: on the pill")
        }

        function test_date_range() {
            tabs(["Close Meetings", "Date filter"])
            keyClick(Qt.Key_Return)
            on("Today")
            keyClick(Qt.Key_Tab)
            on("Select a date", "From")
            verify(focused().empty)
            keyClick(Qt.Key_Tab)
            verify(!focused().empty, "To")
            keyClick(Qt.Key_Tab)
            on("Today", "Clear and Apply are off")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() && focused().empty === false, 1000, "a day picked, back on From")
            keyClick(Qt.Key_Tab)
            tabs(["Clear the Selected Date Range", "Apply the Selected Date Range"])
            keyClick(Qt.Key_Return)
            compare(v.dateKey, "custom")
            compare(v.dayStart(v.customTo).getTime() - v.dayStart(v.customFrom).getTime() > 0, true)
            on("Date " + v.dateChoice + ".", "applied")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Backtab)
            on("Clear the Selected Date Range", "nothing changed: Apply is off")
            keyClick(Qt.Key_Space)
            compare(v.dateKey, "")
            on("Date filter")
        }

        function toOrganizer() {
            tabs(["Close Meetings", "Date filter"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            onStop("Filter by person")
        }
        function test_organizer() {
            toOrganizer()
            keyClick(Qt.Key_Return)
            compare(v.organizer, null, "nobody marked, nothing typed")
            onStop("Filter by person")
            keyClick(Qt.Key_Tab)
            on("Organizer filter", "Tab closes it")
            keyClick(Qt.Key_Space)
            onStop("Filter by person")
            keyClick(Qt.Key_Escape)
            on("Organizer filter")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.organizer.name, "Bob")
            compare(loads(), 1)
            on("Bob filter")
            keyClick(Qt.Key_Right)
            on("Clear")
            keyClick(Qt.Key_Space)
            compare(v.organizer, null)
            on("Organizer filter")
        }

        function found(names, typed) { chatBackend.findPeopleJson = JSON.stringify({ keyword: typed || "d", people: names.map(n => ({ mri: "8:orgid:" + n, name: n, mail: "" })) }) }
        function test_the_mark_stays_on_its_person() {
            toOrganizer()
            keyClick("d")
            found(["Dee", "Dev"])
            keyClick(Qt.Key_Down)
            found(["Dan", "Dee", "Dev"])
            keyClick(Qt.Key_Return)
            compare(v.organizer.name, "Dev", "the one marked, not whoever took the row")
            keyClick(Qt.Key_Return)
            onStop("Filter by person")
            keyClick("d")
            keyClick(Qt.Key_Down)
            found(["Dan", "Di"])
            v.organizer = null
            keyClick(Qt.Key_Return)
            compare(v.organizer, null, "gone: Enter only marks the first")
            keyClick(Qt.Key_Return)
            compare(v.organizer.name, "Dan")
            keyClick(Qt.Key_Return)
            onStop("Filter by person")
            keyClick("d")
            keyClick(Qt.Key_Return)
            compare(v.organizer.name, "Dan", "none marked: the best match")
            keyClick(Qt.Key_Return)
            onStop("Filter by person")
            keyClick("d")
            keyClick(Qt.Key_Down)
            keyClick("i")
            found(["Dina", "Di"], "di")
            keyClick(Qt.Key_Return)
            compare(v.organizer.name, "Dina", "typed on: no mark, the best match again")
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(v, "Date filter")[0])
            const today = () => named(v.Overlay.overlay, "Today")
            tryVerify(() => today().length === 1, 1000, "the list is open")
            compare(focused(), before)
            mouseClick(today()[0])
            compare(v.dateKey, "today")
            tryVerify(() => today().length === 0)
            compare(focused(), before)
            mouseClick(named(v, "Edit two")[0])
            compare(asked, ["edit two"])
            compare(focused(), before)
        }
    }
}
