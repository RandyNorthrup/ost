// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --onedrive-columns-test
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

    // --onedrive-columns-test [--shots=<dir>] [--summarize]: read only
    // (TASK-0340). Shared ▸ With you's column menus (each opened, then
    // Name A to Z / Z to A, Shared by A to Z, Date shared Older to newer,
    // back to Newer to older), Home scrolled as a page, and with
    // --summarize For you's first Summarize (OneDrive's Copilot pane, its
    // answer after 40 s). Logs COLUMNS lines.
    Timer {
        running: Qt.application.arguments.indexOf("--onedrive-columns-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/columns-" + tag + ".png"))
            const d = needOneDrive().driveData
            const names = () => needOneDrive().shown.map(i => (i.title || i.name) + " · " + (i.modified_by || "")).join(" ; ")
            const sortAs = (f, asc, tag) => { needOneDrive().sharedSortField = f; needOneDrive().sharedSortAsc = asc; console.warn("COLUMNS", tag, names()) }
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("shared") }
            else if (step === 1 && !(d.view === "shared" && (d.items || d.error)) && ++wait < 60) return
            else if (step === 1) { wait = 0; console.warn("COLUMNS default", names()); cap("shared") }
            else if (step === 2) needOneDrive().sharedMenuRequested(0)
            else if (step === 3) cap("menu-name")
            else if (step === 4) needOneDrive().sharedMenuRequested(1)
            else if (step === 5) cap("menu-date")
            else if (step === 6) needOneDrive().sharedMenuRequested(2)
            else if (step === 7) cap("menu-by")
            else if (step === 8) { needOneDrive().sharedMenuRequested(-1); sortAs("name", true, "name-az") }
            else if (step === 9) { cap("name-az"); sortAs("name", false, "name-za") }
            else if (step === 10) sortAs("by", true, "by-az")
            else if (step === 11) { cap("by-az"); sortAs("shared", true, "date-old") }
            else if (step === 12) sortAs("shared", false, "date-new")
            else if (step === 13) needOneDrive().open("recent")
            else if (step === 14 && !(d.view === "recent" && (d.items || d.error)) && ++wait < 60) return
            else if (step === 14) { wait = 0; cap("home-top") }
            else if (step === 15) console.warn("COLUMNS home scroll", JSON.stringify(needOneDrive().homeScrollForTest(400)))
            else if (step === 16) cap("home-scrolled")
            else if (step === 17) {
                console.warn("COLUMNS home end", JSON.stringify(needOneDrive().homeScrollForTest(100000)))
                if (!Qt.application.arguments.includes("--summarize")) { Qt.quit(); return }
            }
            else if (step === 18) {
                cap("home-end")
                needOneDrive().homeScrollForTest(0)
                const c = (d.for_you || []).find(x => x.summarize)
                console.warn("COLUMNS summarize", c ? c.title : "none")
                if (!c) { Qt.quit(); return }
                needOneDrive().summarize(c, "Summarize \"" + c.file_name + "\"")
            }
            else if (step === 19 && needOneDrive().copilotForTest().state !== "asked" && needOneDrive().copilotForTest().state !== "failed" && ++wait < 30) return
            else if (step === 19) { wait = 0; console.warn("COLUMNS copilot", JSON.stringify(needOneDrive().copilotForTest())); cap("copilot-asked") }
            else if (step === 20 && ++wait < 20) return
            else if (step === 20) { console.warn("COLUMNS copilot later", JSON.stringify(needOneDrive().copilotForTest())); cap("copilot-answer") }
            else if (step === 21) Qt.quit()
            step++
        }
    }
    ]
}
