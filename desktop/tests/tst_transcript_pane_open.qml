// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The call window's Transcript pane (CallWindow.qml, TranscriptPane.qml).
// Its rows are kept up to date while it's open only (CallBackend's
// transcript_pane_shown), so a closed pane has none though the meeting has a
// transcript: "Show transcript" is offered all the same, opening the pane
// brings the rows, and closing it, or another call, tells the backend. The
// stand-in answers as CallBackend does. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend {
        id: callBackend
        // The transcript so far; the window gets it while the pane is open.
        property var rows: []
        function publish(open) {
            callTranscriptAny = rows.length > 0
            callTranscriptJson = open ? JSON.stringify(rows) : "[]"
        }
        mockReturns: ({ transcriptPaneShown: shown => callBackend.publish(shown), phoneNumberCheck: JSON.stringify({ enabled: false }) })
    }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    QtObject { id: avatarHost; property var app: ({}) }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }
    Component {
        id: callWindow
        Ost.CallWindow {
            // As Main.qml binds them.
            transcript: callBackend.callTranscriptJson ? JSON.parse(callBackend.callTranscriptJson) : []
            transcriptAny: callBackend.callTranscriptAny
        }
    }

    TestCase {
        name: "TranscriptPane"
        when: windowShown
        property var w: null

        function init() {
            callBackend.rows = [{ kind: "speech", userId: "8:orgid:t2", name: "OST Test 2", text: "first words", isFinal: true, atMs: 1000 }]
            callBackend.publish(false)
            w = createTemporaryObject(callWindow, top)
            verify(w)
            callBackend.mockCalls = []
        }
        function pane(item) {
            if (String(item).startsWith("TranscriptPane")) return item
            for (let i = 0; i < item.children.length; ++i) {
                const found = pane(item.children[i])
                if (found) return found
            }
            return null
        }
        // The rows the pane has; before it's first opened there is no pane
        // (CallWindow's LazyPane), and they're what the window holds for it.
        function words() { const p = pane(w.contentItem); return (p ? p.entries : w.transcript).map(e => e.text) }
        // What the backend was told of the pane, in order.
        function told() { return callBackend.mockCalls.filter(c => c[0] === "transcriptPaneShown").map(c => c[1]) }

        function test_a_closed_panes_transcript_is_offered_and_comes_as_it_opens() {
            compare(words(), [], "a closed pane has no rows")
            const entry = w.moreLabel("TranscriptPanelButton")
            compare(entry ? entry.label : "nothing", "Show transcript")
            w.toggleTranscript()
            compare(told(), [true])
            verify(pane(w.contentItem), "the open pane is made")
            compare(words(), ["first words"])
            w.toggleTranscript()
            compare(told(), [true, false])
            compare(words(), [])
            compare(w.moreLabel("TranscriptPanelButton").label, "Show transcript")
        }

        function test_another_call_closes_the_pane() {
            w.toggleTranscript()
            callBackend.callSwitched()
            compare(w.side, "")
            compare(told(), [true, false])
            compare(words(), [])
        }

        function test_no_transcript_is_not_offered() {
            callBackend.rows = []
            callBackend.publish(false)
            compare(w.moreLabel("TranscriptPanelButton"), null)
        }
    }
}
