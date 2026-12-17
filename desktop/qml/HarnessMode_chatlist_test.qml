// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chatlist-test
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

    // --chatlist-test: the list with the server's sections; each pill (and
    // More filters); a chat's menu and Move to section ▸; then, on
    // ost-test1's own sections only: the test group chat into a new section
    // "OST test section", rename it, remove it; Hide and Unhide the test group chat.
    Timer {
        running: Qt.application.arguments.indexOf("--chatlist-test") >= 0 && backend.signedIn && chatList.chats.length > 1 && chatBackend.foldersJson.length > 2
        interval: 2500
        property int step: 0
        repeat: true
        onTriggered: {
            const grab = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cl-" + n + ".png")))
            const g = harness.testGroupChatId()
            const log = n => console.warn("CHATLIST", step, n, JSON.stringify(chatList.sections.map(s => s.folder.title + ":" + s.rows.length)), "pills", JSON.stringify(chatList.pillRows.first.map(p => p.key)), "/", JSON.stringify(chatList.pillRows.second.map(p => p.key)))
            const folders = () => JSON.parse(chatBackend.foldersJson).folders
            const test = () => folders().find(f => (f.kind === "UserCreated" || f.kind === "UserDefined") && (f.title === "OST test section" || f.title === "OST renamed section"))
            const plan = {
                // Clean up test sections a failed run left (ost-test1's own).
                0: () => { rail.current = "chat"; for (var f of folders()) if ((f.kind === "UserCreated" || f.kind === "UserDefined") && /^(OST (test|renamed) section|UserCreated)$/.test(f.title)) chatBackend.folderAction("delete", JSON.stringify({ id: f.id })) },
                1: () => { log("start"); grab("list") },
                2: () => { chatList.setChip("unread"); log("unread") }, 3: () => grab("unread"),
                4: () => { chatList.setChip("unread"); chatList.setChip("channels"); log("channels") }, 5: () => grab("channels"),
                6: () => { chatList.setChip("chats"); log("chats") }, 7: () => { chatList.moreFiltersOpen = true; grab("chats-more") },
                8: () => { chatList.setChip("meetings"); log("meetings") }, 9: () => grab("meetings"),
                10: () => { chatList.clearFilters(); chatList.moreFiltersOpen = false },
                11: () => chatList.openRowMenuForTest(g), 12: () => grab("menu"), 13: () => chatList.closeRowMenuForTest(),
                14: () => { if (!test()) chatBackend.folderAction("create", JSON.stringify({ name: "OST test section", item: g, from: "" })) },
                18: () => { log("created"); console.warn("CHATLIST section", JSON.stringify(test())); grab("section") },
                19: () => { var t = test(); if (t) chatBackend.folderAction("rename", JSON.stringify({ id: t.id, name: "OST renamed section" })) },
                22: () => { log("renamed"); console.warn("CHATLIST renamed", JSON.stringify(test())); grab("renamed") },
                23: () => { var t = test(); if (t) chatBackend.folderAction("collapse", JSON.stringify({ id: t.id })) },
                25: () => { console.warn("CHATLIST collapsed", JSON.stringify(test())); var t = test(); if (t) chatBackend.folderAction("delete", JSON.stringify({ id: t.id })) },
                28: () => { log("removed"); console.warn("CHATLIST gone", !test()) },
                29: () => chatBackend.setChatHidden(g, true), 32: () => { log("hidden"); grab("hidden"); console.warn("CHATLIST hidden", JSON.stringify(chatList.chats.find(c => c.id === g))) },
                33: () => chatBackend.setChatHidden(g, false), 36: () => { log("unhidden"); console.warn("CHATLIST unhidden", JSON.stringify(chatList.chats.find(c => c.id === g))) },
                37: () => Qt.quit()
            }
            if (plan[step]) plan[step]()
            step++
        }
    }
    ]
}
