// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --picker-test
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

    // --picker-test: the Copy to picker on ost-share-test.txt: My files,
    // Shared, Favorites, People, Meetings, More places…, a search in My
    // files and in all files, the date filter's menu and Last 7 days, and
    // a result's Location opened; --picker-live also makes "OST picker test"
    // with New folder (opened, then deleted).
    Timer {
        running: Qt.application.arguments.indexOf("--picker-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const live = Qt.application.arguments.indexOf("--picker-live") >= 0
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const log = (tag, x) => console.warn("PICKER", tag, JSON.stringify(x))
            const st = () => fa.pickerStateForTest()
            // Each place is logged and captured once it has loaded, then
            // the next is opened a step later (the capture is async).
            const settled = () => !st().loading
            const places = ["mine", "shared", "favorites", "people", "meetings", "more"]
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) fa.actForTest(it, "Copy to")
            else if (step >= 3 && step < 15) {
                const k = Math.floor((step - 3) / 2), p = places[k]
                if ((step - 3) % 2 === 0) { if (!settled()) return; log(p, st()); cap(p) }
                else if (k + 1 < places.length) fa.pickerPlaceForTest(places[k + 1])
                else fa.pickerPlaceForTest("mine")
            }
            else if (step === 15) fa.pickerSearchForTest("Recordings", false)
            else if (step === 16 && !settled()) return
            else if (step === 16) { log("search mine", st()); cap("search") }
            else if (step === 17) fa.pickerSearchForTest("ost", true)
            else if (step === 18 && !settled()) return
            else if (step === 18) { log("search all", st()); cap("search-all") }
            else if (step === 19) fa.pickerDatesMenuForTest(true)
            else if (step === 20) cap("dates-menu")
            else if (step === 21) { fa.pickerDatesMenuForTest(false); fa.pickerDatesForTest("last7Days") }
            else if (step === 22 && !settled()) return
            else if (step === 22) { log("last 7 days", st()); cap("search-7days") }
            else if (step === 23) log("location", fa.pickerLocationForTest("OST threads test"))
            else if (step === 24 && !settled()) return
            else if (step === 24) { log("location opened", st()); cap("location") }
            else if (step === 25) fa.pickerPlaceForTest("mine")
            else if (step === 26 && !live) { fa.closeAllForTest(); Qt.quit() }
            else if (step === 26 && !settled()) return
            else if (step === 26) fa.pickerNewFolderForTest("OST picker test")
            else if (step === 27 && !settled()) return
            else if (step === 27) { log("new folder", st()); cap("new-folder") }
            else if (step === 28) { fa.closeAllForTest(); needOneDrive().open("myfiles") }
            else if (step === 29 && !needOneDrive().deleteForTest("OST picker test")) return
            else if (step === 29) log("delete", true)
            else if (step === 31) needOneDrive().open("myfiles")
            else if (step === 32 && !(d.items || []).length) return
            else if (step === 32) { log("gone", !(d.items || []).some(i => i.name === "OST picker test")); Qt.quit() }
            step++
        }
    }
    ]
}
