// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --filter-by-test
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

    // --filter-by-test (TASK-0236): My files' Filter by as Teams' OneDrive
    // app: the Modified By and Modified menus, the Modified By pane (its
    // editors and @Me), SharePoint App ticked and applied (the bar, the
    // funnel, the narrowed rows), OST Test 1 added (two values), the
    // Modified pane with one date added, the people box typed
    // (--filter-person=<name>, default OST Test 2) and that person picked
    // with @Me, a chip's X, then Clear. FILTERBY lines; pictures
    // filter-by-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--filter-by-test")) && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property int wait: 0
        property int rows: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = t => window.contentItem.grabToImage(r => r.saveToFile(shots + "/filter-by-" + t + ".png"))
            const person = (Qt.application.arguments.find(a => a.startsWith("--filter-person=")) || "--filter-person=OST Test 2").slice(16)
            const log = (t, x) => console.warn("FILTERBY", t, JSON.stringify(x === undefined ? needOneDrive().filtersForTest() : x))
            const pane = needOneDrive().filterPaneStateForTest()
            const d = needOneDrive().driveData
            const served = () => pane.served && pane.served.values !== undefined
            const until = (ok, t) => { if (!ok && ++wait < 20) return false; if (!ok) log("timed out " + t, pane); wait = 0; return true }
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !(d.items || []).length) return
            else if (step === 2) { rows = d.items.length; log("start"); log("menu modified_by", needOneDrive().columnMenuForTest("modified_by")); log("menu modified", needOneDrive().columnMenuForTest("modified")) }
            else if (step === 3) { cap("menu-modified"); needOneDrive().filterPaneForTest("Editor") }
            else if (step === 4) { if (!until(served(), "editor values")) return; log("editor pane", pane); cap("pane-editor") }
            else if (step === 5) { log("ticked", needOneDrive().filterTickForTest("SharePoint App")); cap("pane-ticked") }
            else if (step === 6) needOneDrive().filterApplyForTest()
            else if (step === 7) { if (!until(!filesBackend.driveBusy && needOneDrive().filtersForTest().filters.length > 0, "apply")) return; log("filtered"); log("menu modified_by", needOneDrive().columnMenuForTest("modified_by")) }
            else if (step === 8) { cap("filtered"); needOneDrive().filterPaneForTest("Editor") }
            else if (step === 9) { if (!until(served(), "editor values 2")) return; needOneDrive().filterTickForTest("OST Test 1"); needOneDrive().filterApplyForTest() }
            else if (step === 10) { if (!until(!filesBackend.driveBusy, "apply 2")) return; log("two editors") }
            else if (step === 11) { cap("two-editors"); needOneDrive().filterPaneForTest("Modified") }
            else if (step === 12) { if (!until(served(), "dates")) return; log("modified pane", pane); cap("pane-modified") }
            else if (step === 13) { const v = (pane.served.values || [])[0]; log("ticked date", v ? needOneDrive().filterTickForTest(v.value) : null); needOneDrive().filterApplyForTest() }
            else if (step === 14) { if (!until(!filesBackend.driveBusy, "apply date")) return; log("date and editors") }
            else if (step === 15) { cap("date-and-editors"); needOneDrive().filterPaneForTest("Editor") }
            else if (step === 16) { if (!until(served(), "editor values 3")) return; needOneDrive().filterTypeForTest(person) }
            else if (step === 17) { if (!until(needOneDrive().filterPickPersonForTest(person), "people")) return; log("picked " + person, pane); cap("pane-person") }
            else if (step === 18) { needOneDrive().filterTickForTest("@Me"); log("with @Me", pane); needOneDrive().filterApplyForTest() }
            else if (step === 19) { if (!until(!filesBackend.driveBusy, "apply me")) return; log("with me and a person") }
            else if (step === 20) { cap("me"); const f = needOneDrive().filtersForTest().filters.find(x => x.field === "Modified"); if (f) needOneDrive().removeFilterValue("Modified", f.values[0]) }
            else if (step === 21) { if (!until(!filesBackend.driveBusy, "chip")) return; log("date chip removed") }
            else if (step === 22) needOneDrive().applyFilters([])
            else if (step === 23) { if (!until(!filesBackend.driveBusy, "clear")) return; log("cleared", { filters: needOneDrive().filtersForTest().filters, rows: (needOneDrive().driveData.items || []).length, before: rows }); cap("cleared") }
            else if (step === 24) Qt.quit()
            step++
        }
    }
    ]
}
