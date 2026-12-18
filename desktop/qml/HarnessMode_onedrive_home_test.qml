// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --onedrive-home-test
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

    // --onedrive-home-test [--shots=<dir>]: OneDrive Home's rows (read
    // only): name, Opened, Owner, Activity, and whether each has Graph ids
    // for its actions; compare with Teams' Home.
    Timer {
        running: Qt.application.arguments.indexOf("--onedrive-home-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const d = needOneDrive().driveData
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("recent") }
            else if (step === 1 && (d.view !== "recent" || !d.items && !d.error) && ++wait < 60) return
            else if (step === 1) {
                console.warn("HOME error", d.error || "")
                for (const i of d.items || [])
                    console.warn("HOME row", [i.title || i.name, i.location, i.modified_text, i.owner, i.activity ? (i.activity.kind + ":" + i.activity.text + " · " + i.activity.time) : "", i.kind, i.vis_type, i.drive_id ? "graph" : "no-graph", i.sp_item ? "sp" : "no-sp"].join(" | "))
                // For you (TASK-0304): the cards and their buttons.
                for (const c of d.for_you || [])
                    console.warn("HOME foryou", [c.title, c.reason, c.time_text, c.icon, c.button, c.summarize ? "summarize" : "", c.thumbnail ? "thumb" : "icon", c.actor_id ? "photo" : ""].join(" | "))
                window.contentItem.grabToImage(r => r.saveToFile(shots + "/onedrive-home.png"))
            }
            // The Recent pills and the filter box (Loop files, then a name).
            else if (step === 2) { needOneDrive().pills = ["Fluid"]; console.warn("HOME pill Loop", needOneDrive().shown.map(i => i.title || i.name).join(" ; ")) }
            else if (step === 3) { window.contentItem.grabToImage(r => r.saveToFile(shots + "/onedrive-home-loop.png")); needOneDrive().pills = [] ; needOneDrive().nameFilter = "OST Test 3" }
            else if (step === 4) { console.warn("HOME filter", needOneDrive().shown.map(i => i.title || i.name).join(" ; ")); window.contentItem.grabToImage(r => r.saveToFile(shots + "/onedrive-home-filter.png")) }
            else if (step === 5) { needOneDrive().nameFilter = ""; Qt.quit() }
            step++
        }
    }
    ]
}
