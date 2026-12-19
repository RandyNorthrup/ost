// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --vm-transfer-test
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

    // --vm-transfer-test (TASK-0180): Settings ▸ Calls ▸ Voicemail's answer
    // rule and transfer target. --vm-transfer-rule=<rule> picks a rule,
    // --vm-transfer-type=<text> types into the people picker (~ for a
    // space), --vm-transfer-pick=<row> picks that suggestion,
    // --vm-transfer-remove presses Delete, --vm-transfer-raw=<JSON> saves
    // those voicemail settings as they are; then the settings are read back
    // from the service. VMTRANSFER lines; -vmt-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--vm-transfer-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        function opt(n) { const a = Qt.application.arguments.find(x => x.startsWith("--vm-transfer-" + n + "=")); return a ? a.slice(("--vm-transfer-" + n + "=").length).replace(/~/g, " ") : "" }
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-vmt-" + n + ".png"))) }
        function log(tag, what, a, b) { console.warn("VMTRANSFER", tag, needSettings().vmTransferForTest(what || "state", a, b)) }
        function toCard() { const c = needSettings().cardsForTest().find(x => x[2] === "Voicemail"); if (c) needSettings().scrollByForTest(c[0] - 120) }
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("calls") }
            else if (step === 2) { toCard(); log("before") }
            else if (step === 3) { shot("before"); console.warn("VMTRANSFER rows", JSON.stringify(needSettings().cardRowsForTest("Voicemail"))) }
            else if (step === 4) { if (opt("rule")) log("rule", "rule", opt("rule")) }
            else if (step === 5) { shot("rule"); if (opt("type")) log("type", "type", opt("type")) }
            else if (step === 7) { log("typed"); shot("typed") }
            else if (step === 8) {
                const n = opt("pick")
                if (n !== "") { const st = JSON.parse(needSettings().vmTransferForTest("state")); const r = st.rows.rows[parseInt(n)]; if (r) log("pick", "pick", r[3], r[3].startsWith("8:orgid:") ? r[3].slice(8) : "") }
                if (Qt.application.arguments.indexOf("--vm-transfer-remove") >= 0) log("remove", "remove")
                if (opt("raw")) log("raw", "raw", opt("raw"))
            }
            else if (step === 10) { log("after"); shot("after"); settingsBackend.loadSettings() }
            else if (step === 13) { toCard(); log("readback"); console.warn("VMTRANSFER rows", JSON.stringify(needSettings().cardRowsForTest("Voicemail"))) }
            else if (step === 14) { shot("readback") }
            else if (step > 14) { Qt.quit(); return }
            step++
        }
    }
    ]
}
