// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --attach-link-test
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

    // --attach-link-test: in the test group chat, a suggested file (the Attach
    // popover's first) into the compose box, its card's Link settings
    // ("People currently in this chat", applied: the link is made), then,
    // with --attach-link-send, sent as "OST TEST 173 link settings from
    // OST". Logs ATTACHLINK lines; pictures attach-link-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--attach-link-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-attach-link-" + tag + ".png")))
            const log = (...a) => console.warn("ATTACHLINK", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const m = conversation.attachMenuForTest(), ca = conversation.cloudAttachForTest()
            switch (step) {
            case 0: { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name); break }
            case 2: conversation.attachFile(); break
            case 4: { const st = m.stateForTest(); if (st.loading && waited++ < 10) return; waited = 0; log("menu", st); cap("menu"); break }
            case 5: { const h = m.hits[0]; log("pick", h || null); if (!h) { Qt.quit(); return } m.close(); m.picked(h); break }
            case 6: { const st = ca.stateForTest(); if (st.some(c => c.loading) && waited++ < 20) return; waited = 0; log("card", st); cap("card"); break }
            case 7: ca.openLink(ca.pending[0].key); break
            case 9: { const d = ca.linkDialogForTest(); log("dialog", d.view, d.chatMode); cap("dialog"); d.pendScope = 4; d.pendEdit = true; break }
            case 10: { const d = ca.linkDialogForTest(); cap("dialog-chat"); d.linkChosen(4, true, "", ""); d.close(); break }
            case 11: { const st = ca.stateForTest(); if (st.some(c => c.linking) && waited++ < 20) return; waited = 0; log("linked", st); cap("linked"); break }
            case 12: if (Qt.application.arguments.indexOf("--attach-link-send") < 0) { ca.clear(); Qt.quit(); return } conversation.setComposeText("OST TEST 173 link settings from OST"); break
            case 13: conversation.sendForTest(); break
            case 17: log("sent; status", backend.statusText); cap("sent"); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
