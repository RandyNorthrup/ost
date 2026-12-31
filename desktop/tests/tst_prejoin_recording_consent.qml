// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The pre-join of a meeting that needs our agreement to being recorded
// (PreJoin.qml, TASK-1258), as Teams' pre-join has it: nothing pops up by
// itself, the mic and the camera go off with a note each, and every way to
// turn one on asks "Do you agree to the use of your audio and video?" first.
// Yes turns on the switch that was pressed, No leaves it off, and closing
// the question is no answer. In the lobby the same question is the waiting
// call's, and its answer goes at once. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ otherAccountsJson: "[]" }) }
    ChatBackend { id: chatBackend; mockReturns: ({ threadWindowsJson: "[]" }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property bool prejoinConnecting: false; property var md: null }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    SignalSpy { id: joined; signalName: "join" }

    TestCase {
        id: test
        name: "PreJoinRecordingConsent"
        when: windowShown

        readonly property string url: "https://teams.example/meet/1"
        /// The saved settings, and whether the backend takes a Yes for this
        /// meeting (kept in a plain object: the stand-ins read it as asked).
        readonly property var now: ({ saved: {}, takes: true })
        property var w: null

        // One window for all: each function opens the pre-join in it anew.
        function initTestCase() {
            callBackend.mockReturns = ({ videoDevices: "{}", roomDevices: "[]", audioDevices: "{}", networkOnline: true })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PreJoin.qml"))
            compare(c.status, Component.Ready, c.errorString())
            w = c.createObject(top, { width: 1200, height: 800 })
            verify(w)
            joined.target = w
            // (Keys go to the window the test case is in.)
            test.parent = w.contentItem
        }
        function cleanupTestCase() { joined.target = null; test.parent = top; w.destroy() }
        function init() {
            now.saved = { prejoinVideoState: "true" }
            now.takes = true
            settingsBackend.mockReturns = ({
                setting: name => now.saved[name] || "",
                setSetting: (name, value) => { now.saved[name] = value }
            })
            // As the backend does: a Yes for the open pre-join's meeting
            // stops the asking, a No doesn't.
            callBackend.mockReturns = ({
                videoDevices: "{}", roomDevices: "[]", audioDevices: "{}", setCameraPreview: true, inMeetingElsewhere: false, networkOnline: true,
                answerPrejoinRecording: (link, agree) => { if (agree && now.takes && link === url) callBackend.prejoinRecordingAsks = false },
                lobbyAsksRecording: link => link === url
            })
            w.lobby = false
            callBackend.callRecordingConsentRequired = false
            callBackend.agreedWaits = false
            callBackend.callState = ""
            callBackend.prejoinInfoJson = "{}"
            callBackend.prejoinRecordingAsks = false
            w.width = 1200
            w.openFor(url, "OST TEST", null, null)
            tryVerify(() => w.visible)
            // (The question takes keys only in the active window.)
            w.requestActivate()
            tryVerify(() => w.active)
            verify(w.micOn && w.cameraOn, "both on, as saved")
            callBackend.mockCalls = []
            joined.clear()
        }
        function cleanup() { w.close() }

        function dialog() { return w.recordingDialogForTest() }
        function answers() { return callBackend.mockCalls.filter(c => c[0] === "answerPrejoinRecording").map(c => c.slice(1)) }
        function find(item, name) {
            if (!item.visible) return null
            if (item.Accessible.name === name && item.width > 0) return item
            for (const c of item.children) { const f = find(c, name); if (f) return f }
            return null
        }
        /// A click on the shown control read as `name`.
        function press(root, name) {
            let it = null
            tryVerify(() => (it = find(root, name)) !== null, 5000, name)
            mouseClick(it, it.width / 2, it.height / 2)
        }
        function asks() {
            callBackend.prejoinRecordingAsks = true
            verify(!w.micOn && !w.cameraOn, "both off")
        }

        function test_without_it_nothing_asks() {
            w.switchMic(false); w.switchCamera(false)
            press(w.contentItem, "Microphone"); press(w.contentItem, "Camera")
            verify(w.micOn && w.cameraOn)
            verify(!dialog().opened)
            compare(w.recordingTipsForTest(), { mic: false, camera: false })
            compare(answers(), [])
        }

        /// The switches go off and say why; the question waits for a press.
        /// One that was off already has no note.
        function test_they_go_off_with_a_note_each() {
            asks()
            compare(w.recordingTipsForTest(), { mic: true, camera: true })
            verify(!dialog().visible, "nothing asked by itself")
            compare(answers(), [])
            // The recording ended: free again, and still off.
            callBackend.prejoinRecordingAsks = false
            verify(!w.micOn && !w.cameraOn, "nothing comes on by itself")
            tryCompare(w.recordingTipsForTest(), "mic", false)
            press(w.contentItem, "Camera")
            verify(w.cameraOn && !dialog().visible)
            callBackend.prejoinRecordingAsks = true
            compare(w.recordingTipsForTest(), { mic: false, camera: true })
        }

        function test_every_way_on_asks_first_data() {
            return [
                { tag: "the mic switch", what: "micOn", go: () => press(w.contentItem, "Microphone") },
                { tag: "the narrow mic switch", what: "micOn", width: 600, go: () => press(w.contentItem, "Microphone") },
                { tag: "the device list's mute", what: "micOn", go: () => { w.deviceFlyoutForTest("mic"); press(w.contentItem, "Unmute"); w.deviceFlyoutForTest("") } },
                { tag: "a headset", what: "micOn", go: () => w.switchMic(true) },
                { tag: "the camera switch", what: "cameraOn", go: () => press(w.contentItem, "Camera") }
            ]
        }
        function test_every_way_on_asks_first(d) {
            if (d.width) { w.width = d.width; tryVerify(() => w.narrow) }
            const other = d.what === "micOn" ? "cameraOn" : "micOn"
            asks()
            // Closed without an answer: none is given, and the pre-join
            // stays.
            d.go()
            tryVerify(() => dialog().opened)
            verify(!w[d.what])
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dialog().visible)
            verify(w.visible && !w[d.what])
            compare(answers(), [])
            // No: off, and the next press asks again.
            d.go()
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "No. Reject to be recorded and transcribed.")
            tryVerify(() => !dialog().visible)
            verify(!w[d.what])
            compare(answers(), [[url, false]])
            // Yes: what was pressed comes on, nothing else, and nothing
            // asks any more.
            d.go()
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
            verify(w[d.what])
            verify(!w[other])
            compare(answers(), [[url, false], [url, true]])
            w.switchMic(true); w.switchCamera(true)
            verify(w.micOn && w.cameraOn && !dialog().visible)
        }

        /// A Yes the backend doesn't take (it was for another pre-join) opens
        /// nothing here.
        function test_a_yes_that_isnt_taken_leaves_it_off() {
            asks()
            now.takes = false
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
            verify(!w.micOn)
        }

        /// Joined without an answer: both off, an avatar too. Your choices
        /// are kept as you made them; one you change after a Yes is yours.
        function test_the_join_and_the_saved_choices() {
            w.switchMic(false)
            press(w.contentItem, "Microphone")
            asks()
            avatarHost.app = { url: "about:blank" }
            videoEffects.avatarCamera = true; videoEffects.avatarId = "one"
            w.joinNow()
            compare(joined.count, 1)
            compare([joined.signalArguments[0][0], joined.signalArguments[0][2]], [false, false])
            compare([now.saved.prejoinVideoState, now.saved.prejoinMicState], ["true", "true"])
            avatarHost.app = {}
            videoEffects.avatarCamera = false; videoEffects.avatarId = ""
        }
        function test_your_own_choice_after_a_yes_is_kept() {
            asks()
            press(w.contentItem, "Camera")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
            verify(w.cameraOn)
            press(w.contentItem, "Camera")
            w.joinNow()
            compare([joined.signalArguments[0][0], joined.signalArguments[0][2]], [false, false])
            compare(now.saved.prejoinVideoState, "false")
        }

        /// The question goes with its page, and none opens once we join.
        function test_the_question_goes_with_its_page() {
            asks()
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            w.openFor("https://teams.example/meet/2", "OST TEST", null, null)
            tryVerify(() => !dialog().visible)
            compare(answers(), [])
            callBackend.prejoinRecordingAsks = false
            callBackend.prejoinRecordingAsks = true
            w.joinNow()
            verify(w.connecting)
            w.switchMic(true)
            verify(!dialog().visible && !w.micOn)
        }

        /// Joined with both on, and held in the lobby.
        function inLobby() {
            w.joinNow()
            compare(joined.count, 1)
            callBackend.callState = "lobby"
            w.lobby = true
            verify(w.micOn && w.cameraOn && !w.connecting)
            callBackend.mockCalls = []
        }
        function sent() { return callBackend.mockCalls.filter(c => c[0] === "recordingConsent").map(c => c.slice(1)) }

        /// In the lobby the waiting call asks. The mic opens with the Yes,
        /// by the call; the camera's switch goes on once the call has our
        /// agreement.
        function test_the_lobby_asks_for_its_call() {
            inLobby()
            callBackend.callRecordingConsentRequired = true
            verify(!w.micOn && !w.cameraOn, "both off")
            compare(w.recordingTipsForTest(), { mic: true, camera: true })
            verify(!dialog().visible, "nothing asked by itself")
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "No. Reject to be recorded and transcribed.")
            tryVerify(() => !dialog().visible)
            compare(sent(), [[false, ""]])
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
            compare(sent(), [[false, ""], [true, "mic"]])
            verify(!w.micOn, "the call opens it")
            press(w.contentItem, "Camera")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
            compare(sent().length, 3)
            compare(sent()[2], [true, "lobbyCamera"])
            verify(!w.cameraOn, "not before our agreement counts")
            callBackend.callRecordingConsentRequired = false
            verify(w.cameraOn && !w.micOn)
            compare(answers(), [], "nothing for the pre-join's own call")
        }

        /// A press on `name` in the lobby, answered Yes; the meeting doesn't
        /// have the answer yet.
        function yes(name) {
            press(w.contentItem, name)
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
        }
        /// Let in before the camera's Yes is through: the call has it as the
        /// camera's, and it isn't taken back. A question still open then
        /// goes, unanswered.
        function test_let_in_before_the_cameras_yes_is_through() {
            inLobby()
            callBackend.callRecordingConsentRequired = true
            yes("Camera")
            compare(sent(), [[true, "lobbyCamera"]])
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            callBackend.callState = "connected"
            w.lobby = false
            tryVerify(() => !dialog().visible)
            callBackend.callRecordingConsentRequired = false
            compare(sent(), [[true, "lobbyCamera"]])
            verify(!w.cameraOn, "the call's camera, not this page's")
        }
        /// A Yes to the mic's question meanwhile leaves the camera's be; a
        /// No is for both.
        function test_a_second_answer_in_the_lobby_data() {
            return [{ tag: "yes", answer: "Yes", on: true, action: "mic" },
                    { tag: "no", answer: "No. Reject to be recorded and transcribed.", on: false, action: "" }]
        }
        function test_a_second_answer_in_the_lobby(d) {
            inLobby()
            callBackend.callRecordingConsentRequired = true
            yes("Camera")
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, d.answer)
            tryVerify(() => !dialog().visible)
            compare(sent(), [[true, "lobbyCamera"], [d.on, d.action]])
            callBackend.callRecordingConsentRequired = false
            compare(w.cameraOn, d.on)
        }

        /// Our answer didn't go: the switch stays off, its note says so, and
        /// it doesn't come on by itself later.
        function test_an_answer_that_fails_in_the_lobby() {
            inLobby()
            callBackend.callRecordingConsentRequired = true
            press(w.contentItem, "Camera")
            tryVerify(() => dialog().opened)
            press(dialog().contentItem, "Yes")
            tryVerify(() => !dialog().visible)
            callBackend.recordingConsentFailed(true, "")
            compare(w.recordingTipsForTest().camera, true)
            compare(w.recordingFailure, "We couldn't process your request. Try again.")
            callBackend.callRecordingConsentRequired = false
            verify(!w.cameraOn)
        }

        /// Agreed before joining: the lobby's switches stay as chosen while
        /// that is on its way, and go off when it doesn't count. Turning one
        /// on meanwhile asks.
        function test_agreed_before_joining() {
            inLobby()
            callBackend.agreedWaits = true
            callBackend.callRecordingConsentRequired = true
            verify(w.micOn && w.cameraOn, "as chosen")
            compare(w.recordingTipsForTest(), { mic: false, camera: false })
            press(w.contentItem, "Microphone")
            verify(!w.micOn)
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            verify(!w.micOn)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dialog().visible)
            verify(w.visible && w.cameraOn)
            callBackend.agreedWaits = false
            verify(!w.cameraOn)
            compare(w.recordingTipsForTest(), { mic: false, camera: true })
        }

        /// Let in, or not let in after all (this window then stays, with
        /// Rejoin): a question still open goes with the lobby, unanswered,
        /// and is kept as no answer for the pre-join either.
        function test_the_question_goes_with_the_lobby() {
            inLobby()
            callBackend.callRecordingConsentRequired = true
            press(w.contentItem, "Microphone")
            tryVerify(() => dialog().opened)
            w.retryReason = "denied"
            callBackend.callState = ""
            w.lobby = false
            tryVerify(() => !dialog().visible)
            verify(w.visible && !w.micOn && !w.cameraOn)
            compare(sent(), [])
            compare(answers(), [])
        }

        /// Another call's lobby: this pre-join's switches ask it nothing.
        function test_another_calls_lobby() {
            inLobby()
            callBackend.callRecordingConsentRequired = true
            w.joinUrl = "https://teams.example/meet/2"
            w.switchMic(true)
            verify(!dialog().visible && !w.micOn)
        }
    }
}
