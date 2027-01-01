// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The recording consent question belongs to the call that asked it
// (RecordingConsent.qml, TASK-0513): when that call ends, or another call
// takes its place, the question closes and what waited on the answer is
// dropped, so a question from the last call is never still open in the
// next one. The same call going from connecting to connected keeps it.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 700
    height: 400

    Ost.Theme { id: theme }
    CallBackend {
        id: callBackend
        Component.onCompleted: Backends.call = callBackend
    }

    Ost.RecordingConsent { id: consent }

    TestCase {
        name: "RecordingConsentCallEnd"
        when: windowShown

        function init() {
            consent.answerForTest(false)
            consent.continueForTest(false)
            callBackend.callThreadId = "19:meeting_a@thread.v2"
            callBackend.callState = "connected"
            callBackend.callRecordingConsentEnabled = true
            tryVerify(() => !consent.stateForTest().dialog && !consent.stateForTest().starter)
        }

        function ask() {
            callBackend.recordingConsentAsked("mic")
            tryVerify(() => consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "mic")
        }

        function shown(item, text) {
            if (item.text === text && item.visible) return item
            for (const c of item.children) {
                const found = shown(c, text)
                if (found) return found
            }
            return null
        }

        // Unmute pressed in a consult that needs our agreement (TASK-1455):
        // why nothing opened, and where to agree, until the mic is open, or
        // the consult or the call is over (left, its consult may still show).
        function test_an_unmute_that_opened_nothing_says_why() {
            for (const over of [() => callBackend.callMuted = false, () => callBackend.callConsultJson = "",
                                () => callBackend.callState = "ended", () => callBackend.callState = ""]) {
                callBackend.callState = "connected"
                callBackend.callMuted = true
                callBackend.callConsultJson = JSON.stringify({ state: "connected", name: "OST Test 3" })
                verify(!consent.stateForTest().notice && !consent.heldBack)
                callBackend.recordingConsentFailed(false, "consult")
                tryVerify(() => consent.stateForTest().notice)
                const heading = shown(consent, "Your microphone is muted")
                verify(heading && !heading.truncated, "the title is missing or cut off")
                verify(shown(consent, consent.failure.text), "the reason isn't drawn")
                verify(consent.failure.text.includes("Merge the calls to agree"), consent.failure.text)
                // The consult's own news leaves it.
                callBackend.callConsultJson = JSON.stringify({ state: "merging", name: "OST Test 3" })
                verify(consent.heldBack)
                over()
                tryVerify(() => !consent.stateForTest().notice)
            }
            // The failed answer's alert isn't the consult's: it stays.
            callBackend.recordingConsentFailed(true, "")
            callBackend.callMuted = true
            callBackend.callMuted = false
            verify(consent.stateForTest().notice && !consent.heldBack)
            consent.failure = null
        }

        function test_the_call_ends_the_question_closes() {
            ask()
            callBackend.callState = "ended"
            tryVerify(() => !consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "")
            // The next call opens with no question.
            callBackend.callState = "connecting"
            callBackend.callState = "connected"
            verify(!consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "")
        }

        function test_no_call_left_the_question_closes() {
            ask()
            callBackend.callState = ""
            tryVerify(() => !consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "")
        }

        function test_another_call_takes_its_place_the_question_closes() {
            ask()
            callBackend.callThreadId = "19:meeting_b@thread.v2"
            tryVerify(() => !consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "")
        }

        function test_the_same_call_connecting_then_connected_keeps_it() {
            callBackend.callState = "connecting"
            ask()
            callBackend.callState = "connected"
            wait(50)
            verify(consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "mic")
        }

        // The Yes button of the open question, found as a screen reader
        // finds it (the dialog lives in the window's overlay).
        function yesButton() {
            const find = it => {
                if (!it) return null
                if (it.visible && it.Accessible.name === "Yes" && it.Accessible.role === Accessible.Button) return it
                for (const c of it.children) { const f = find(c); if (f) return f }
                return null
            }
            return find(consent.Overlay.overlay)
        }
        function answers() { return callBackend.mockCalls.filter(c => c[0] === "recordingConsent") }

        // A question left over from call A can't be answered for call B:
        // not by Enter (Yes had the focus), a click where Yes was, or the
        // test's press; whichever of the state and the thread changes first.
        function test_a_question_from_call_a_cant_answer_for_call_b_data() {
            return [{ tag: "state first", stateFirst: true }, { tag: "thread first", stateFirst: false }]
        }
        function test_a_question_from_call_a_cant_answer_for_call_b(data) {
            // In call A the press answers (the count reads the calls).
            ask()
            callBackend.mockCalls = []
            consent.answerForTest(true)
            compare(answers().length, 1, "a press in call A answers")
            // Asked again in A; B takes A's place.
            ask()
            const yes = yesButton()
            verify(yes, "Yes is shown")
            const at = yes.mapToItem(root, yes.width / 2, yes.height / 2)
            callBackend.mockCalls = []
            if (data.stateFirst) {
                callBackend.callState = "connecting"
                callBackend.callThreadId = "19:meeting_b@thread.v2"
                callBackend.callState = "connected"
            } else {
                callBackend.callThreadId = "19:meeting_b@thread.v2"
                callBackend.callState = "connecting"
                callBackend.callState = "connected"
            }
            tryVerify(() => !consent.stateForTest().dialog)
            compare(consent.stateForTest().pending, "")
            keyClick(Qt.Key_Return)
            mouseClick(root, at.x, at.y)
            consent.answerForTest(true)
            compare(answers().length, 0, "nothing answers for call B")
        }

        function test_the_starters_question_closes_and_nothing_starts() {
            let started = 0
            consent.beforeStart(() => started += 1)
            tryVerify(() => consent.stateForTest().starter)
            callBackend.callState = "ended"
            tryVerify(() => !consent.stateForTest().starter)
            consent.continueForTest(true)
            compare(started, 0)
        }
    }
}
