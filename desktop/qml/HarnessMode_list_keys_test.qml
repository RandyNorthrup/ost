// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --list-keys-test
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

    // --list-keys-test with --shots=<dir>: Teams' list keys in Activity,
    // @mentions and Followed threads: Down opens the next row as you arrive
    // (the focus ring on it); then with "Use Enter or Spacebar to show
    // content" on (synced, put back after) Down only moves and Enter opens.
    // LISTKEYS lines; listkeys-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--list-keys-test") >= 0 && backend.signedIn && settingsBackend.settingsJson.length > 0 && chatBackend.activityJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property bool before: false
        onTriggered: {
            const st = step++
            const dir = ((Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8)) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "listkeys-" + n + ".png"))
            const log = (...a) => console.warn("LISTKEYS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const press = (view, key) => { view.forceActiveFocus(); view.keysForTest().handle({ key: key, modifiers: 0, accepted: false }, view.selectedId !== undefined ? view.selectedId : view.selectedKey) }
            const views = [["activity", activityView, () => { rail.current = "activity" }],
                           ["mentions", mentionsView, () => { rail.current = "chat"; chatList.openMentions() }],
                           ["followed", quickView, () => { rail.current = "chat"; chatList.openQuick("followed") }]]
            // Rounds of 4 steps: the three lists as they are, the setting
            // on, the three lists again, the setting back.
            const round = Math.floor(st / 4), phase = st % 4
            if (st === 0) before = window.enterToShow
            if (round === 3) { if (phase === 0) needSettings().setPropForTest("userPersonalSettings", "messagingSettings.disableAutomaticConvSwitchOnKeyboardNav", !before); return }
            if (round === 7) {
                if (phase === 0) { needSettings().setPropForTest("userPersonalSettings", "messagingSettings.disableAutomaticConvSwitchOnKeyboardNav", before); log("put back", before) }
                else if (phase === 2) { log("back", window.enterToShow); Qt.quit() }
                return
            }
            const [name, view, open] = views[round < 3 ? round : round - 4]
            const sel = () => view.selectedId !== undefined ? view.selectedId : view.selectedKey
            const tag = name + (window.enterToShow ? "-enter" : "-auto")
            if (phase === 0) { open(); log(tag, "open", "enterToShow", window.enterToShow, "rows", view.keysForTest().items.length) }
            else if (phase === 1) { press(view, Qt.Key_Down); press(view, Qt.Key_Down); log(tag, "down x2: focus", view.keysForTest().focusKey, "selected", sel(), "ring", view.keysForTest().keyboardNav, "chat", chatBackend.currentChatName) }
            else if (phase === 2) { shot(tag); press(view, Qt.Key_Return); log(tag, "enter: selected", sel(), "same as focus", sel() === view.keysForTest().focusKey, "chat", chatBackend.currentChatName) }
        }
    }
    ]
}
