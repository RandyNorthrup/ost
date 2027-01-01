// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A call that couldn't be put on hold goes on with your mic muted
// (TASK-1457): the call window says so until you unmute, or close it.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ shareGate: JSON.stringify({ enabled: true, tip: "" }), ubarArrange: JSON.stringify({ bar: ["MicrophoneButton"], end: [], overflowed: [], more: [], disabled: {}, movable: [] }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    Component { id: calls; Ost.CallWindow {} }
    SignalSpy { id: toggled; signalName: "toggleMute" }

    TestCase {
        name: "HoldFailedNotice"
        when: windowShown

        function init() { callBackend.callHoldFailed = false; toggled.clear() }
        /// A call whose hold is out: the window shows it on hold.
        function call(muted) {
            const w = createTemporaryObject(calls, top, { state: "connected", hasAudio: true, muted: muted, held: true })
            verify(w)
            toggled.target = w
            w.show()
            return w
        }
        function notice(w) {
            const n = findChild(w, "holdNotice")
            verify(n)
            return n
        }
        /// The hold fails, as the app tells it: muted, why, not on hold.
        function fail(w) {
            w.muted = true
            callBackend.callHoldFailed = true
            w.held = false
        }

        function test_a_failed_hold_says_that_you_are_muted_data() { return [{ tag: "talking", muted: false }, { tag: "muted before", muted: true }] }
        function test_a_failed_hold_says_that_you_are_muted(data) {
            const w = call(data.muted), n = notice(w)
            verify(!n.visible)
            fail(w)
            verify(n.visible)
            compare(n.title, "Couldn't put the call on hold")
            compare(n.text, "Your microphone is muted")
            // Before the meeting's "You've been muted", never over it.
            w.mutedNoticeShown = true
            verify(w.otherCallingAlert)
            compare(shownNotices(w), 1)
        }
        function shownNotices(w) {
            let count = 0
            const walk = item => {
                if (item.title !== undefined && item.dismissed !== undefined && item.unmute !== undefined && item.visible) count++
                for (const c of item.children) walk(c)
            }
            walk(w.contentItem)
            return count
        }
        function test_it_unmutes_and_is_gone_then() {
            const w = call(false), n = notice(w)
            fail(w)
            n.unmute()
            compare(toggled.count, 1, "its button unmutes")
            verify(n.visible, "until the mic is on")
            w.muted = false
            verify(!n.visible)
            compare(callBackend.callHoldFailed, false)
            // Muted again by yourself: that is no failed hold.
            w.muted = true
            verify(!n.visible)
        }
        function test_it_can_be_closed() {
            const w = call(false), n = notice(w)
            fail(w)
            n.dismissed()
            verify(!n.visible)
            verify(w.muted)
        }
        function test_not_while_the_call_is_on_hold_or_over() {
            const w = call(false), n = notice(w)
            fail(w)
            w.held = true
            verify(!n.visible)
            w.held = false
            verify(n.visible)
            w.state = "ended"
            verify(!n.visible)
        }
    }
}
