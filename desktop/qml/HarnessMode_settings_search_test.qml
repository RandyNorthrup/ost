// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --settings-search-test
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

    // --settings-search-test: Settings ▸ Find in Settings (TASK-0401).
    // Teams' queries (meeting controls, voicemail, theme, caption, noise)
    // as SEARCH lines with the rows' geometry, a pick (the page, the
    // setting focused and highlighted), no matches, Esc; then every index
    // item found by a vowel opened in turn: RESOLVE lines, MISSING for one
    // whose setting isn't on its page. Pictures -empty, -results, -picked,
    // -none. Changes nothing.
    Timer {
        running: Qt.application.arguments.indexOf("--settings-search-test") >= 0 && backend.signedIn && backend.orgName.length > 0
        interval: 900; repeat: true
        property int step: 0
        property var all: []
        property int missing: 0
        property int unfocusable: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function ui(tag) { console.warn("SEARCH", tag, JSON.stringify(needSettings().searchUiForTest())) }
        onTriggered: {
            const queries = ["meeting controls", "voicemail", "theme", "caption", "noise"]
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("general") }
            else if (step === 1) { needSettings().findBoxForTest().forceActiveFocus(); shot("empty") }
            else if (step >= 2 && step < 2 + queries.length) {
                const q = queries[step - 2]
                needSettings().searchForTest(q)
                ui(q)
                if (q === "voicemail") shot("results")
            } else if (step === 7) { needSettings().searchForTest("meeting controls"); needSettings().pickResultForTest(0) }
            else if (step === 8) { console.warn("SEARCH picked", needSettings().page, JSON.stringify(needSettings().highlightForTest())); ui("after-pick"); shot("picked") }
            else if (step === 9) { needSettings().searchForTest("zzqx"); ui("zzqx"); shot("none") }
            else if (step === 10) {
                // Esc clears; the pages come back.
                const f = needSettings().findBoxForTest(); f.forceActiveFocus()
                f.text = "x"; f.text = ""; needSettings().searchForTest("")
                ui("cleared")
                const seen = {}
                for (const v of ["a", "e", "i", "o", "u", "y"]) for (const h of needSettings().searchForTest(v)) if (!seen[h.id]) { seen[h.id] = true; all.push(h) }
                needSettings().searchForTest("")
                console.warn("SEARCH index", all.length)
            } else if (step - 11 < all.length) {
                const r = needSettings().resolveHitForTest(all[step - 11])
                if (!r.exact) missing++
                if (!r.focusable) unfocusable++
                console.warn(r.exact ? "RESOLVE" : "MISSING", JSON.stringify(r), JSON.stringify(all[step - 11].label))
                interval = 250
            } else { console.warn("SEARCH done", all.length, "missing", missing, "unfocusable", unfocusable); Qt.quit() }
            step++
        }
    }
    ]
}
