// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calls-history-test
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

    // --calls-history-test with --shots=<dir> (TASK-0355): the Calls app's history
    // as Teams desktop shows it: logs CALLS <row> for every row, then
    // captures calls-*.png: the list, a row hovered, a group call's and a
    // 1:1 call's ··· menu, Details of several calls, filter mode (by name,
    // then a type chip) and Report a concern (never sent).
    // --calls-history-remove=<message id> then removes that call from view.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--calls-history-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/calls").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "history-" + n + ".png"))
            const v = callsView
            const find = re => v.findForTest(re)
            if (step === 0) rail.current = "calls"
            else if (step === 1 && v.calls.length === 0) return
            else if (step === 2) { v.rowsForTest().forEach(r => console.warn("CALLS", r)); shot("list") }
            else if (step === 3) { v.testHover = 0; shot("hover-group") }
            else if (step === 4) { const i = find("^OST Test 3 \\| Incoming$"); v.testHover = i; shot("hover-1to1") }
            else if (step === 5) { v.testHover = -1; console.warn("CALLS menu group", JSON.stringify(v.menuForTest(0))) }
            else if (step === 6) shot("menu-group")
            else if (step === 7) { v.closeMenusForTest(); console.warn("CALLS menu 1to1", JSON.stringify(v.menuForTest(find("^OST Test 3 \\| Incoming$"))), "contacts", JSON.stringify(window.contacts().map(c => c.name + " " + c.mri))) }
            else if (step === 8) shot("menu-1to1")
            else if (step >= 9 && step <= 20) {
                // Odd steps open a call's Details, even ones capture it.
                const k = Math.floor((step - 9) / 2)
                if ((step - 9) % 2 === 1) { console.warn("CALLS buttons", k, JSON.stringify(v.detailsButtonsForTest())); shot("details-" + k); return step++ }
                v.closeMenusForTest()
                const which = ["^OST TEST 348 ost \\| Outgoing", "^OST Test 3 \\| Missed incoming$", "^OST Test 3, \\+1 \\| Incoming from", "^Release planning", "^OST Test 3 \\| Incoming$", "^OST, \\+1 \\| Incoming from OST Test 2"][k]
                const i = find(which)
                if (i >= 0) { const c = v.shown[i]; console.warn("CALLS details", which, i, "member", c.member, "group", c.is_group, "thread", (c.thread_id || "").slice(0, 12)) }
                // (a draft typed for one call is gone on the next)
                if (i >= 0) {
                    v.detailsForTest(i)
                    if (k > 0) console.warn("CALLS quick draft after switching", JSON.stringify(v.quickForTest()))
                    v.setQuickForTest("draft for " + which)
                }
            }
            else if (step === 21) { v.filterForTest("test 3", ""); }
            else if (step === 22) { v.rowsForTest().slice(0, 6).forEach(r => console.warn("CALLS filtered", r)); shot("filter-name") }
            else if (step === 23) { v.filterForTest("", "missed") }
            else if (step === 24) { v.rowsForTest().slice(0, 4).forEach(r => console.warn("CALLS missed", r)); shot("filter-missed") }
            else if (step === 25) { v.filterForTest("348", "") }
            else if (step === 26) { console.warn("CALLS filter 348:", v.rowsForTest().length, "rows"); v.unfilterForTest(); v.reportForTest(find("^OST Test 3 \\| Incoming$")) }
            else if (step === 27) shot("report")
            else if (step === 28) {
                v.closeReportForTest()
                const rm = (args.find(a => a.startsWith("--calls-history-remove=")) || "").slice(23)
                if (rm) { console.warn("CALLS removing", rm); callBackend.removeCall(rm) }
            }
            else if (step === 29) { console.warn("CALLS rows now", v.calls.length); Qt.quit() }
            step++
        }
    }
    ]
}
