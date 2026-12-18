// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tags-test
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

    // --tags-test=<team group id> --shots=<dir> [--tags-edit]: Manage team
    // ▸ Tags (tg-list.png, the list logged), a row's menu (tg-menu.png), the
    // first tag (tg-tag.png, its people logged), Edit tag (tg-edit.png),
    // Add people searching "OST" (tg-add.png), Create a copy (tg-copy.png)
    // and Delete (tg-delete.png), all cancelled. With --tags-edit the tag's
    // description is set to "OST tag description" (tg-edited.png, logged)
    // and cleared again; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--tags-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var tag: null
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--tags-test=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const edit = Qt.application.arguments.indexOf("--tags-edit") >= 0
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (step === 0) { window.openManageTeam(id, "tags"); step++; return }
            const v = needManageTeam().tagsForTest(), d = v.dialogForTest()
            if (step === 2) { console.warn("TAGS list", JSON.stringify(v.list)); tag = v.list && v.list.tags[0]; shot("tg-list") }
            else if (step === 3) { const m = v.rowMenuForTest(); m.tag = tag; m.parent = v; m.x = v.width - 200; m.y = 160; m.open() }
            else if (step === 4) shot("tg-menu")
            else if (step === 5) { v.rowMenuForTest().close(); v.show(tag) }
            else if (step === 7) { console.warn("TAGS people", JSON.stringify(v.people)); shot("tg-tag") }
            else if (step === 8) d.startEdit(v.open)
            else if (step === 9) shot("tg-edit")
            else if (step === 10) { d.close(); d.startAdd(v.open, v.people); d.searchForTest("OST") }
            else if (step === 12) { console.warn("TAGS search", JSON.stringify(d.results), d.searched); shot("tg-add") }
            else if (step === 13) { d.close(); d.startCopy(v.open, v.people) }
            else if (step === 14) shot("tg-copy")
            else if (step === 15) { d.close(); d.startDelete(v.open) }
            else if (step === 16) shot("tg-delete")
            else if (step === 17) { d.close(); if (!edit) Qt.quit(); else { d.startEdit(v.open); d.fillForTest(v.open.name, "OST tag description"); d.submit() } }
            else if (step === 20) { console.warn("TAGS edited", JSON.stringify(v.open)); shot("tg-edited") }
            else if (step === 21) { d.startEdit(v.open); d.fillForTest(v.open.name, ""); d.submit() }
            else if (step === 24) { console.warn("TAGS reverted", JSON.stringify(v.open)); Qt.quit() }
            step++
        }
    }
    ]
}
