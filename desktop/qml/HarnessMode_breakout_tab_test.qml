// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --breakout-tab-test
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

    // --breakout-tab-test with --open-chat=<meeting chat id> --shots=<dir>
    // (TASK-0199): the meeting chat's Breakout Rooms tab as its organizer:
    // makes 2 rooms when there are none, then captures the cards, a
    // card's menu, Breakout rooms settings, Remove rooms?, the CSV
    // overwrite question and (with chat members) Assign participants'
    // first step and table; with --breakout-tab-assign everyone is
    // assigned automatically and the cards captured again. BRTAB lines with the
    // tab's state; pictures breakout-tab-*.png. Removes the rooms it made
    // (all of them with --breakout-tab-clean) and quits.
    Timer {
        running: Qt.application.arguments.indexOf("--breakout-tab-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property bool made: false
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const has = k => Qt.application.arguments.indexOf(k) >= 0
            const id = arg("--open-chat")
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "breakout-tab-" + n + ".png"))
            if (chatBackend.currentChatId !== id) { chatBackend.selectChat(id, (chatList.chats.find(c => c.id === id) || { name: "OST breakout tab test" }).name); return }
            const tab = conversation.breakoutTabForTest()
            const st = () => tab ? JSON.stringify({ rooms: tab.rooms.map(r => ({ name: r.name, n: (r.participants || []).length, options: !!r.options_url })), people: tab.people.map(p => p.name), busy: tab.busy, error: tab.state_ ? tab.state_.error : null, settings: tab.state_ ? tab.state_.settings : null }) : "no tab"
            // No tab (the meeting isn't known, or we don't organize it).
            if (step >= 6 && !tab) { console.warn("BRTAB end", "no tab", JSON.stringify(conversation.tabNames)); Qt.quit(); return }
            if (step === 1) { console.warn("BRTAB tabs", JSON.stringify(conversation.tabNames)); conversation.tab = "Breakout Rooms" }
            else if (step === 4) { console.warn("BRTAB open", st()); shot("open"); if (tab && !tab.rooms.length) { made = true; tab.act("create", { rooms: [{ name: "Room 1", participants: [] }, { name: "Room 2", participants: [] }] }) } }
            else if (step === 7) { console.warn("BRTAB rooms", st()); shot("rooms") }
            else if (step === 8) tab.roomMenuForTest(0)
            else if (step === 9) shot("menu")
            else if (step === 10) { tab.closeAllForTest(); tab.settingsForTest() }
            else if (step === 11) shot("settings")
            else if (step === 12) { tab.closeAllForTest(); tab.removeForTest() }
            else if (step === 13) shot("remove")
            else if (step === 14) { tab.closeAllForTest(); tab.importForTest() }
            else if (step === 15) shot("csv")
            else if (step === 16) { tab.closeAllForTest(); if (tab.people.length) tab.assignTypeForTest() }
            else if (step === 17) { if (tab.people.length) shot("assign-type") }
            else if (step === 18) { tab.closeAllForTest(); if (tab.people.length) tab.assignForTest() }
            else if (step === 19) { if (tab.people.length) shot("assign"); tab.closeAllForTest() }
            else if (step === 20 && has("--breakout-tab-assign") && tab.people.length && tab.rooms.length) tab.assignAutomatically()
            else if (step === 23) { console.warn("BRTAB after", st()); shot("after") }
            else if (step === 24 && (made || has("--breakout-tab-clean"))) tab.act("delete_all", {})
            else if (step === 27) { console.warn("BRTAB end", st()); shot("end") }
            else if (step === 28) Qt.quit()
            step++
        }
    }
    ]
}
