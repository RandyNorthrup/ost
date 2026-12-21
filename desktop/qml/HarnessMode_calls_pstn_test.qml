// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calls-pstn-test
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

    // --calls-pstn-test with --shots=<dir> (TASK-0398): a call with a phone
    // number in the Calls history as Teams desktop shows it: logs CALLS pstn
    // lines (the header's geometry, the row and its accessible name, its ···
    // menu, Details' name, badge and buttons, the report dialog's Block) and
    // captures pstn-*.png (list, hover, menu, details, report; never sent).
    // --calls-pstn-block then blocks the number from the menu, logs the menu
    // (Unblock), unblocks it and logs the menu again (Block);
    // --calls-pstn-block-only stops once it's blocked, --calls-pstn-unblock
    // only unblocks it; --calls-pstn-contact captures Add contact's form
    // (pstn-contact.png, nothing saved).
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--calls-pstn-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property int row: -1
        onTriggered: {
            const dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/calls").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "pstn-" + n + ".png"))
            const v = callsView
            if (step === 0) rail.current = "calls"
            else if (step === 1 && v.calls.length === 0) return
            else if (step === 2) {
                row = v.shown.findIndex(c => v.isPstn(c))
                console.warn("CALLS pstn header", JSON.stringify(v.headerForTest()))
                if (row < 0) { console.warn("CALLS pstn no phone call in the history"); Qt.quit(); return }
                const c = v.shown[row]
                console.warn("CALLS pstn row", row, v.rowsForTest()[row], "mri", c.peer_mri, "pstn", c.pstn, "blocked", v.isBlocked(c.peer_mri), "pstnCalling", v.pstnCalling, "block list", JSON.stringify(v.blocked))
                shot("list")
            }
            else if (step === 3) { v.testHover = row; shot("hover") }
            else if (step === 4) { v.testHover = -1; console.warn("CALLS pstn menu", JSON.stringify(v.menuForTest(row))) }
            else if (step === 5) shot("menu")
            else if (step === 6) { v.closeMenusForTest(); v.detailsForTest(row) }
            else if (step === 7) { console.warn("CALLS pstn details", JSON.stringify(v.detailsStateForTest())); shot("details") }
            else if (step === 8) { v.reportForTest(row) }
            else if (step === 9) { console.warn("CALLS pstn report", JSON.stringify(v.reportBlockForTest())); shot("report") }
            else if (step === 10) {
                v.closeReportForTest()
                // (--calls-pstn-contact: Add contact's form for the number)
                if (args.indexOf("--calls-pstn-contact") >= 0) { v.actForTest(row, "contact"); step = 20; return }
                // (--calls-pstn-unblock: only unblock a number left blocked)
                if (args.indexOf("--calls-pstn-unblock") >= 0) { console.warn("CALLS pstn unblocking", v.shown[row].peer_mri); v.actForTest(row, "unblock"); step = 15; return }
                if (args.indexOf("--calls-pstn-block") < 0 && args.indexOf("--calls-pstn-block-only") < 0) { Qt.quit(); return }
                console.warn("CALLS pstn blocking", v.shown[row].peer_mri); v.actForTest(row, "block")
            }
            // (the list read again at once, as when Calls shows: it may still
            // be the old one, and the accepted Block must stay)
            else if (step === 11) v.loadBlocked()
            else if (step === 12) {
                console.warn("CALLS pstn menu after block", JSON.stringify(v.menuForTest(row)), "blocked", v.isBlocked(v.shown[row].peer_mri)); v.closeMenusForTest()
                // (--calls-pstn-block-only leaves it blocked, to compare with Teams)
                if (args.indexOf("--calls-pstn-block-only") >= 0) { Qt.quit(); return }
            }
            else if (step === 13) { v.reportForTest(row) }
            else if (step === 14) { console.warn("CALLS pstn report when blocked", JSON.stringify(v.reportBlockForTest())); v.closeReportForTest(); v.actForTest(row, "unblock") }
            else if (step === 15) v.loadBlocked()
            else if (step === 16) { console.warn("CALLS pstn menu after unblock", JSON.stringify(v.menuForTest(row)), "blocked", v.isBlocked(v.shown[row].peer_mri)); v.closeMenusForTest() }
            else if (step === 17) Qt.quit()
            else if (step === 22) shot("contact")
            else if (step === 23) { if (peopleApp) peopleApp.openForTest("close"); Qt.quit() }
            step++
        }
    }
    ]
}
