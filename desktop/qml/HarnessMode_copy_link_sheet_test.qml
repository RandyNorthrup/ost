// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --copy-link-sheet-test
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

    // --copy-link-sheet-test (TASK-0644): Copy link's sheet as Teams shows
    // it in each place, as OST Test 2 (its OneDrive's Team budget.xlsx, also
    // sent to its own notes chat, 48:notes): from My files, "Link created"
    // in the file browser's colours, its Settings and Back; from the notes
    // chat's file card, "Link copied", Settings ▸ People you choose with no
    // one (the error), typed and picked people (--sheet-people=A,B, default
    // OST Test 3,OST Test 1,OST Test Room), Apply (the pictures), the
    // pictures' Manage Access and Back. COPYSHEET lines; pictures
    // copy-sheet-*.png in --shots.
    Timer {
        running: Qt.application.arguments.indexOf("--copy-link-sheet-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property int wait: 0
        property var fa: null
        property var people: []
        property bool shotSuggest: false
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = t => window.contentItem.grabToImage(r => r.saveToFile(shots + "/copy-sheet-" + t + ".png"))
            const log = (t, x) => console.warn("COPYSHEET", t, JSON.stringify(x === undefined ? fa.copyLinkStateForTest() : x))
            // Waits (this step again next time) until ok, 30 s at most.
            const until = ok => { if (ok || wait++ > 20) { wait = 0; return true } return false }
            const s = step
            if (s === 0) { people = (Qt.application.arguments.find(a => a.startsWith("--sheet-people=")) || "--sheet-people=OST Test 3,OST Test 1,OST Test Room").slice(15).split(","); rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (s === 1) {
                const it = (needOneDrive().driveData.items || []).find(i => i.name === "Team budget.xlsx")
                if (!until(!!it)) return
                if (!it) { console.warn("COPYSHEET no Team budget.xlsx"); Qt.quit(); return }
                fa = needOneDrive().fileActions; fa.actForTest(it, "Copy link")
            }
            else if (s === 2) { if (!until(fa.copyLinkStateForTest().open)) return; log("files created"); cap("files-created") }
            else if (s === 3) { fa.copyLinkSettingsForTest() }
            else if (s === 4) { log("files settings"); cap("files-settings") }
            else if (s === 5) { fa.copyLinkSheetForTest("back") }
            else if (s === 6) { log("files back"); cap("files-back"); fa.closeCopyLinkForTest() }
            else if (s === 7) { rail.current = "chat"; chatBackend.selectChat("48:notes", "") }
            else if (s === 8) {
                const m = conversation.messages.filter(m => (m.files || []).some(f => f.name === "Team budget.xlsx")).pop()
                if (!until(!!m)) return
                if (!m) { console.warn("COPYSHEET no card"); Qt.quit(); return }
                fa = conversation.cardActionsForTest()
                conversation.fileCardActForTest(m.files.find(f => f.name === "Team budget.xlsx"), "Copy link")
            }
            else if (s === 9) { if (!until(fa.copyLinkStateForTest().open)) return; log("card copied"); cap("card-copied") }
            else if (s === 10) fa.copyLinkSettingsForTest()
            else if (s === 11) { fa.copyLinkSheetForTest("scope", 2); cap("card-settings") }
            else if (s === 12) cap("card-choose")
            else if (s === 13) fa.copyLinkSheetForTest("apply")
            else if (s === 14) { log("card no one"); cap("card-error") }
            else if (s >= 15 && s < 15 + 2 * people.length) {
                const p = people[Math.floor((s - 15) / 2)]
                if ((s - 15) % 2 === 0) { fa.copyLinkSheetForTest("type", p); return void step++ }
                const found = fa.copyLinkSheetForTest("suggest")
                if (!until(found.indexOf(p) >= 0)) return
                // The first suggestions' picture, then the pick a tick later.
                if (p === people[0] && !shotSuggest) { shotSuggest = true; cap("card-suggest"); return }
                log("suggested " + p, found); fa.copyLinkSheetForTest("pick", p)
            }
            else if (s === 15 + 2 * people.length) { log("card picked"); cap("card-picked") }
            else if (s === 16 + 2 * people.length) fa.copyLinkSheetForTest("apply")
            else if (s === 17 + 2 * people.length) { const st = fa.copyLinkStateForTest(); if (!until(st.open && st.people.length === people.length)) return }
            // (A tick for the pictures to load and draw.)
            else if (s === 19 + 2 * people.length) { log("card people"); cap("card-people") }
            else if (s === 20 + 2 * people.length) fa.copyLinkFacepileForTest()
            else if (s === 22 + 2 * people.length) { log("card manage"); cap("card-manage") }
            else if (s === 23 + 2 * people.length) fa.copyLinkSheetForTest("back")
            else if (s === 24 + 2 * people.length) { log("card back"); cap("card-back") }
            // Manage Access from the pictures, then Grant Access: the share
            // form's own flow, out of the sheet's (Back stays in the dialog).
            else if (s === 25 + 2 * people.length) fa.copyLinkFacepileForTest()
            else if (s === 27 + 2 * people.length) { fa.copyLinkSheetForTest("grant"); log("card grant") }
            else if (s === 28 + 2 * people.length) { fa.copyLinkSheetForTest("close"); fa.closeCopyLinkForTest() }
            else if (s === 29 + 2 * people.length) Qt.quit()
            step++
        }
    }
    ]
}
