// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Push-to-talk (Ctrl+Space held in the call window): letting go mutes,
// also while the window still shows the mic off because its unmute is on its
// way or waits for the meeting. Offscreen (tools/ci/qml-tests.sh).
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
    SignalSpy { id: shut; signalName: "muteMic" }

    TestCase {
        name: "PushToTalkRelease"
        when: windowShown

        function init() { toggled.clear(); shut.clear() }
        function call() {
            const w = createTemporaryObject(calls, top, { state: "connected", hasAudio: true, muted: true })
            verify(w)
            toggled.target = w; shut.target = w
            w.show(); w.requestActivate()
            tryCompare(w, "active", true)
            return w
        }
        /// Held: the press asks for the mic once, and nothing mutes yet.
        function hold(w) {
            keyPress(Qt.Key_Space, Qt.ControlModifier)
            verify(w.talkHeld, "held")
            compare(toggled.count, 1, "the press unmutes")
            compare(shut.count, 0)
        }
        function test_letting_go_mutes_before_the_window_shows_the_mic_on() {
            const w = call()
            hold(w)
            keyRelease(Qt.Key_Space, Qt.ControlModifier)
            verify(!w.talkHeld)
            compare(shut.count, 1, "muted, though the window shows it so")
            compare(toggled.count, 1, "no second press")
        }
        function test_letting_go_mutes_a_mic_that_is_on() {
            const w = call()
            hold(w)
            w.muted = false
            keyRelease(Qt.Key_Space, Qt.ControlModifier)
            compare(shut.count, 1)
            compare(toggled.count, 1)
        }
        function test_the_focus_lost_mid_hold_mutes() {
            const w = call()
            hold(w)
            const other = createTemporaryQmlObject("import QtQuick; Item {}", w.contentItem)
            other.forceActiveFocus()
            verify(!w.talkHeld)
            compare(shut.count, 1)
        }
    }
}
