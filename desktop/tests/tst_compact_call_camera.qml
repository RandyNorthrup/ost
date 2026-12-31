// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The small call window's camera button (its toolbar's, and the gallery's
// while you present) is the call window's own: pressed there it does what
// the bar's does, and while that one is disabled (the call on hold) it is
// too and does nothing (TASK-1220). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }), ubarArrange: () => root.bar }) }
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

    /// The call bar as the backend arranges it, its Camera disabled for
    /// `reason`.
    property string bar: arranged("")
    function arranged(reason) {
        return JSON.stringify({ bar: ["VideoButton", "MicrophoneButton", "ShareButton"], end: [], overflowed: [], more: [], disabled: reason ? { VideoButton: reason } : {}, movable: [] })
    }

    // The call the small window shows.
    QtObject {
        id: fakeCall
        property bool cameraOn: false
        property bool usable: true
        property int presses: 0
        property int past: 0
        property bool hasAudio: true
        property bool muted: true
        property bool sharing: false
        property string shareKind: ""
        property bool handRaised: false
        property bool darkStage: false
        property bool showMonitorSuggestion: false
        property string side: ""
        property string peer: "OST Test 5"
        property string speakerId: ""
        property int seconds: 5
        property var roster: []
        property var others: []
        property var othersOrdered: []
        property var selfEntry: ({ id: "8:orgid:me", name: "OST Test 1" })
        property var shareGate: ({ tip: "Share" })
        property color tileBackground: "#292929"
        function clock(s) { return "00:05" }
        function shareTip(t) { return t }
        function cameraUsable() { return usable }
        function pressCamera() { if (usable) ++presses }
        /// (The call's own turn, past the button's rules.)
        function toggleCamera() { ++past }
        function toggleMute() {}
        function controlEnabled(name) { return true }
        function runControl(a) {}
        function leave() {}
    }

    TestCase {
        name: "CompactCallCamera"
        when: windowShown

        function init() { fakeCall.usable = true; fakeCall.presses = 0; fakeCall.past = 0; fakeCall.sharing = false; fakeCall.shareKind = ""; root.bar = root.arranged("") }
        function small() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CompactCallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, root, { call: fakeCall })
            verify(w)
            return w
        }
        /// The visible button named `name` under an item.
        function button(item, name) {
            for (let i = 0; i < item.children.length; ++i) {
                const k = item.children[i]
                if (!k.visible) continue
                if (k.Accessible.role === Accessible.Button && k.Accessible.name === name) return k
                const deeper = button(k, name)
                if (deeper) return deeper
            }
            return null
        }
        function pressed(w) {
            const b = button(w.contentItem, "Turn camera on")
            verify(b, "the camera button")
            mouseClick(b)
            return b
        }
        function works(w) {
            pressed(w)
            compare(fakeCall.presses, 1, "a press is the bar's")
            fakeCall.usable = false
            const b = pressed(w)
            compare(fakeCall.presses, 1, "disabled as the bar's: nothing happens")
            compare(fakeCall.past, 0, "never past the button's rules")
            verify(b.opacity < 1, "and it looks disabled")
            fakeCall.usable = true
            compare(pressed(w).opacity, 1)
            compare(fakeCall.presses, 2)
        }
        function test_the_toolbars_camera() { const w = small(); verify(!w.gallery); works(w) }
        function test_the_gallerys_camera() {
            fakeCall.sharing = true; fakeCall.shareKind = "screen"
            const w = small()
            verify(w.gallery, "presenting: the gallery")
            works(w)
        }
        function test_the_call_windows_camera_isnt_usable_on_hold() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, root, { barMounted: true, canVideo: true })
            verify(w)
            let turns = 0
            w.toggleCamera.connect(() => ++turns)
            verify(w.cameraUsable())
            w.pressCamera()
            compare(turns, 1)
            root.bar = root.arranged("OnHold")
            verify(!w.cameraUsable(), "on hold")
            w.pressCamera()
            compare(turns, 1)
        }
    }
}
