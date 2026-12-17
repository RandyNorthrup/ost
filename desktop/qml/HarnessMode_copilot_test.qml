// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --copilot-test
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

    // --copilot-test: Write with Copilot in the test group chat (or, with
    // --copilot-channel, OST Test Team > OST test channel 2): the button,
    // the popover with an empty box, a harmless test draft, Rewrite (its
    // loading and answer), Proofread, Adjust ▸ Concise and the menu, Custom
    // ("add a cheerful good morning"), Previous, then Replace; the box is
    // cleared at the end and nothing is sent. Logs COPILOT lines; pictures
    // copilot-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--copilot-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 1500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-copilot-" + tag + ".png")))
            const log = (...a) => console.warn("COPILOT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const chan = Qt.application.arguments.indexOf("--copilot-channel") >= 0
            const box = conversation.composeForTest()
            const pop = box ? box.copilotForTest() : null
            const settle = () => { var st = pop.stateForTest(); if (st.busy && waited++ < 40) return false; waited = 0; return true }
            switch (step) {
            case 0:
                if (chan) {
                    const team = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).find(t => t.name === "OST Test Team")
                    const ch = team ? team.channels.find(c => c.name === "OST test channel 2") : null
                    if (!ch) return
                    chatBackend.selectChat(ch.id, ch.name)
                } else { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name) }
                break
            case 2: log("state", chatBackend.composeCopilotJson, "button", box.toolModel.map(t => t.id)); box.clearForTest(); box.openCopilot(null); break
            case 3: log("empty", pop.stateForTest()); cap("empty"); pop.close(); break
            case 4: conversation.setComposeText("hey team can we meet tmrw at 10 to go over the test plan thx"); break
            case 5: box.openCopilot(null); break
            case 6: log("ready", pop.stateForTest()); cap("ready"); pop.actForTest("rewrite"); break
            case 7: cap("loading"); log("loading", pop.stateForTest()); break
            case 8: if (!settle()) return; log("rewrite", pop.stateForTest().answers); cap("rewrite"); pop.actForTest("proofread"); break
            case 9: if (!settle()) return; log("proofread", pop.stateForTest().answers.slice(-1)); cap("proofread"); pop.actForTest("concise"); break
            case 10: if (!settle()) return; log("concise", pop.stateForTest().answers.slice(-1)); pop.actForTest("menu"); break
            case 11: cap("menu"); pop.actForTest("custom", "add a cheerful good morning"); break
            case 12: if (!settle()) return; log("custom", pop.stateForTest()); cap("custom"); pop.actForTest("prev"); break
            case 13: log("prev", pop.stateForTest().index); cap("prev"); pop.actForTest("replace"); break
            case 14: log("replaced", box.plainText(), "open", pop.opened); cap("replaced"); break
            case 15: box.clearForTest(); conversation.setComposeText(""); break
            case 16: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
