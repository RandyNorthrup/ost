// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --loop-compose-test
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

    // --loop-compose-test: in the test group chat (or --open-chat=<id>), Teams'
    // Loop components button puts Loop's paragraph in the compose box; once
    // made and linked, a title and a line are typed into it as keys. Then
    // --loop-compose-send sends it with "OST TEST 85 loop from OST" and
    // checks the message shows the component; --loop-compose-discard
    // discards it instead (Discard draft message ▸ Discard: the file goes).
    // Logs LOOPCOMPOSE lines; pictures loop-compose-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--loop-compose-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property string sentText: "OST TEST 85 loop from OST"
        property bool linkDone: false
        property bool switchDone: false
        function ch0() { const c = harness.testGroupChat(); return c ? c.id : "" }
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-loop-compose-" + tag + ".png")))
            const log = (...a) => console.warn("LOOPCOMPOSE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const c = conversation.composeForTest()
            const args = Qt.application.arguments
            const page = () => { var lc = c.loopCardForTest(); return lc ? lc.page : null }
            switch (step) {
            case 0: {
                const open = args.find(a => a.startsWith("--open-chat="))
                const ch = open ? { id: open.slice(12), name: "" } : harness.testGroupChat()
                if (!ch) { harness.stopNoTestChat(); return }
                chatBackend.selectChat(ch.id, ch.name); break
            }
            case 2: log("allowed", c.loopAllowed, "tools", c.toolModel.map(t => t.id)); c.toolClicked("popup-semo", null); break
            case 3: cap("inserted"); break
            case 4: {
                const l = c.loop, p = page()
                if ((!l || !l.url) && !(l && l.error) && waited++ < 40) return
                waited = 0
                log("made", { url: l ? l.url.split("?")[0] : "", description: l ? l.description : "", error: l ? l.error || "" : "nothing", events: p ? p.events : [] })
                cap("made")
                if (!l || !l.url) { Qt.quit(); return }
                break
            }
            // --loop-compose-title: a title first (the file is named after it).
            case 5: if (args.indexOf("--loop-compose-title") >= 0) page().typeTitleForTest("OST TEST 85 titled from OST"); break
            case 7: page().typeForTest("OST TEST 85 loop OST\nLoop body typed in OST"); break
            case 9: { const p = page(); p.textForTest(t => log("typed", t.slice(0, 200))); log("title", c.loop.title); cap("typed"); break }
            case 10: {
                // --loop-compose-link: the description opens Link settings
                // (Teams' three choices); People currently in this chat is
                // applied and the header names it.
                if (args.indexOf("--loop-compose-link") >= 0 && !linkDone) { c.openLoopLinkSettings(); step = 50; return }
                // --loop-compose-switch: leaving the chat drops the draft
                // (Teams keeps no draft with a Loop component in it).
                if (args.indexOf("--loop-compose-switch") >= 0 && !switchDone) {
                    const here = (harness.testGroupChat() || {}).id
                    const other = chatList.chats.find(x => x.id !== here && harness.testOnlyChat(x) && !x.id.startsWith("48:"))
                    // (None: stop here rather than fail at this step on every tick.)
                    if (!other) { console.warn("HARNESS stopped: no second chat of OST test accounts only"); Qt.quit(); return }
                    chatBackend.selectChat(other.id, other.name); step = 60; return
                }
                if (args.indexOf("--loop-compose-discard") >= 0) { c.loopDiscardDialogForTest().open(); break }
                if (args.indexOf("--loop-compose-send") < 0) { log("left in the box (not sent)"); Qt.quit(); return }
                conversation.setComposeText(sentText); break
            }
            case 11: {
                if (args.indexOf("--loop-compose-discard") >= 0) { cap("discard-dialog"); c.loopDiscardDialogForTest().confirmed(); c.loopDiscardDialogForTest().close(); break }
                log("check", c.preSendCheck() || "fine"); conversation.sendForTest(); break
            }
            case 13: if (args.indexOf("--loop-compose-discard") >= 0) { log("discarded; box", !!c.loop); cap("discarded"); Qt.quit(); return } break
            case 18: {
                const m = (conversation.messages || []).filter(x => (x.cards || []).some(k => k.content_type === "application/vnd.microsoft.card.fluidEmbedCard")).pop()
                log("sent", m ? { id: m.id, html: String(m.html || "").slice(0, 300), card: m.cards[0].content } : null)
                conversation.jumpToNewest(); break
            }
            case 26: cap("sent"); Qt.quit(); return
            case 50: {
                const d = conversation.cloudAttachForTest().linkDialogForTest()
                if (!d.opened) { if (waited++ < 10) return; log("link settings didn't open"); Qt.quit(); return }
                waited = 0
                cap("link-settings"); log("link dialog", { file: d.fileName, hidden: d.hiddenScopes })
                d.pendScope = 4; d.linkChosen(4, true, "", ""); d.close()
                step = 52; return
            }
            case 52: {
                if (c.loop.linking && waited++ < 30) return
                waited = 0
                log("relinked", { description: c.loop.description, url: c.loop.url.split("?")[0], share: c.loop.shareId || "" })
                cap("relinked"); linkDone = true; step = 10; return
            }
            case 60: { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } chatBackend.selectChat(ch.id, ch.name); step = 61; return }
            case 61: case 62: step++; return
            case 63: log("after switch", { loop: !!c.loop, draft: chatBackend.draftJson(ch0()) || "none" }); cap("switched"); switchDone = true; Qt.quit(); return
            }
            step++
        }
    }
    ]
}
