// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --people-test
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

    Timer {
        running: Qt.application.arguments.indexOf("--people-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/people-" + tag + ".png"))
            const live = Qt.application.arguments.includes("--people-live")
            const st = tag => console.warn("PEOPLE", tag, JSON.stringify(peopleApp.stateForTest()))
            const t2 = () => peopleApp.find("OST Test 2")
            const ps = () => peopleApp.pickerStateForTest()
            if (step === 0) { rail.openApp("people"); peopleApp.view = "all" }
            else if (step === 1 && (!peopleApp.data_.contacts || peopleApp.busy) && ++wait < 60) return
            else if (step === 1) { wait = 0; st("list"); cap("list") }
            // (A picture's tick changes nothing: grabToImage is asynchronous.)
            else if (step === 2) peopleApp.openForTest("sort")
            else if (step === 3) cap("sort-menu")
            else if (step === 4) { peopleApp.openForTest("close"); peopleApp.pickSortField("LAST_NAME"); st("last") }
            else if (step === 5) { peopleApp.pickSortField("COMPANY"); st("company") }
            else if (step === 6) { peopleApp.pickSortField("RECENTLY_ADDED"); st("recent"); peopleApp.openForTest("sort") }
            else if (step === 7) cap("sort-recent")
            else if (step === 8) { peopleApp.openForTest("close"); peopleApp.setSort("FIRST_NAME", "DESCENDING"); st("first-za") }
            else if (step === 9) { peopleApp.setSort("FIRST_NAME", "ASCENDING"); peopleApp.setKeywordForTest("nort"); st("find-nort") }
            else if (step === 10) { peopleApp.setKeywordForTest("805"); st("find-805") }
            else if (step === 11) { peopleApp.setKeywordForTest("zzqx"); st("find-none") }
            else if (step === 12) cap("find-none")
            else if (step === 13) { peopleApp.setKeywordForTest(""); peopleApp.openForTest("columns") }
            else if (step === 14) cap("columns-menu")
            else if (step === 15) { peopleApp.openForTest("close"); peopleApp.showCategories = true; st("categories-on") }
            else if (step === 16) cap("categories-on")
            else if (step === 17) { peopleApp.showCategories = false; peopleApp.saveColumns() }
            // The picker: OST Test 2.
            else if (step === 18) peopleApp.openForTest("add")
            else if (step === 19) cap("add-empty")
            else if (step === 20) peopleApp.pickerTypeForTest("OST Test 2")
            else if (step === 21 && ps().options.length === 0 && ++wait < 15) return
            else if (step === 21) { wait = 0; console.warn("PEOPLE picker", JSON.stringify(ps().options)); cap("picker") }
            else if (step === 22) {
                const i = ps().options.findIndex(o => o.indexOf("OST Test 2 /") === 0)
                console.warn("PEOPLE pick", i)
                if (i >= 0) peopleApp.pickForTest(i)
            }
            else if (step === 23) cap("picked")
            else if (step === 24) { peopleApp.addPressForTest(); console.warn("PEOPLE form", JSON.stringify(peopleApp.formForTest())) }
            else if (step === 25) cap("form")
            else if (step === 26) {
                if (!live || t2()) { if (t2()) console.warn("PEOPLE OST Test 2 already a contact: not changing it"); peopleApp.openForTest("close"); step = 60; return }
                peopleApp.saveFormForTest()
            }
            // Live: the test contact, then its changes, each undone.
            else if (step === 27 && !t2() && ++wait < 30) return
            else if (step === 27) { wait = 0; const c = t2(); console.warn("PEOPLE added", !!c, c ? [c.email, c.mri].join(" | ") : ""); cap("added") }
            else if (step === 28) peopleApp.op("speedDial", t2(), { on: true })
            else if (step === 29 && !(t2() && t2().speed_dial) && ++wait < 15) return
            else if (step === 29) { wait = 0; console.warn("PEOPLE speed dial", !!(t2() && t2().speed_dial)); peopleApp.op("favorite", t2(), { on: true }) }
            else if (step === 30 && !(t2() && t2().favorite) && ++wait < 15) return
            else if (step === 30) { wait = 0; console.warn("PEOPLE favorite", !!(t2() && t2().favorite)); peopleApp.op("category", t2(), { name: "OST test category", color: "", on: true }) }
            else if (step === 31 && !(t2() && (t2().categories || []).length) && ++wait < 15) return
            else if (step === 31) { wait = 0; console.warn("PEOPLE category", JSON.stringify(t2() ? t2().categories : []), JSON.stringify(peopleApp.categories)); cap("changed") }
            else if (step === 32) peopleApp.editForTest(t2())
            else if (step === 33) { console.warn("PEOPLE edit form", JSON.stringify(peopleApp.formForTest())); peopleApp.setCompanyForTest("OST test company") }
            else if (step === 34) cap("edit")
            else if (step === 35) peopleApp.saveFormForTest()
            else if (step === 36 && !(t2() && t2().company === "OST test company") && ++wait < 15) return
            else if (step === 36) { wait = 0; console.warn("PEOPLE company", t2() ? t2().company : ""); cap("edited") }
            else if (step === 37) peopleApp.op("category", t2(), { name: "OST test category", on: false })
            else if (step === 38 && !(t2() && (t2().categories || []).length === 0) && ++wait < 15) return
            else if (step === 38) { wait = 0; peopleApp.op("speedDial", t2(), { on: false }) }
            else if (step === 39 && !(t2() && !t2().speed_dial) && ++wait < 15) return
            else if (step === 39) { wait = 0; if (!Qt.application.arguments.includes("--people-keep")) peopleApp.remove(t2().id) }
            else if (step === 40 && t2() && !Qt.application.arguments.includes("--people-keep") && ++wait < 15) return
            else if (step === 40) { wait = 0; console.warn("PEOPLE deleted", !t2(), "categories", JSON.stringify(peopleApp.categories)); step = 60; return }
            // A typed number.
            else if (step === 61) { peopleApp.openForTest("add"); peopleApp.pickerTypeForTest("5551234567") }
            else if (step === 62 && ps().options.length === 0 && ++wait < 15) return
            else if (step === 62) { wait = 0; console.warn("PEOPLE number", JSON.stringify(ps().options)); cap("number") }
            else if (step === 63) peopleApp.pickForTest(0)
            else if (step === 64) { peopleApp.addPressForTest(); console.warn("PEOPLE number form", JSON.stringify(peopleApp.formForTest())) }
            else if (step === 65) cap("number-form")
            else if (step === 66) peopleApp.openForTest("close")
            else if (step === 67) Qt.quit()
            step++
        }
    }
    ]
}
