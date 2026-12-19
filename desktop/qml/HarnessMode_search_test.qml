// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --search-test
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

    // --search-test[=<text>]: type <text> ("Ran" by default; "" for the
    // box focused with nothing typed) into search and capture the
    // suggestions, logged as SEARCHSUGGEST lines.
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a === "--search-test" || a.startsWith("--search-test=")) || ""
        running: arg !== "" && backend.signedIn
        interval: 4000; repeat: true
        property int n: 0
        property bool picked: false
        onTriggered: {
            const text = arg.indexOf("=") > 0 ? arg.slice(arg.indexOf("=") + 1) : "Ran"
            if (n++ === 0) { titleBar.typeSearch(text); return }
            const r = chatBackend.suggestJson ? JSON.parse(chatBackend.suggestJson) : {}
            // --search-pick=<kind>: then pick the first suggestion of that
            // kind and log where it went (SEARCHPICK).
            const pickArg = Qt.application.arguments.find(a => a.startsWith("--search-pick=")) || ""
            if (picked) {
                console.warn("SEARCHPICK", rail.current, chatBackend.currentChatId, chatBackend.currentChatName, needSearch().visible ? needSearch().query + " / " + needSearch().tab : "")
                window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-pick.png")); Qt.quit() })
                stop()
                return
            }
            if ((String(r.query || "") === text.trim() && (r.groups || []).length) || n > 8) {
                for (const g of (r.groups || [])) console.warn("SEARCHSUGGEST", g.id, g.title, JSON.stringify(g.items.map(i => [i.kind, i.title || i.name || "", i.sub || i.who || i.place || ""])))
                if (pickArg) {
                    const i = titleBar.suggestionsForTest().findIndex(x => x.kind === pickArg.slice(14))
                    console.warn("SEARCHPICK choose", pickArg.slice(14), i)
                    window.contentItem.grabToImage(r => r.saveToFile(window.shotPath))
                    if (i >= 0) titleBar.chooseForTest(i)
                    picked = true
                    return
                }
                window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath); Qt.quit() })
                stop()
            }
        }
    }
    ]
}
