// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calls-voicemail-test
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

    // --calls-voicemail-test with --shots=<dir> (TASK-0606, TASK-0630): the
    // Calls history's calls with a voicemail: logs VOICEMAIL rows (all, then
    // the Voicemail filter), captures voicemail-list.png, opens the first
    // one's Details, waits for its voicemail (logs it, without the audio's
    // path) and captures voicemail-details.png, then quits.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--calls-voicemail-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            var dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/calls").slice(8) + "/"
            var shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "voicemail-" + n + ".png"))
            var v = callsView
            if (step === 0) rail.current = "calls"
            else if (step === 1 && (!v || v.calls.length === 0) && ++wait < 20) return
            else if (step === 2) { console.warn("VOICEMAIL calls", v.calls.length, "with voicemail", v.calls.filter(c => !!c.voicemail).length); v.rowsForTest().slice(0, 12).forEach(r => console.warn("VOICEMAIL row", r)); shot("all") }
            else if (step === 3) v.filterForTest("", "voicemail")
            else if (step === 4) { v.rowsForTest().forEach(r => console.warn("VOICEMAIL filtered", r)); shot("list") }
            else if (step === 5) { v.unfilterForTest(); v.filter = "voicemail"; if (v.shown.length) v.detailsForTest(0) }
            else if (step === 6) { var j = callBackend.voicemailJson ? JSON.parse(callBackend.voicemailJson) : null; if (!j && ++wait < 30) return; if (j) { var c = Object.assign({}, j); c.audio = c.audio ? "(file)" : ""; console.warn("VOICEMAIL details", JSON.stringify(c)) } shot("details") }
            else if (step === 7) Qt.quit()
            step++
        }
    }
    ]
}
