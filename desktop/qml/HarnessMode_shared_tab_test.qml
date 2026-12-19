// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --shared-tab-test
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

    // --shared-tab-test=<chat> (~ for spaces; TASK-0639): that chat's
    // Shared tab from Teams' service: Recent (SHARED state), Files, Links
    // and Media, a filter, a file's, a link's and a picture's menus, the
    // Upload popover; pictures shared-*.png.
    Timer {
        readonly property string chat: (Qt.application.arguments.find(a => a.startsWith("--shared-tab-test=")) || "").slice("--shared-tab-test=".length).replace(/~/g, " ")
        running: chat.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-shared-" + tag + ".png")))
            const t = () => conversation.sharedTabForTest()
            const log = (...a) => console.warn("SHARED", ...a)
            if (step === 0) { const c = chatList.chats.find(c => c.name === chat); log("chat", !!c); if (!c) { Qt.quit(); return } rail.current = "chat"; chatBackend.selectChat(c.id, c.name) }
            else if (step === 2) conversation.tab = "Shared"
            else if (step === 5) { log("recent", JSON.stringify(t().stateForTest()), JSON.stringify(t().items.map(i => [i.kind, i.name, i.by_name, i.shared]))); cap("recent") }
            else if (step === 6) { t().pill = "files"; }
            else if (step === 7) { log("files", JSON.stringify(t().stateForTest())); cap("files"); t().pill = "links" }
            else if (step === 8) { log("links", JSON.stringify(t().stateForTest())); cap("links"); t().pill = "media" }
            else if (step === 9) { log("media", JSON.stringify(t().stateForTest())); cap("media"); t().pill = "recent"; t().setFilterForTest("rust") }
            else if (step === 10) { log("filter", JSON.stringify(t().stateForTest())); cap("filter"); t().setFilterForTest("") }
            else if (step === 11) { const f = t().items.find(i => i.kind === "file"); log("file menu", f ? JSON.stringify(t().menuForTest(f.name)) : "-"); cap("file-menu") }
            else if (step === 12) { t().closeMenuForTest(); const l = t().items.find(i => i.kind === "link"); log("link menu", l ? JSON.stringify(t().menuForTest(l.name)) : "-"); cap("link-menu") }
            else if (step === 13) { t().closeMenuForTest(); const m = t().items.find(i => i.kind === "media"); log("media menu", m ? JSON.stringify(t().menuForTest(m.name)) : "-") }
            else if (step === 14) { t().closeMenuForTest(); t().openUploadForTest() }
            else if (step === 16) { cap("upload"); t().closeUploadForTest() }
            else if (step === 17) { if (Qt.application.arguments.indexOf("--shared-stay") < 0) Qt.quit() }
            step++
        }
    }
    ]
}
