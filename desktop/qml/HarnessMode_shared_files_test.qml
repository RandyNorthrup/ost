// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --shared-files-test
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

    // --shared-files-test [--shots=<dir>]: read only. OneDrive's Shared
    // rows (name, place, Date shared, Shared by, Activity, Graph ids),
    // Browse files by People (each person's row files and page), then the
    // cloud file picker's Shared with you and People; compare with Teams.
    // Logs SHARED lines.
    Timer {
        running: Qt.application.arguments.indexOf("--shared-files-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/shared-" + tag + ".png"))
            const d = needOneDrive().driveData
            const row = i => [i.title || i.name, i.location, i.modified_text, i.modified_by, i.activity ? (i.activity.kind + ":" + i.activity.text + " · " + i.activity.time) : "", i.drive_id ? "graph" : "no-graph"].join(" | ")
            const loaded = v => d.view === v && (d.items || d.people || d.error)
            const p = conversation.cloudPickerForTest()
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("shared") }
            else if (step === 1 && !loaded("shared") && ++wait < 60) return
            else if (step === 1) {
                wait = 0
                console.warn("SHARED error", d.error || "")
                for (const i of d.items || []) console.warn("SHARED row", row(i), i.hidden ? "| hidden" : "")
                cap("withyou")
            }
            // (Each picture is taken a tick before the view changes:
            // grabToImage is asynchronous.)
            // The pills (TASK-0320): Videos from More, then By you.
            else if (step === 2 && !Qt.application.arguments.includes("--shared-tabs")) { step = 30; return }
            else if (step === 2) { needOneDrive().pills = ["Video"]; console.warn("SHARED pill Videos", needOneDrive().shown.map(i => i.title || i.name).join(" ; ")) }
            else if (step === 3) { cap("videos"); needOneDrive().pills = [] }
            else if (step === 4) needOneDrive().showSharedTab("by")
            else if (step === 5 && !loaded("shared_by_you") && ++wait < 90) return
            else if (step === 5) {
                wait = 0
                console.warn("SHARED byyou error", d.error || "", "count", (d.items || []).length)
                for (const i of d.items || []) console.warn("SHARED byyou", [i.title || i.name, i.location, i.modified_by, i.drive_id ? "graph" : "no-graph"].join(" | "))
                cap("byyou")
            }
            else if (step === 6) { step = 30; return }
            else if (step === 30) needOneDrive().open("people")
            else if (step === 31 && !loaded("people") && ++wait < 60) return
            else if (step === 31) {
                wait = 0
                console.warn("SHARED people error", d.error || "")
                for (const x of d.people || []) {
                    console.warn("SHARED person", x.name, "|", (x.files || []).map(f => (f.title || f.name) + " · " + String(f.modified_text || "").replace(/ at .*$/, "")).join(" ; "))
                    for (const i of x.items || []) console.warn("SHARED page", x.name, "|", row(i))
                }
                cap("people")
            }
            else if (step === 32) { if ((d.people || []).length) { needOneDrive().personId = d.people[0].id; needOneDrive().person = d.people[0].name } }
            else if (step === 33) cap("person")
            else if (step === 34) { p.entry = "home"; p.open() }
            else if (step === 36) p.openForTest("shared")
            else if (step === 37 && p.loading && ++wait < 60) return
            else if (step === 37) {
                wait = 0
                for (const i of p.rows) console.warn("SHARED picker row", row(i))
                cap("picker-shared")
            }
            else if (step === 38) p.openForTest("people")
            else if (step === 39 && p.loading && ++wait < 60) return
            else if (step === 39) {
                for (const x of p.people) console.warn("SHARED picker person", x.name, "|", (x.items || []).map(f => (f.title || f.name) + " · " + String(f.modified_text || "").replace(/ at .*$/, "")).join(" ; "))
                cap("picker-people")
            }
            else if (step === 40) { p.close(); Qt.quit() }
            step++
        }
    }
    ]
}
