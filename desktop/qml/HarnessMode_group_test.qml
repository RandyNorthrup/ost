// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --group-test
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

    // --group-test: pick OST Test 2 in New chat, name the group, send a first
    // message; capture the form and the new group chat.
    Timer {
        running: Qt.application.arguments.indexOf("--group-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { window.composing = true; chatBackend.searchPeople("OST Test 2"); step = 1; return }
            const people = chatBackend.peopleJson ? JSON.parse(chatBackend.peopleJson) : []
            if (step === 1 && people.length > 0) {
                const p = people.find(p => (p.mail || "").toLowerCase() === "ost-test2@scnetsolutions.com") || people[0]
                needNewChat().pick(p)
                needNewChat().naming = true
                needNewChat().nameText = "OST group test 27 (test accounts)"
                needNewChat().setMessage("OST test 27: group chat started from OST")
                step = 2
                return
            }
            if (step === 2) {
                window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-form.png")); needNewChat().submit() })
                step = 3
                return
            }
            if (step === 3 && chatBackend.currentChatId.indexOf("@thread") >= 0 && chatBackend.messagesJson.indexOf("OST test 27") >= 0) {
                console.warn("GROUP", chatBackend.currentChatId.length > 0, chatBackend.currentChatName)
                window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath); Qt.quit() })
                stop()
            }
        }
    }
    ]
}
