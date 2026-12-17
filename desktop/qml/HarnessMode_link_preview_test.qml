// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --link-preview-test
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

    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--link-preview-test")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const arg = Qt.application.arguments.find(a => a.startsWith("--link-preview-test="))
            const text = arg ? arg.split("=").slice(1).join("=") : "OST link preview test https://www.rust-lang.org/ "
            const c = conversation.composeForTest()
            const mine = () => (conversation.messages || []).filter(m => m.mine && m.url_preview).pop()
            const removeOnly = Qt.application.arguments.indexOf("--link-preview-remove-only") >= 0
            // --link-preview-privacy: with Optional connected experiences off
            // (set, then restored), no card in compose or on messages.
            if (Qt.application.arguments.indexOf("--link-preview-privacy") >= 0) {
                // (The chat first: a run refused for want of one changes no setting.)
                if (st === 0) { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } settingsBackend.changeSetting("prop", "controllerConnectedServicesEnabled", JSON.stringify("false")); rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
                else if (st === 2) { conversation.focusCompose(); linkTyper.typeText(text) }
                else if (st === 4) { console.warn("LINKPREVIEW privacy-off compose", JSON.stringify(c.urlPreview), "shown", c.previewShown, "send", JSON.stringify(c.previewForSend()), "messages shown", conversation.previewsShown); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/link-privacy.png")) }
                else if (st === 5) { c.clear(); settingsBackend.changeSetting("prop", "controllerConnectedServicesEnabled", JSON.stringify("true")) }
                else if (st === 7) { console.warn("LINKPREVIEW privacy restored", conversation.previewsShown); Qt.quit() }
                return
            }
            if (st === 0) { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
            else if (removeOnly) {
                // Remove the preview from your newest message that has one.
                if (st === 2) { const m = mine(); console.warn("LINKPREVIEW removing", m ? m.id : "none"); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/link-before-remove.png")); if (m) chatBackend.removeUrlPreview(JSON.stringify(m)) }
                else if (st === 5) { const m = mine(); console.warn("LINKPREVIEW after remove", m ? m.id : "gone"); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/link-removed.png")) }
                else if (st > 5) Qt.quit()
            }
            else if (st === 1) { conversation.focusCompose(); linkTyper.typeText(text) }
            else if (st === 3) { console.warn("LINKPREVIEW compose", c.formattedText(), JSON.stringify(c.urlPreview), "shown", c.previewShown, "send", c.previewForSend()); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/link-compose.png")) }
            else if (st === 4 && Qt.application.arguments.indexOf("--link-preview-send") >= 0) conversation.sendCompose()
            else if (st === 7 && Qt.application.arguments.indexOf("--link-preview-send") >= 0) { const m = mine(); console.warn("LINKPREVIEW sent", m ? m.id + " " + JSON.stringify(m.url_preview) : "none"); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/link-sent.png")) }
            else if (st === 8 && Qt.application.arguments.indexOf("--link-preview-remove") >= 0) { const m = mine(); if (m) chatBackend.removeUrlPreview(JSON.stringify(m)) }
            else if (st === 11 && Qt.application.arguments.indexOf("--link-preview-remove") >= 0) { const m = mine(); console.warn("LINKPREVIEW after remove", m ? m.id : "gone"); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/link-removed.png")) }
            else if (st > 12 || (st > 4 && Qt.application.arguments.indexOf("--link-preview-send") < 0)) { c.clear(); Qt.quit() }
        }
    }
    ]
}
