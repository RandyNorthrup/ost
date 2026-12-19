// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --store-test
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

    // --store-test: open the Store and capture Home, scrolled; the Featured
    // and Categories menus; a See all page; a category page; a search for
    // "planner"; then Polls' details. Logs what loaded and quits.
    Timer {
        running: Qt.application.arguments.indexOf("--store-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            if (step === 0) rail.current = "add"
            else if (step < 12 && (needStore().busy || !needStore().feedCols.length) && !needStore().reply.error) { step++; return }
            else if (step < 13) {
                console.warn("STORE feed", JSON.stringify(needStore().feedCols.map(c => c.title + ": " + c.apps.slice(0, 4).map(a => a.name).join(", "))))
                console.warn("STORE menus", JSON.stringify({ featured: needStore().featuredNav.map(g => g.map(n => n.title + "/" + n.icon)), categories: needStore().categoryNav.map(n => n.title + "/" + n.icon) }), needStore().reply.error || "")
                cap("home"); step = 13; return
            }
            else if (step === 14) needStore().menuForTest("featured")
            else if (step === 15) cap("featured")
            else if (step === 16) { needStore().closeMenuForTest(); needStore().menuForTest("categories") }
            else if (step === 17) cap("categories")
            else if (step === 18) { needStore().closeMenuForTest(); needStore().openPage("popularapps") }
            else if (step === 20) { console.warn("STORE page", needStore().pageData ? needStore().pageData.title + " " + (needStore().pageData.apps || []).length : null); cap("seeall") }
            else if (step === 21) { const c = needStore().categoryNav[0]; if (c) needStore().openPage(c.id) }
            else if (step === 23) { console.warn("STORE group", needStore().pageData ? needStore().pageData.title + ": " + (needStore().pageData.sections || []).map(x => x.title).join(", ") : null); cap("group") }
            else if (step === 24) needStore().searchForTest("planner")
            else if (step === 26) { console.warn("STORE search", needStore().found ? (needStore().found.results || []).slice(0, 5).map(a => a.name).join(", ") : null); cap("search") }
            else if (step === 27) { needStore().home(); console.warn("STORE details", needStore().detailsForTest("Polls")) }
            else if (step === 29) cap("details")
            else if (step === 30) Qt.quit()
            step++
        }
    }
    ]
}
