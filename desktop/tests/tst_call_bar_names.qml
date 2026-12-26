// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The call bar's Camera and Mic say what they do to a screen reader, as
// Teams 26334 names them (TASK-1186; docs/spec/call-and-meeting-window.md
// §3): "Turn camera on" / "Turn camera off", "Unmute mic" / "Mute mic",
// "Turn audio on" without audio; disabled too. Their chevrons keep "Open
// video options" and "Open audio options". Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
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
    TestCase {
        name: "CallBarNames"
        when: windowShown

        function callWindow() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, { peer: "OST Test 1", peerOid: "8:orgid:peer" })
            verify(w)
            return w
        }
        // The bar's control as the bar loads it (its component, its control name).
        function control(w, name) {
            const b = w.barComponent(name).createObject(w.contentItem, { control: name })
            verify(b, name)
            return b
        }
        // Every accessible button name under an item (the chevron is one).
        function names(item, out) {
            out = out || []
            for (let i = 0; i < item.children.length; ++i) {
                const k = item.children[i]
                if (k.Accessible.role === Accessible.Button && k.Accessible.name) out.push(k.Accessible.name)
                names(k, out)
            }
            return out
        }

        function cleanup() { callBackend.callCameraPending = false }

        function test_camera_named_by_its_action() {
            const w = callWindow()
            const cam = control(w, "VideoButton")
            compare(cam.label, "Camera", "the label under the glyph stays Camera")
            compare(cam.Accessible.name, "Turn camera on", "camera off")
            w.cameraOn = true
            compare(cam.Accessible.name, "Turn camera off", "camera on")
            w.cameraOn = false
            w.state = "connected"; callBackend.callCameraPending = true
            verify(w.cameraPending, "the camera is turning on")
            // (Teams 26334 while it turns on: still "Turn camera on", and
            // disabled, until the camera is on; cb1226v.)
            compare(cam.Accessible.name, "Turn camera on", "turning on: Teams' name until it's on")
            verify(!cam.usable, "turning on: the button is disabled")
            callBackend.callCameraPending = false
            verify(names(cam).indexOf("Open video options") >= 0, "the chevron keeps its name: " + JSON.stringify(names(cam)))
            cam.destroy()
        }

        function test_mic_named_by_its_action() {
            const w = callWindow()
            const mic = control(w, "MicrophoneButton")
            compare(mic.label, "Mic", "the label under the glyph stays Mic")
            w.muted = true
            compare(mic.Accessible.name, "Unmute mic", "muted")
            w.muted = false
            compare(mic.Accessible.name, "Mute mic", "unmuted")
            w.hasAudio = false
            compare(mic.Accessible.name, "Turn audio on", "no audio")
            w.hasAudio = true
            verify(names(mic).indexOf("Open audio options") >= 0, "the chevron keeps its name: " + JSON.stringify(names(mic)))
            mic.destroy()
        }

        // Disabled (a held meeting's bar): named as Teams' disabled ones read,
        // camera off and muted.
        function test_disabled_keep_their_action_names() {
            const w = callWindow()
            const cam = control(w, "VideoButton"), mic = control(w, "MicrophoneButton")
            w.muted = true
            cam.enabled = false; mic.enabled = false
            compare(cam.Accessible.name, "Turn camera on")
            compare(mic.Accessible.name, "Unmute mic")
            cam.destroy(); mic.destroy()
        }

        // Every other bar button is still named by its label.
        function test_others_keep_their_label() {
            const w = callWindow()
            const share = control(w, "ShareButton")
            compare(share.Accessible.name, share.label)
            share.destroy()
        }
    }
}
