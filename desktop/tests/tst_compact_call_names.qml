// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The compact call window (the call monitor) names its camera and mic by
// their action, as the call bar does (TASK-1186): "Turn camera on" / "Turn
// camera off", "Unmute mic" / "Mute mic", "Turn audio on" without audio; in
// its toolbar and in the gallery's toolbar while you present. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    CallBackend { id: callBackend }

    // The call state the window reads.
    QtObject {
        id: fakeCall
        property bool cameraOn: false
        property bool hasAudio: true
        property bool muted: true
        property bool sharing: false
        property string shareKind: ""
        property bool handRaised: false
        function stageGlow(who) { return [] }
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
        function toggleCamera() {}
        function toggleMute() {}
        function controlEnabled(name) { return true }
        function runControl(a) {}
        function leave() {}
    }

    TestCase {
        name: "CompactCallNames"
        when: windowShown

        function initTestCase() { Backends.core = backend; Backends.call = callBackend }
        function window() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CompactCallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, root, { call: fakeCall })
            verify(w)
            return w
        }
        // Every visible accessible button's name under an item.
        function names(item, out) {
            out = out || []
            for (let i = 0; i < item.children.length; ++i) {
                const k = item.children[i]
                if (k.visible && k.Accessible.role === Accessible.Button && k.Accessible.name) out.push(k.Accessible.name)
                names(k, out)
            }
            return out
        }
        function has(w, name) { return names(w.contentItem).indexOf(name) >= 0 }

        function test_toolbar_names_by_action() {
            fakeCall.sharing = false; fakeCall.cameraOn = false; fakeCall.hasAudio = true; fakeCall.muted = true
            const w = window()
            verify(has(w, "Turn camera on"), JSON.stringify(names(w.contentItem)))
            verify(has(w, "Unmute mic"), JSON.stringify(names(w.contentItem)))
            fakeCall.cameraOn = true; fakeCall.muted = false
            tryVerify(() => has(w, "Turn camera off") && has(w, "Mute mic"), 2000, JSON.stringify(names(w.contentItem)))
            fakeCall.hasAudio = false
            tryVerify(() => has(w, "Turn audio on"), 2000, JSON.stringify(names(w.contentItem)))
            verify(!has(w, "Camera") && !has(w, "Mic"), "no button is named by its label alone")
            fakeCall.hasAudio = true; fakeCall.muted = true; fakeCall.cameraOn = false
        }
        function test_gallery_toolbar_names_by_action() {
            fakeCall.sharing = true; fakeCall.shareKind = "screen"; fakeCall.cameraOn = false; fakeCall.muted = true
            const w = window()
            verify(w.gallery, "presenting: the gallery")
            verify(has(w, "Turn camera on") && has(w, "Unmute mic") && has(w, "Stop sharing"), JSON.stringify(names(w.contentItem)))
            fakeCall.sharing = false; fakeCall.shareKind = ""
        }
    }
}
