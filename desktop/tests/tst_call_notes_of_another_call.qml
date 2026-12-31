// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The call window's Notes (MeetingNotesPane.qml) belong to the call they
// were opened in. When the window turns to another call the pane forgets
// them, a late answer is not taken, and a page made is told of with the
// answer it was made for (call_notes_logic.rs). Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    QtObject { id: avatarHost; property var app: ({}) }
    Component { id: callWindow; Ost.CallWindow { state: "connected"; meeting: true } }

    TestCase {
        name: "CallNotesOfAnotherCall"
        when: windowShown
        property var w: null

        function init() {
            backend.mockCalls = []
            callBackend.callState = "connected"
            w = createTemporaryObject(callWindow, top)
            verify(w)
        }
        /// The notes' requests so far: [{kind, id, asked}].
        function requests() { return backend.mockCalls.filter(c => c[0] === "callNotesRequest").map(c => ({ kind: c[1], id: c[2], asked: JSON.parse(c[3]) })) }
        function last() { return requests().pop() }
        /// Opens the Notes from the call bar; the request it sends.
        function openNotes() {
            const before = requests().length
            w.runControl("MeetingDetailsButton")
            compare(w.side, "notes")
            compare(requests().length, before + 1)
            compare(last().kind, "resolve")
            return last().id
        }
        function reply(id, answer) { backend.callNotesReply(id, JSON.stringify(answer)) }
        /// The page in the pane, while there is one.
        function page() {
            for (const c of w.meetingNotesPaneForTest.children) if (c.item && c.item.createdInfo !== undefined) return c.item
            return null
        }

        readonly property var changes: ({
            "a held call comes back": () => callBackend.callSwitched(),
            "a waiting call is accepted": () => { w.state = "connecting"; w.state = "connected" },
        })
        function everyChange() { return Object.keys(changes).map(tag => ({ tag: tag })) }

        function test_the_last_calls_notes_are_forgotten_data() { return everyChange() }
        function test_the_last_calls_notes_are_forgotten(row) {
            reply(openNotes(), { url: "https://contoso.example/a", source: "call" })
            const pane = w.meetingNotesPaneForTest
            compare(pane.url, "https://contoso.example/a")
            changes[row.tag]()
            compare(w.side, "")
            compare([pane.url, pane.title, pane.state_, pane.create], ["", "", "", false])
            compare(page(), null)
            // The next call's are asked for anew.
            openNotes()
        }

        function test_a_late_answer_is_not_taken_data() { return everyChange() }
        function test_a_late_answer_is_not_taken(row) {
            const late = openNotes(), pane = w.meetingNotesPaneForTest
            changes[row.tag]()
            const now = openNotes()
            verify(now !== late)
            reply(late, { url: "https://contoso.example/a", source: "collab" })
            reply(late, { create: true, title: "A", for: "7" })
            compare([pane.url, pane.state_], ["", "resolving"])
            reply(now, { url: "https://contoso.example/b", source: "call" })
            compare(pane.url, "https://contoso.example/b")
        }

        function test_a_page_is_told_of_with_the_answer_it_was_made_for() {
            const pane = w.meetingNotesPaneForTest
            reply(openNotes(), { create: true, title: "Weekly", for: "7" })
            compare(w.meetingNotesPaneForTest.state_, "creating")
            page().createdInfo = { driveId: "d", itemId: "i" }
            page().created("https://contoso.example/made")
            compare(last().kind, "made")
            compare(last().asked, { for: "7", componentUrl: "https://contoso.example/made", driveId: "d", itemId: "i" })
            // Its own failure is still told.
            reply(last().id, { error: "no" })
            compare(w.meetingNotesPaneForTest.state_, "error")
        }

        function test_a_page_still_being_made_stops_with_its_call_data() { return everyChange() }
        function test_a_page_still_being_made_stops_with_its_call(row) {
            reply(openNotes(), { create: true, title: "Weekly", for: "7" })
            verify(page())
            const asked = requests().length
            changes[row.tag]()
            compare(page(), null)
            compare(requests().length, asked, "told of in the next call")
        }
    }
}
