// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-caching-test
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

    // --app-caching-test[=<list>]: Teams' app caching for the app bar's
    // hosted apps (TASK-0557), one after another: open the app and wait for
    // its page (appInitialization success or appLoaded, up to 40 s), go to
    // Chat, after 6 s note whether its page is kept, then open it again and
    // time how long until its page answers (a kept page: success after
    // Teams' load event; an unloaded one: a fresh page). APPCACHE lines:
    // {app, cacheable, keptState, kept, reopenMs, fresh}; with
    // --shots=<dir> a picture of each reopened app (appcache-<app>.png).
    // Default list planner,onenote,shifts,clipchamp,whiteboard; quits
    // unless --app-caching-stay.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--app-caching-test")) && backend.signedIn && chatList.chats.length > 1
        interval: 250; repeat: true
        property var items: ((Qt.application.arguments.find(a => a.startsWith("--app-caching-test=")) || "").slice(19) || "planner,onenote,shifts,clipchamp,whiteboard").split(",")
        property int idx: 0
        property string phase: "open"
        property double at: 0
        property int seen: 0
        property var prev: null
        property var row: ({})
        onTriggered: {
            if (idx >= items.length) return
            const item = items[idx]
            const v = window.hostedAppView(item)
            const loaded = (evs, from) => evs.slice(from).some(e => e === "success" || e === "appLoaded")
            const now = Date.now()
            if (phase === "open") { rail.openApp(item); at = now; row = { app: item }; phase = "wait" }
            else if (phase === "wait") {
                if ((v && loaded(v.hostEvents, 0)) || now - at > 40000) {
                    row.loadMs = now - at; row.cacheable = v ? v.hostCacheable : null
                    rail.current = "chat"; at = now; phase = "hidden"
                }
            } else if (phase === "hidden") {
                if (now - at > 6000) {
                    row.kept = !!v; row.keptState = v ? v.hostCacheState : ""
                    seen = v ? v.hostEvents.length : 0
                    prev = v
                    rail.openApp(item); at = now; phase = "reopen"
                }
            } else if (phase === "reopen") {
                const w = window.hostedAppView(item)
                const same = !!w && w === prev
                const from = same ? seen : 0
                // (A kept page shows at once; it may not answer load.)
                if ((w && loaded(w.hostEvents, from)) || now - at > (same ? 5000 : 40000)) {
                    row.reopenMs = now - at; row.answered = !!w && loaded(w.hostEvents, from); row.samePage = same
                    row.fresh = !!w && w.hostEvents.slice(from).indexOf("initialize") >= 0
                    console.warn("APPCACHE", JSON.stringify(row))
                    const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "").slice(8)
                    if (dir) window.contentItem.grabToImage(r => r.saveToFile(dir + "/appcache-" + item + ".png"))
                    at = now; phase = "shown"
                }
            } else if (phase === "shown" && now - at > 1500) { rail.current = "chat"; at = now; phase = "next" }
            else if (phase === "next" && now - at > 3000) {
                idx++; phase = "open"
                if (idx >= items.length && Qt.application.arguments.indexOf("--app-caching-stay") < 0) Qt.quit()
            }
        }
    }
    ]
}
