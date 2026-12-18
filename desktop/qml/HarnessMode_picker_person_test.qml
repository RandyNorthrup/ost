// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --picker-person-test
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

    // --picker-person-test (TASK-0128): Copy to's picker search for "OST" in
    // My files, the Person pill and its menu (people, then typed
    // --picker-person=<name>), that person picked (the results narrowed),
    // Clear. PICKERPERSON lines; pictures picker-person-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--picker-person-test")) && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = t => window.contentItem.grabToImage(r => r.saveToFile(shots + "/picker-person-" + t + ".png"))
            const name = (Qt.application.arguments.find(a => a.startsWith("--picker-person=")) || "").slice(16) || "OST Test 2"
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const pp = fa.pickerHookForTest()
            const log = (t, x) => console.warn("PICKERPERSON", t, JSON.stringify(x))
            const results = () => (pp.shown && pp.shown.items || []).map(i => i.name + " (" + i.created_by + ")")
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) fa.actForTest(it, "Copy to")
            else if (step === 4) fa.pickerSearchForTest((Qt.application.arguments.find(a => a.startsWith("--picker-person-query=")) || "--picker-person-query=OST").slice(22), Qt.application.arguments.indexOf("--picker-person-all") >= 0)
            else if (step === 5) { if (pp.loading && ++wait < 30) return; wait = 0; log("results", results()); step = 59 }
            else if (step === 62) { log("locations", (pp.shown && pp.shown.items || []).filter(i => i.location_kind).map(i => [i.name, i.location_kind, (i.location || []).join("/"), pp.locationPics[i.location_web] || null])); cap("results") }
            else if (step === 63) step = 5
            else if (step === 6) pp.personMenuForTest(true)
            else if (step === 7) { if (pp.peopleLoading && ++wait < 30) return; wait = 0; log("people", pp.peopleFound.map(p => p.name)); cap("menu") }
            else if (step === 8) pp.personTypeForTest(name)
            else if (step === 9) { if (pp.peopleLoading && ++wait < 30) return; wait = 0; log("typed", pp.peopleFound.map(p => p.name)); cap("typed") }
            else if (step === 10) { const p = pp.peopleFound.find(x => x.name === name) || pp.peopleFound[0]; pp.personMenuForTest(false); if (p) pp.setPerson(p); log("picked", p || null) }
            else if (step === 11) { if (pp.loading && ++wait < 30) return; wait = 0; log("narrowed", results()); cap("narrowed") }
            else if (step === 12) pp.setPerson(null)
            else if (step === 13) { if (pp.loading && ++wait < 30) return; wait = 0; log("cleared", results()); fa.closeAllForTest(); Qt.quit() }
            step++
        }
    }
    ]
}
