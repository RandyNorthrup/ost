// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The calendar has one form. Opening it for something else while it holds
// changes not saved (a meeting scheduled from a chat, a link's, another
// event) asks "Discard event" first, as closing it does; once the new one
// took the form at once and what was typed was gone (TASK-1347). Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1500
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Component.onCompleted: Backends.core = backend
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }

    property Item cal: null

    TestCase {
        name: "CalendarOpenOverChanges"
        when: windowShown

        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            root.cal = createTemporaryObject(c, root, { width: 1500, height: 880, events: [] })
            verify(root.cal)
        }
        function cleanup() { if (root.cal && root.cal.formPopout) root.cal.formPopout.close() }

        function event(subject) {
            return { id: "AAMk" + subject + "=", subject: subject, event_type: "singleInstance", is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com",
                     response: "organizer", start_utc: "2027-01-12T18:00:00Z", end_utc: "2027-01-12T18:30:00Z", attendees: [] }
        }
        function titleOf(form) {
            const find = it => {
                if (it.Accessible && it.Accessible.name === "Add title" && it.text !== undefined) return it
                for (let i = 0; i < it.children.length; i++) { const f = find(it.children[i]); if (f) return f }
                return null
            }
            return find(form)
        }
        readonly property var channel: ({ teamId: "t", teamName: "Team", channelId: "19:c@thread.tacv2", channelName: "General" })

        function ways() {
            return [
                { tag: "New meeting", open: () => root.cal.newMeeting(), title: "" },
                { tag: "a chat's meeting", open: () => root.cal.newMeetingWith("t2@example.com", "", ""), title: "" },
                { tag: "a new meeting link", open: () => root.cal.newMeetingFromLink({ subject: "Linked", attendees: [] }), title: "Linked" },
                { tag: "a channel's meeting", open: () => root.cal.newChannelMeeting("t", "Team", "19:c@thread.tacv2", "General"), title: "" },
                { tag: "an agent's meeting", open: () => root.cal.newAgentMeeting(channel, "Agent", "2027-01-13T18:00:00Z", 30, ""), title: "Agent" },
                { tag: "a virtual appointment", open: () => root.cal.openVirtualAppointment(), title: "" },
                { tag: "another event", open: () => root.cal.openPage(event("Other"), ""), title: "Other" },
                { tag: "Channel meeting, in its window", open: () => root.cal.openChannelMeetingForm(), title: "", popped: true }
            ]
        }

        function test_changes_are_asked_about_first_data() { return ways() }
        function test_changes_are_asked_about_first(d) {
            root.cal.openPage(event("Plan"), "")
            const form = root.cal.pageFormForTest(), title = titleOf(form)
            compare(title.text, "Plan")
            // (The form gives the title the keyboard a moment later.)
            tryVerify(() => title.activeFocus, 3000)
            form.typeTitleForTest("Plan, changed")

            d.open()
            wait(50)
            verify(form.discardShownForTest(), "Discard event is asked")
            compare(title.text, "Plan, changed", "and nothing is lost meanwhile")
            verify(!root.cal.formPopout, "nor moved")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !form.discardShownForTest(), 3000)
            compare(title.text, "Plan, changed", "Cancel: the form as it was")
            verify(root.cal.formShownForTest())

            d.open()
            form.discardOkForTest()
            tryCompare(title, "text", d.title, 3000, "OK: the new one")
            compare(!!root.cal.formPopout, !!d.popped)
            verify(d.popped || root.cal.formShownForTest())
        }

        // Nothing changed: no question.
        function test_an_unchanged_form_is_reused_at_once_data() { return ways() }
        function test_an_unchanged_form_is_reused_at_once(d) {
            root.cal.openPage(event("Plan"), "")
            const form = root.cal.pageFormForTest(), title = titleOf(form)
            d.open()
            verify(!form.discardShownForTest())
            compare(title.text, d.title)
        }

        // Closed with its changes discarded: the next one opens at once.
        function test_a_form_closed_with_changes_asks_no_more() {
            root.cal.openPage(event("Plan"), "")
            const form = root.cal.pageFormForTest()
            form.typeTitleForTest("Plan, changed")
            form.requestClose()
            form.discardOkForTest()
            tryVerify(() => !root.cal.formShownForTest(), 3000)
            root.cal.openPage(event("Other"), "")
            verify(!form.discardShownForTest())
            compare(titleOf(form).text, "Other")
        }

        // In its own window: asked there, and the window closes for it.
        function test_changes_in_the_forms_own_window() {
            root.cal.openPage(event("Plan"), "")
            const form = root.cal.pageFormForTest(), title = titleOf(form)
            root.cal.popOutForm()
            form.typeTitleForTest("Plan, changed")
            root.cal.openPage(event("Other"), "")
            wait(50)
            verify(form.discardShownForTest(), "Discard event is asked")
            compare(title.text, "Plan, changed")
            verify(!root.cal.formShownForTest(), "the calendar shows no empty form")
            form.discardOkForTest()
            tryCompare(title, "text", "Other", 3000)
            verify(!root.cal.formPopout, "its window is shut")
            verify(root.cal.formShownForTest(), "the new one is in the calendar")
        }
    }
}
