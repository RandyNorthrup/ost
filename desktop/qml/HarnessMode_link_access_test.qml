// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --link-access-test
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

    // --link-access-test=<chat> --link-access-url=<file address> (TASK-0639):
    // the address put in that chat's compose box becomes a file card and,
    // when someone in the chat can't open it, Teams' banner with Manage
    // access (LINKACCESS logs; link-access-*.png); Manage access opens the
    // card's Link settings, then everything is cleared (nothing is sent).
    Timer {
        readonly property string chat: (Qt.application.arguments.find(a => a.startsWith("--link-access-test=")) || "").slice("--link-access-test=".length).replace(/~/g, " ")
        readonly property string url: (Qt.application.arguments.find(a => a.startsWith("--link-access-url=")) || "").slice("--link-access-url=".length)
        running: chat.length > 0 && url.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-link-access-" + tag + ".png")))
            const log = (...a) => console.warn("LINKACCESS", ...a)
            const c = conversation.composeForTest()
            if (step === 0) { const ch = chatList.chats.find(x => x.name === chat); log("chat", !!ch); if (!ch) { Qt.quit(); return } rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            else if (step === 2) { c.clear(); c.editor.insert(0, "<a href=\"" + url + "\">" + url + "</a>"); c.focusEditor() }
            else if (step === 5) { log("cards", JSON.stringify(conversation.pendingCloud.map(x => [x.name, !!x.file, x.loading])), "banner", JSON.stringify(c.bannerText), JSON.stringify(c.bannerAction)); cap("banner") }
            else if (step === 6) { if (c.bannerAction) c.bannerActionClicked() }
            else if (step === 8) { cap("manage"); log("link settings", JSON.stringify(conversation.cloudForTest())) }
            else if (step === 9) { conversation.clearAttachments(); c.clear(); c.bannerText = ""; log("cleared", conversation.pendingCloud.length) }
            else if (step === 10) Qt.quit()
            step++
        }
    }
    ]
}
