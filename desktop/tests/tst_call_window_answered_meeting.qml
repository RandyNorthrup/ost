// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A meeting that called us in, answered as a call (TASK-1238, Codex on
// #1131): the window doesn't offer what goes over a join's own links only
// (mute all, spotlight, roles, lowering hands, the attendees' limits, the
// lock, the timer, End meeting, leaving on all devices, Sign language mode's
// published role), not to its organizer either; the same meeting joined has
// them. The attendance list
// is the window's own and stays. The real CallWindow with its backends'
// stand-ins. Offscreen (tools/ci/qml-tests.sh).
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
    Ost.AvatarHost { id: avatarHost }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }

    TestCase {
        name: "CallWindowAnsweredMeeting"
        when: windowShown

        readonly property var people: [
            { id: "8:orgid:me", name: "Me Self", role: "organizer", devices: 2 },
            { id: "8:orgid:ada", name: "Ada", role: "attendee", muted: false, hand: 1, spotlight: 1 },
            { id: "8:orgid:bo", name: "Bo", role: "attendee", muted: false, spotlight: 2 }
        ]
        function meeting(answered) {
            failOnWarning(/ReferenceError|is not defined|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, { meeting: true, state: "connected", selfId: "8:orgid:me", answeredCall: answered })
            verify(w)
            // (As in a call: the roster comes to a window that is there.)
            w.roster = people
            compare(w.myRole, "organizer")
            return w
        }
        function keys(list) { return list.map(i => i.k) }

        function test_it_offers_what_reaches_it() {
            const w = meeting(true)
            verify(w.answeredMeeting && w.ubarFacts.answered)
            verify(!w.canMuteAll && !w.presenterRole && !w.timerCanView && !w.canEndMeeting)
            compare(keys(w.moreItems), ["attendance"])
            compare(keys(w.leaveItems), [])
        }

        function test_joined_it_offers_everything() {
            const w = meeting(false)
            verify(!w.answeredMeeting && !w.ubarFacts.answered)
            verify(w.canMuteAll && w.presenterRole && w.timerCanView && w.canEndMeeting)
            compare(keys(w.moreItems), ["restrictMic", "restrictCamera", "lowerHands", "attendance", "stopSpotlights", "lock"])
            compare(keys(w.leaveItems), ["leave", "all", "end"])
        }

        // Sign language mode, on in Settings: your role is published over a
        // join's links, so an answered meeting isn't shown in the mode.
        function test_sign_language_mode_only_where_its_published() {
            const published = () => callBackend.mockCalls.filter(c => c[0] === "setSignLanguageState").map(c => c[1])
            window.syncedProps = { callAccessibilitySettings: { accessibilityModeEnabledV2: true, signLanguageModeSelection: "SIGNER" } }
            for (const answered of [true, false]) {
                callBackend.mockCalls = []
                const w = meeting(answered)
                compare(w.signMode, !answered)
                compare(w.iSign, !answered)
                w.syncSignState()
                compare(published(), answered ? [] : ["dhhSigner"])
            }
            window.syncedProps = ({})
        }

        // A 1:1 call answered is no meeting: nothing changes in it.
        function test_an_answered_call_is_no_answered_meeting() {
            const w = meeting(true)
            w.meeting = false
            verify(!w.answeredMeeting && !w.ubarFacts.answered)
            verify(w.presenterRole, "anyone in a group call")
        }
    }
}
