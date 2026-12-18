// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calls-lines-test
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

    // --calls-lines-test, with --calls-app-test (whose run it replaces: it
    // keeps the default capture away): Teams Phone lines (TASK-0631) from
    // a fixture in Teams' own shapes, as no test account has another
    // number or a delegator: the tabs after Personal, the split Call's
    // menu, then a line's tab and a delegator's picked; then quits.
    // CALLSLINES lines, `-cl-<n>.png`.
    Timer {
        running: Qt.application.arguments.indexOf("--calls-lines-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cl-" + n + ".png"))) }
        onTriggered: {
            const v = needCalls()
            if (step === 0) { callsAppTest.stop(); rail.current = "calls" }
            // phone_lines::tabs / lines of Primary +14255550100, Alternate
            // +14255550101, Private +14255550199 and a delegator.
            if (step === 1) v.phoneLinesForTest = {
                tabs: [{ id: "2e5426a1-157b-4113-80e8-e81cfb4ead99", tabType: "PERSONAL", displayName: "", showAvatar: false, isPrimary: true, alternateId: "+14255550100", delegatorId: "", privateLineId: "+14255550199" },
                       { id: "multilineTabId:+14255550101", tabType: "PHONELINE", displayName: "+14255550101", showAvatar: false, isPrimary: false, alternateId: "+14255550101", delegatorId: "", privateLineId: "" },
                       { id: "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34", tabType: "SLA", displayName: "", showAvatar: true, isPrimary: false, alternateId: "", delegatorId: "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34", privateLineId: "" }],
                lines: [{ id: "2e5426a1-157b-4113-80e8-e81cfb4ead99", telephoneNumber: "+14255550100", isPrimary: true },
                        { id: "multilineTabId:+14255550101", telephoneNumber: "+14255550101", isPrimary: false }] }
            else if (step === 3) { console.warn("CALLSLINES tabs", JSON.stringify(v.lineTabs.map(t => t.tabType + ":" + t.id)), "shown", v.lineTab); shot("1-tabs") }
            else if (step === 4) {
                // Something to call, so Call is live.
                v.dialPaneForTest().typeForTest("425")
                console.warn("CALLSLINES call", v.dialPaneForTest().callLabel, JSON.stringify(v.dialPaneForTest().callAsItems.map(i => i.separator ? "--" : i.label + (i.enabled === false ? " (off)" : ""))))
                v.dialPaneForTest().openCallAsForTest(); shot("2-call-as")
            }
            else if (step === 5) { v.dialPaneForTest().closeCallAsForTest(); v.lineTab = "multilineTabId:+14255550101"; console.warn("CALLSLINES picked", v.lineTab, v.dialPaneForTest().callLabel, v.dialPaneForTest().callFromSelf); shot("3-line") }
            else if (step === 6) { v.lineTab = "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34"; console.warn("CALLSLINES picked", v.lineTab, v.dialPaneForTest().callLabel, v.dialPaneForTest().callFromSelf); shot("4-delegator") }
            else if (step === 7) { v.dialPaneForTest().typeForTest(""); v.lineTab = ""; v.phoneLinesForTest = null; console.warn("CALLSLINES cleared", v.lineTabs.length, v.dialPaneForTest().callLabel); stop(); Qt.quit() }
            step++
        }
    }
    ]
}
