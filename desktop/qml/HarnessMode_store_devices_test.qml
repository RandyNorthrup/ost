// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --manage-apps-test --quick-start-test --store-devices-test --store-filter-test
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

    // --store-devices-test: the Store's Devices menu, Headsets (STOREDEV
    // page: count, the first devices), its filter, the first device's
    // details, Add to cart, the cart, emptied again, and Featured; pictures
    // store-dev-*.png. --store-filter-test: Popular on Teams' See all, its
    // filter tree (STOREFILTER groups) and Bot + Free to add picked (the
    // apps kept, the pills); store-filter-*.png. --manage-apps-test: Manage
    // your apps (MANAGEAPPS rows), Praise expanded, Sort, Upload an app;
    // manage-apps-*.png. --quick-start-test=<app> (~ for spaces): that
    // installed app's quick-start dialog (QUICKSTART state), its chats' View
    // more, then searches "OST", with the Chats pill, and
    // --quick-start-search=<text> (~ for spaces; default "Test 2") with its
    // powerbar chats, then its meetings' View more; with
    // --quick-start-queries=<text>,<text>,… each searched in the dialog
    // opened anew (QUICKSTART query-<text>, quick-start-query-<n>.png
    // scrolled to the end);
    // quick-start-*.png. Each quits unless --store-stay.
    Timer {
        readonly property string which: Qt.application.arguments.indexOf("--store-devices-test") >= 0 ? "devices" : Qt.application.arguments.indexOf("--store-filter-test") >= 0 ? "filter" : Qt.application.arguments.indexOf("--manage-apps-test") >= 0 ? "manage" : Qt.application.arguments.some(a => a.startsWith("--quick-start-test=")) ? "quickstart" : ""
        property var qs: null
        running: (Qt.application.arguments.indexOf("--store-devices-test") >= 0 || Qt.application.arguments.indexOf("--store-filter-test") >= 0 || Qt.application.arguments.indexOf("--manage-apps-test") >= 0 || Qt.application.arguments.some(a => a.startsWith("--quick-start-test="))) && which.length > 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const done = () => { if (Qt.application.arguments.indexOf("--store-stay") < 0) Qt.quit() }
            if (step === 0) { rail.current = "add"; step++; return }
            if (step < 12 && (needStore().busy || !needStore().feedCols.length) && !needStore().reply.error) { step++; return }
            if (step < 12) step = 12
            const s = step - 12
            if (which === "devices") {
                if (s === 0) needStore().menuForTest("devices")
                else if (s === 1) { console.warn("STOREDEV menu", JSON.stringify(needStore().devicesNav.map(d => d.title + "/" + d.icon))); cap("store-dev-menu"); needStore().closeMenuForTest(); needStore().openDevices("headsets") }
                else if (s === 4) { const d = needStore().deviceData || {}; console.warn("STOREDEV page", JSON.stringify({ title: d.title, description: d.description, count: (d.devices || []).length, first: (d.devices || []).slice(0, 6).map(x => x.id + " " + x.name + " " + x.price_text), error: d.error || "" })); cap("store-dev-headsets") }
                else if (s === 5) needStore().deviceFilterForTest()
                else if (s === 6) cap("store-dev-filter")
                else if (s === 7) { needStore().closeDeviceDialogsForTest(); console.warn("STOREDEV details", needStore().deviceDetailsForTest(0)) }
                else if (s === 10) { console.warn("STOREDEV details state", needStore().deviceDetailsStateForTest()); cap("store-dev-details") }
                else if (s === 11) needStore().addFirstToCartForTest()
                else if (s === 12) { console.warn("STOREDEV after add", needStore().deviceDetailsStateForTest(), "cart", needStore().cartCount); cap("store-dev-added") }
                else if (s === 13) needStore().openCartForTest()
                else if (s === 14) cap("store-dev-cart")
                // (--store-checkout: Check out instead, the Client Store page left open.)
                else if (s === 15 && Qt.application.arguments.indexOf("--store-checkout") >= 0) { needStore().checkoutForTest(); console.warn("STOREDEV checkout", needStore().checkoutCartForTest()); running = false }
                else if (s === 15) needStore().emptyCartForTest()
                else if (s === 16) { console.warn("STOREDEV emptied", needStore().cartCount); cap("store-dev-cart-empty") }
                else if (s === 17) { needStore().closeDeviceDialogsForTest(); needStore().openDevices("featured") }
                else if (s === 20) { const d = needStore().deviceData || {}; console.warn("STOREDEV featured", (d.devices || []).length, JSON.stringify((d.devices || []).slice(0, 4).map(x => x.id))); cap("store-dev-featured"); done() }
            } else if (which === "filter") {
                if (s === 0) { const c = needStore().feedCols.find(c => c.title === "Popular on Teams") || needStore().feedCols[0]; needStore().openPage(c.id) }
                else if (s === 3) { console.warn("STOREFILTER groups", needStore().appFilterForTest()); cap("store-filter-tree") }
                else if (s === 4) console.warn("STOREFILTER picked Bot+Free", needStore().pickForTest(["Bot", "Free"]))
                else if (s === 5) cap("store-filter-picked")
                else if (s === 6) needStore().closeDeviceDialogsForTest()
                else if (s === 7) cap("store-filter-pills")
                else if (s === 8) { console.warn("STOREFILTER cleared", needStore().pickForTest([])); done() }
            } else if (which === "quickstart") {
                const name = Qt.application.arguments.find(a => a.startsWith("--quick-start-test=")).slice(19).replace(/~/g, " ")
                const q2 = (Qt.application.arguments.find(a => a.startsWith("--quick-start-search=")) || "--quick-start-search=Test 2").slice(21).replace(/~/g, " ")
                const queries = ((Qt.application.arguments.find(a => a.startsWith("--quick-start-queries=")) || "").slice(22)).split(",").filter(x => x).map(x => x.replace(/~/g, " "))
                const log = tag => console.warn("QUICKSTART", tag, qs ? qs.stateForTest() : "no dialog")
                if (s === 0) { qs = needStore().quickStartForTest(name); console.warn("QUICKSTART open", name, !!qs) }
                else if (s === 3) { log("main"); cap("quick-start") }
                else if (s === 4) qs.expandForTest("chat")
                else if (s === 5) { log("chats-more"); cap("quick-start-chats") }
                else if (s === 6) { qs.expandForTest(""); qs.searchForTest("OST") }
                else if (s === 8) { log("search-OST"); cap("quick-start-search") }
                else if (s === 9) qs.scopeForTest("chat")
                else if (s === 10) { log("search-OST-chats"); cap("quick-start-search-chats") }
                else if (s === 11) { qs.scopeForTest(""); qs.searchForTest(q2) }
                else if (s === 15) { log("search-" + q2); cap("quick-start-search2"); qs.searchForTest(""); qs.expandForTest("meeting") }
                else if (s === 16) {
                    log("meetings-more"); cap("quick-start-meetings")
                    if (!queries.length) done()
                }
                // Each of --quick-start-queries in a dialog opened anew (as
                // Teams' picker forgets earlier searches when it closes).
                else if (s >= 17) {
                    const i = Math.floor((s - 17) / 3), k = (s - 17) % 3
                    if (i >= queries.length) done()
                    else if (k === 0) { qs = needStore().quickStartForTest(name); qs.searchForTest(queries[i]) }
                    else if (k === 1) qs.scrollForTest(100000)
                    else if (k === 2) { log("query-" + queries[i]); cap("quick-start-query-" + i) }
                }
            } else if (which === "manage") {
                const m = needStore().manageForTest()
                if (s === 0) needStore().openManage()
                else if (s === 4) { console.warn("MANAGEAPPS rows", JSON.stringify(m.rowsForTest()), m.error); cap("manage-apps") }
                // --manage-apps-remove=<app name> (~ for spaces): that app's
                // personal copy removed as its bin does (Teams' dialog
                // confirmed), then the list again.
                else if (s === 5 && Qt.application.arguments.some(a => a.startsWith("--manage-apps-remove="))) {
                    const n = Qt.application.arguments.find(a => a.startsWith("--manage-apps-remove=")).slice(21).replace(/~/g, " ")
                    console.warn("MANAGEAPPS remove", n, JSON.stringify(m.appForTest(n)), m.expandForTest(n), m.removeForTest(n))
                }
                else if (s === 6 && Qt.application.arguments.some(a => a.startsWith("--manage-apps-remove="))) cap("manage-apps-remove")
                else if (s === 7 && Qt.application.arguments.some(a => a.startsWith("--manage-apps-remove="))) console.warn("MANAGEAPPS remove confirmed", m.confirmRemoveForTest())
                else if (s === 11 && Qt.application.arguments.some(a => a.startsWith("--manage-apps-remove="))) { console.warn("MANAGEAPPS rows after", JSON.stringify(m.rowsForTest()), m.error); cap("manage-apps-removed"); done() }
                else if (s > 4 && Qt.application.arguments.some(a => a.startsWith("--manage-apps-remove="))) {}
                else if (s === 5) console.warn("MANAGEAPPS expand", m.expandForTest("Praise"))
                else if (s === 6) cap("manage-apps-expanded")
                else if (s === 7) m.sortMenuForTest()
                else if (s === 8) cap("manage-apps-sort")
                else if (s === 9) { m.closeAllForTest(); m.sort = "az" }
                else if (s === 11) { console.warn("MANAGEAPPS az", JSON.stringify(m.rowsForTest().slice(0, 6))); m.uploadForTest() }
                else if (s === 12) cap("manage-apps-upload")
                else if (s === 13) { m.closeAllForTest(); done() }
            }
            step++
        }
    }
    ]
}
