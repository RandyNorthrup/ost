// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --test-call-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --test-call-test: Settings ▸ Devices ▸ Make a test call (TASK-0141):
    // the Devices page, Teams' test call in the call window (the Echo
    // bot's prompt, your recording played back), then the results screen,
    // its Device settings pane and Close. Leaves the call itself after
    // 120 s if the bot hasn't ended it. Logs TESTCALL lines; pictures
    // -devices, -call, -report, -report-devices.
    Timer {
        running: Qt.application.arguments.indexOf("--test-call-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int ended: -1
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function callShot(n) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        onTriggered: {
            console.warn("TESTCALL", step, "state", callBackend.callState, "test", callBackend.callTest, "muted", callBackend.callMuted, "camera", callBackend.callCameraOn, "report", callBackend.callTestReport, "vi", callBackend.voiceIsolationJson, backend.voiceIsolationStats())
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("devices") }
            else if (step === 1) shot("devices")
            else if (step === 2) callBackend.makeTestCall()
            else if (step === 10) callShot("call")
            // --test-call-copilot: Copilot in the test call (a calling
            // scenario): its question captured, then dismissed.
            else if (step === 12 && Qt.application.arguments.indexOf("--test-call-copilot") >= 0) needCallWindow().runControl("MeetingCollabButton")
            else if (step === 13 && Qt.application.arguments.indexOf("--test-call-copilot") >= 0) {
                const a = needCallWindow().copilotAskForTest()
                console.warn("TESTCALL copilot ask", a.visible, a.Accessible.name, "copilotOnly", needCallWindow().copilotOnly, "calling", needCallWindow().callingScenario)
                callShot("copilot-ask")
            } else if (step === 14 && Qt.application.arguments.indexOf("--test-call-copilot") >= 0) needCallWindow().copilotAskForTest().visible = false
            else if (step === 60 && callBackend.callState !== "ended" && callBackend.callState !== "") { console.warn("TESTCALL leaving"); callBackend.hangUp() }
            if (step > 2 && ended < 0 && callBackend.callState === "ended") ended = step
            if (ended >= 0) {
                if (step === ended + 1) callShot("report")
                else if (step === ended + 2) needCallWindow().testReportForTest().showDevices = true
                else if (step === ended + 3) callShot("report-devices")
                else if (step === ended + 4) { needCallWindow().testReportForTest().closed(); }
                else if (step === ended + 5) { console.warn("TESTCALL closed, state", JSON.stringify(callBackend.callState), "window", needCallWindow().visible); Qt.quit(); return }
            }
            if (step > 90) { console.warn("TESTCALL gave up"); Qt.quit(); return }
            step++
        }
    }
    ]
}
