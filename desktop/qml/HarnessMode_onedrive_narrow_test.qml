// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --onedrive-narrow-test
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

    // --onedrive-narrow-test (TASK-0402): OneDrive and View more apps as
    // Teams'. ODN lines, a step every 3 s: Home in the main window at 946 x
    // 593 and at 1280 x 680 (the pane, the card, the Recent pills and the
    // filter box); OneDrive's app bar menu, its Open in new window and the
    // window (946 x 593), narrowed to 700 (the "All ▾" pill and its menu,
    // Word picked from it) and widened to 1300; the main window's OneDrive
    // in My files while the window keeps Home, then the window claiming its
    // place back; the main window's My files filtered by Editor @Me keeping
    // its filter when it takes the backend back from the window, and, both in
    // My files with only the window filtered, losing the window's filter;
    // View more apps' rows (their tiles). Pictures
    // odn-<step>.png. Quits unless --onedrive-narrow-stay.
    Timer {
        running: Qt.application.arguments.indexOf("--onedrive-narrow-test") >= 0 && backend.signedIn && rail.barApps.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property int waits: 0
        property string mainOptions: ""
        property var w: null
        function log(tag, x) { console.warn("ODN", tag, JSON.stringify(x)) }
        // (The window's root item, so open popups are in the picture.)
        function cap(tag, win) { const c = (win || window).contentItem; (c.parent || c).grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-odn-" + tag + ".png"))) }
        function wv() { return w ? w.oneDriveForTest() : null }
        function ready(v) { return v && !filesBackend.driveBusy && v.driveData && v.driveData.view === (v.asked ? v.asked.view : "") }
        onTriggered: {
            if (step === 0) { window.width = 946; window.height = 593; rail.current = "onedrive"; needOneDrive().open("recent") }
            else if (step === 2) { if (!ready(oneDrive)) return; log("main 946", needOneDrive().homeLayoutForTest()); cap("main-946") }
            else if (step === 3) { window.width = 1280; window.height = 680 }
            else if (step === 4) { log("main 1280", needOneDrive().homeLayoutForTest()); cap("main-1280") }
            else if (step === 5) {
                const e = rail.barEntries.find(x => x.key === "onedrive")
                log("rail menu", e ? rail.flatMenu(rail.menuFor(e, true)).map(x => x.separator ? "|" : x.label) : "no OneDrive on the bar")
                if (e) rail.runMenu(e, "popOut")
                w = window.appWindows["onedrive"] || null
                log("window", w ? { title: w.title, size: [w.width, w.height] } : null)
            }
            else if (step === 7) { if (!ready(wv())) return; log("window 946", wv().homeLayoutForTest()); cap("window-946", w) }
            else if (step === 8) { wv().openPillMenuForTest(); log("more menu 946", wv().pillMenuForTest()) }
            else if (step === 9) cap("window-946-more", w)
            else if (step === 10) { wv().closePillMenusForTest(); w.width = 700 }
            else if (step === 11) { log("window 700", wv().homeLayoutForTest()); cap("window-700", w); wv().openPillMenuForTest(); log("all menu", wv().pillMenuForTest()) }
            else if (step === 12) cap("window-700-menu", w)
            else if (step === 13) { wv().pills = ["Word"]; wv().closePillMenusForTest() }
            else if (step === 14) { log("window 700 Word", wv().homeLayoutForTest()); cap("window-700-word", w) }
            else if (step === 15) { wv().pills = []; w.width = 1300 }
            else if (step === 16) { log("window 1300", wv().homeLayoutForTest()); cap("window-1300", w) }
            else if (step === 17) { w.width = 946; needOneDrive().open("myfiles") }
            else if (step === 18) { if (!ready(oneDrive)) return; log("apart", { main: needOneDrive().driveData.view, window: wv().driveData.view, backend: JSON.parse(filesBackend.driveJson || "{}").view, tokens: [needOneDrive().placeToken, wv().placeToken], served: needOneDrive().homeLayoutForTest().served }); wv().claim() }
            else if (step === 20) { if (!ready(wv())) return; log("claimed", { main: needOneDrive().driveData.view, window: wv().driveData.view, backend: JSON.parse(filesBackend.driveJson || "{}").view, tokens: [needOneDrive().placeToken, wv().placeToken], served: needOneDrive().homeLayoutForTest().served }); cap("window-946-after", w) }
            // The main window's My files filtered by its first editor; the
            // window takes the backend, then the main window takes it back
            // with its filter.
            else if (step === 21) needOneDrive().filterPaneForTest("Editor")
            else if (step === 22) {
                const p = needOneDrive().filterPaneStateForTest()
                if (!(p.served && p.served.values !== undefined) || !(p.rows || []).length) { if (++waits < 20) return; log("no editors", p) }
                else { needOneDrive().filterTickForTest(p.rows[0].value); needOneDrive().filterApplyForTest() }
                waits = 0
            }
            else if (step === 23) { if (!ready(oneDrive) || !(needOneDrive().driveData.filters || []).length) { if (++waits < 20) return }; waits = 0; log("main filtered", needOneDrive().filtersForTest()); wv().claim() }
            else if (step === 24) { if (!ready(wv())) return; log("window took it", { served: needOneDrive().homeLayoutForTest().served, window: wv().placeToken }); w.hide(); needOneDrive().claim() }
            // (The window hidden, so it doesn't take the backend back as the
            // window in use.)
            // (The backend answers the place, then the place with its filters,
            // in either order; the view takes only the filtered one.)
            else if (step === 25) { const b = JSON.parse(filesBackend.driveJson || "{}"); if (b.view !== "folder" || filesBackend.driveBusy) { if (++waits < 20) return }; waits = 0; log("main took it back", Object.assign({ served: needOneDrive().homeLayoutForTest().served, main: needOneDrive().placeToken, backendFilters: (JSON.parse(filesBackend.driveJson || "{}").filters || []).length }, needOneDrive().filtersForTest())); needOneDrive().applyFilters([]) }
            else if (step === 26) { if (!ready(oneDrive) || (needOneDrive().driveData.filters || []).length) { if (++waits < 20) return }; waits = 0; log("cleared", needOneDrive().filtersForTest()); w.show(); wv().open("myfiles") }
            // Both in My files, the window filtered and the main window not:
            // the main window taking the backend back drops the window's
            // filter.
            else if (step === 27) { if (!ready(wv())) return; wv().applyFilters([{ field: "Editor", values: ["@Me"], labels: ["@Me"] }]) }
            else if (step === 28) { if (!ready(wv()) || !(wv().driveData.filters || []).length) { if (++waits < 20) return }; waits = 0; log("window filtered", wv().filtersForTest()); w.hide(); needOneDrive().claim() }
            else if (step === 29) { const b = JSON.parse(filesBackend.driveJson || "{}"); if (filesBackend.driveBusy || (b.filters || []).length) { if (++waits < 20) return }; waits = 0; log("main unfiltered", Object.assign({ served: needOneDrive().homeLayoutForTest().served, backendFilters: (b.filters || []).length }, needOneDrive().filtersForTest())) }
            // Filter by panes in both: the main window's (My files) keeps
            // its options while the window's (a subfolder) loads its own.
            else if (step === 30) needOneDrive().filterPaneForTest("Editor")
            else if (step === 31) {
                const p = needOneDrive().filterPaneStateForTest()
                if (!(p.served && p.served.values !== undefined)) { if (++waits < 20) return }
                waits = 0; mainOptions = JSON.stringify(p.served.values || []); log("main pane", p.served)
                const f = (wv().driveData.items || []).find(i => i.is_folder)
                w.show(); if (f) wv().openFolder(f.name, f.drive_id, f.id)
            }
            else if (step === 32) { if (!ready(wv())) return; wv().filterPaneForTest("Editor") }
            else if (step === 33) {
                const p = wv().filterPaneStateForTest()
                if (!(p.served && p.served.values !== undefined)) { if (++waits < 20) return }
                waits = 0
                const m = needOneDrive().filterPaneStateForTest()
                log("panes apart", { window: p.served, mainKept: JSON.stringify(m.served.values || []) === mainOptions, mainOpen: m.open })
            }
            else if (step === 34) { w.close(); needOneDrive().closeFilterPaneForTest(); rail.openFlyout() }
            else if (step === 35) { log("flyout", rail.flyoutRowsForTest()); cap("flyout") }
            else if (step === 36) { rail.closeMenusForTest(); needOneDrive().open("recent"); if (Qt.application.arguments.indexOf("--onedrive-narrow-stay") < 0) Qt.quit() }
            step++
        }
    }
    ]
}
