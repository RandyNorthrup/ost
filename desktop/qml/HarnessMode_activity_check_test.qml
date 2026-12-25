// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --activity-check-test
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

    // --activity-check-test with --shots=<dir>: Activity as Teams shows it
    // (TASK-0635): the first 15 items (headline, place, kind; actcheck-feed
    // png), the first item's ··· rows, the Unread and @Mentions filters
    // (Ctrl+Alt+U / M), then the end of the list (older pages read while
    // Teams' 30 days last). Opens nothing, changes nothing. ACTCHECK lines.
    Timer {
        running: Qt.application.arguments.indexOf("--activity-check-test") >= 0 && backend.signedIn && chatBackend.activityJson.length > 2
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const dir = ((Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/shell").slice(8)) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "actcheck-" + n + ".png"))
            const log = (...a) => console.warn("ACTCHECK", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (st === 0) { rail.current = "activity"; return }
            if (st === 1) {
                activityView.shown.slice(0, 15).forEach((it, i) => log(i, it.kind, it.activity_type + "/" + it.activity_subtype, it.title, activityView.th.activityPlace(it.context) + (it.channel ? " > " + it.channel : ""), it.preview || "", it.unread ? "unread" : "read"))
                const first = activityView.shown[0]
                if (first) log("menu", activityView.menuRows(first).map(r => r.separator ? "|" : r.label))
                shot("feed")
            } else if (st === 2) { activityView.chip = "unread"; log("unread", activityView.shown.length) }
            else if (st === 3) { activityView.chip = "mentions"; log("mentions", activityView.shown.length, activityView.shown.slice(0, 5).map(i => i.title)) }
            else if (st === 4) { activityView.chip = ""; log("all", activityView.shown.length, "more", chatBackend.activityMore) }
            else if (st >= 5 && st <= 9) { activityView.scrollToEndForTest(); log("end", st - 4, "items", activityView.items.length, "more", chatBackend.activityMore, "oldest", activityView.items.length ? activityView.items[activityView.items.length - 1].time : "") }
            else { log("done"); Qt.quit() }
        }
    }
    ]
}
