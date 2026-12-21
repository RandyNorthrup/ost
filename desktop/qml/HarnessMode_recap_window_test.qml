// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recap-window-test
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

    // --recap-window-test[=transcript|thumbnail|link|highlights|extras|template]:
    // in "Event group: OST TEST 217 town hall 2", the recap card's transcript
    // chip (or thumbnail) opens Teams' recap window (RECAPWIN lines,
    // recap-window.png of that window); =link copies the recap link (Share >
    // Copy link); =highlights opens Events on the event; =template goes
    // through Custom summary's Create template: the editor, a blank Preview,
    // a suggestion, a Preview of a description, Save and Apply as "OST TEST
    // 240 template" (a bad name first), Rename, Edit, the card's menu, Share
    // (the text copied), then Delete (also of any template left from an
    // earlier run), each logged and shot (recap-template-*.png).
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--recap-window-test")) && backend.signedIn && chatList.chats.some(c => c.name.indexOf(recapChat) >= 0)
        interval: 2000; repeat: true
        // --recap-chat=<name> (~ for spaces): another meeting chat.
        readonly property string recapChat: (Qt.application.arguments.find(a => a.startsWith("--recap-chat=")) || "").slice(13).replace(/~/g, " ") || "OST TEST 217 town hall 2"
        property string chosen: ""
        property int step: 0
        property int waited: 0
        property string tplId: ""
        readonly property string tplName: "OST TEST 240 template"
        readonly property string tplText: "OST TEST 240: list the decisions made, then the action items with their owners and due dates."
        readonly property string tplText2: "OST TEST 240 edited: a short overview, then the decisions made, then the action items with owners."
        onTriggered: {
            const log = (...a) => console.warn("RECAPWIN", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const mode = (Qt.application.arguments.find(a => a.startsWith("--recap-window-test")) || "").split("=")[1] || "transcript"
            const ended = () => (conversation.messages || []).find(m => m.recap && ((m.recap.recordings || []).length || m.recap.transcript))
            switch (step) {
            case 0: { const ch = chatList.chats.find(x => x.name.indexOf(recapChat) >= 0); chosen = ch.id; log("chat", ch.name, ch.id); chatBackend.selectChat(ch.id, ch.name); break }
            case 3: {
                // The chat's own messages (not the one open before).
                const m = chatBackend.currentChatId === chosen ? ended() : null
                if (!m && waited++ < 15) return
                waited = 0
                if (!m) { log("no recap card"); Qt.quit(); return }
                log("card", { subject: m.recap.subject, recordings: (m.recap.recordings || []).length, transcript: m.recap.transcript, call: m.call_id })
                if (mode === "link") { conversation.recapShareForTest().copyLink(conversation.recapRef(m, m.recap)); step = 20; return }
                if (mode === "highlights") { conversation.openEventHighlights(m.recap.subject, new Date(m.recap.start).getTime()); step = 30; return }
                conversation.openRecap(m, m.recap, mode === "transcript" ? "transcript" : "")
                break
            }
            case 4: {
                const w = conversation.lastRecapWindow
                if (w && JSON.parse(w.stateForTest()).loading && waited++ < 30) return
                waited = 0
                log("window", w ? JSON.parse(w.stateForTest()) : null)
                break
            }
            case 8: {
                const w = conversation.lastRecapWindow
                if (w) w.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-recap-window.png")); log("shot") })
                break
            }
            case 10:
                if (conversation.lastRecapWindow) log("band", JSON.parse(conversation.lastRecapWindow.bandForTest()))
                if (mode === "template") { step = 40; return }
                if (mode === "audio") { step = 80; return }
                if (mode === "notes") { step = 90; return }
                if (mode === "ainotes") { step = 100; return }
                if (mode === "attendance") { step = 110; return }
                if (mode !== "extras") { if (conversation.lastRecapWindow) conversation.lastRecapWindow.close(); Qt.quit(); return }
                break
            // =extras: the recap window's extras (Clipchamp, Copilot,
            // Manage, Custom summary, Mentions, Notes), each logged and shot.
            case 11: case 13: case 16: case 18: case 21: {
                const w = conversation.lastRecapWindow
                if (!w) { Qt.quit(); return }
                const n = { 11: "mentions", 13: "custom", 16: "summary", 18: "manage", 21: "copilot" }[step]
                log(n, w.extrasForTest())
                w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recap-" + n + ".png")))
                if (step === 21) { w.close(); Qt.quit(); return }
                break
            }
            // =attendance (TASK-0261): the window's Attendance, from a chat's
            // recap card, opens the meeting chat in a window of its own on
            // its report (the main window stays where it was); then both
            // close.
            case 110: {
                const w = conversation.lastRecapWindow
                if (!w) { log("no window"); Qt.quit(); return }
                log("attendance listed", w.hasAttendance, "main before", rail.current, chatBackend.currentChatId, conversation.tab)
                w.openAttendance()
                break
            }
            case 113: case 114: {
                const w = conversation.lastRecapWindow
                const thread = w ? (w.recap.thread_id || chatBackend.currentChatId) : ""
                const pop = window.chatWindows[thread]
                if (step === 113) {
                    log("attendance", "main:", rail.current, chatBackend.currentChatId, conversation.tab, "window:", pop ? JSON.parse(pop.stateForTest()) : "none")
                    if (pop) pop.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recap-attendance.png")))
                } else {
                    if (pop) pop.close()
                    if (w) w.close()
                    log("attendance closed"); Qt.quit(); return
                }
                break
            }
            case 9: if (mode === "extras" && conversation.lastRecapWindow) conversation.lastRecapWindow.pillForTest("Mentions"); break
            case 12: if (conversation.lastRecapWindow) conversation.lastRecapWindow.pillForTest("CustomSummary"); break
            case 14: if (conversation.lastRecapWindow) conversation.lastRecapWindow.summarizeForTest("SpeakersBasedRecap"); break
            case 17: if (conversation.lastRecapWindow) conversation.lastRecapWindow.manageForTest(); break
            case 19: if (conversation.lastRecapWindow) conversation.lastRecapWindow.copilotForTest(); break
            case 22: Qt.quit(); return
            // =template.
            case 40: case 41: case 42: case 43: case 44: case 45: case 46: case 47: case 48: case 49:
            case 50: case 51: case 52: case 53: case 54: case 55: case 56: case 57: case 58: case 59:
            case 60: case 61: case 62: case 63: case 64: case 65: case 66: case 67: case 68: case 69:
            case 70: case 71: case 72: case 73: case 74: case 75: case 76: case 77: case 78: case 79: {
                const w = conversation.lastRecapWindow
                if (!w) { log("no window"); Qt.quit(); return }
                const st = () => JSON.parse(w.templatesForTest())
                const ed = w.templateEditorForTest()
                const shot = n => w.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-recap-template-" + n + ".png")); log("shot", n) })
                const mine = () => (st().templates || []).filter(x => String(x.name).indexOf(tplName) === 0)
                // Wait (2 s a tick) for `ok`, at most `n` ticks.
                const until = (ok, n) => { if (ok()) { waited = 0; return true } if (waited++ < n) return false; waited = 0; log("timed out at", step); step = 78; return false }
                switch (step) {
                case 40: w.pillForTest("CustomSummary"); break
                case 41: if (!until(() => st().templates !== null, 15)) return; log("templates", st()); shot("cards"); break
                // Templates left from an earlier run go first.
                case 42: { const old = mine(); if (old.length) log("leftover", old); for (const t of old) w.templateActionForTest("delete", t.id); break }
                case 43: if (!until(() => mine().length === 0, 15)) return; ed.openNew(st().templates); break
                case 44: log("editor", ed.stateForTest()); shot("editor"); break
                case 45: ed.preview(); log("blank preview", ed.stateForTest().error); shot("blank"); break
                case 46: ed.suggestionForTest(1); log("suggestion", ed.stateForTest().text); shot("suggestion"); break
                case 47: ed.typeForTest(tplText); ed.preview(); log("preview", ed.stateForTest().preview); break
                case 48: if (!until(() => ed.stateForTest().preview !== "generating", 45)) return; log("previewed", ed.stateForTest()); shot("preview"); break
                case 49: ed.saveAndApply(); break
                case 50: { const nd = ed.nameDialogForTest(); log("name dialog", nd.stateForTest()); nd.typeForTest("OST:240"); log("bad name", nd.stateForTest().error); shot("name-bad"); break }
                case 51: { const nd = ed.nameDialogForTest(); nd.typeForTest(tplName); log("name", nd.stateForTest()); shot("name"); break }
                case 52: ed.nameDialogForTest().save(); break
                case 53: if (!until(() => !ed.stateForTest().opened && mine().length > 0, 20)) return; tplId = mine()[0].id; log("saved", tplId, st()); break
                case 54: shot("saved"); break
                case 55: w.templateActionForTest("rename", tplId); break
                case 56: { const rd = w.renameDialogForTest(); log("rename dialog", rd.stateForTest()); rd.typeForTest(tplName + " renamed"); shot("rename"); break }
                case 57: w.renameDialogForTest().save(); break
                case 58: if (!until(() => (st().templates || []).some(x => x.id === tplId && x.name === tplName + " renamed"), 15)) return; log("renamed", st().order); break
                case 59: w.templateActionForTest("edit", tplId); break
                case 60: if (!until(() => !ed.stateForTest().loading, 15)) return; log("edit text", ed.stateForTest().text === tplText, ed.stateForTest().edit); shot("edit"); break
                case 61: ed.typeForTest(tplText2); ed.saveAndApply(); break
                case 62: if (!until(() => !ed.stateForTest().opened, 15)) return; log("edited", st().key === tplId, st()); break
                case 63: log("menu", w.templateMenuForTest(tplId)); break
                case 64: shot("menu"); break
                case 65: w.closeTemplateMenuForTest(); w.templateActionForTest("share", tplId); break
                case 66: if (!until(() => st().shared !== "", 15)) return; log("shared", st().shared === tplText2); shot("shared"); break
                case 67: w.templateActionForTest("delete", tplId); break
                case 68: if (!until(() => !(st().templates || []).some(x => x.id === tplId), 15)) return; log("deleted", st()); tplId = ""; shot("deleted"); break
                case 69: w.close(); Qt.quit(); return
                // Timed out: the test template is deleted all the same.
                case 78: { const t = tplId || (mine()[0] || {}).id; if (t) { log("cleanup", t); w.templateActionForTest("delete", t) } break }
                case 79: log("end", st()); w.close(); Qt.quit(); return
                default: break
                }
                break
            }
            // =audio: Audio recap pressed; the mini player while it's made,
            // then what came of it (recap-audio-*.png of the player).
            case 80: case 81: case 82: case 83: case 84: {
                const w = conversation.lastRecapWindow
                if (!w) { Qt.quit(); return }
                const shotPlayer = n => { var p = w.audioPlayerForTest(); if (p) p.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-recap-audio-" + n + ".png")); log("shot", n) }) }
                if (step === 80) { log("audio pressed", w.audioForTest()); break }
                if (step === 81) { log("audio", w.audioStateForTest()); shotPlayer("generating"); break }
                if (step === 82) { const st = w.audioStateForTest(); if (st.indexOf("generating") >= 0 && waited++ < 150) return; waited = 0; log("audio done", st); break }
                if (step === 83) { shotPlayer("done"); w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recap-audio-window.png"))); break }
                const p = w.audioPlayerForTest(); if (p) p.close(); w.close(); Qt.quit(); return
            }
            // =notes: Notes ▸ Add notes as a person would; the notes made (or
            // given) by Teams' meeting-notes service, then the Loop page.
            case 90: case 91: case 92: case 93: case 94: case 95: case 96: case 97: case 98: case 99: {
                const w = conversation.lastRecapWindow
                if (!w) { Qt.quit(); return }
                const ex = () => JSON.parse(w.extrasForTest())
                if (step === 90) { w.pillForTest("Notes"); break }
                if (step === 91) { log("notes before", ex().notes); w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recap-notes-before.png"))); break }
                if (step === 92) { w.addNotesForTest(); break }
                if (step === 93) { if (ex().notes === "making" && waited++ < 30) return; waited = 0; log("notes", ex().notes); break }
                if (step === 98) { w.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-recap-notes.png")); log("shot notes") }); break }
                if (step === 99) { w.close(); Qt.quit(); return }
                break
            }
            // =ainotes: AI summary's notes and tasks (recap-ainotes.png),
            // Expand all (recap-ainotes-open.png), Copy all, then Notes with
            // its Loop header row (recap-ainotes-notes.png).
            case 100: case 101: case 102: case 103: case 104: case 105: case 106: case 107: case 108: case 109: {
                const w = conversation.lastRecapWindow
                if (!w) { Qt.quit(); return }
                const shot = n => w.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-recap-" + n + ".png")); log("shot", n) })
                if (step === 100) { w.pillForTest("AINotes"); break }
                if (step === 101) { if (JSON.parse(w.aiNotesForTest()).loaded === false && waited++ < 30) return; waited = 0; log("ainotes", JSON.parse(w.aiNotesForTest())); shot("ainotes"); break }
                if (step === 102) { w.aiExpandAllForTest(); break }
                if (step === 103) { log("ainotes open", JSON.parse(w.aiNotesForTest()).open); shot("ainotes-open"); break }
                if (step === 104) { log("copied", w.aiCopyForTest()); break }
                if (step === 105) { w.pillForTest("Notes"); break }
                if (step === 107) { { const h = w.notesHeaderForTest(); if ((!h.shown || h.icon === "skeleton") && waited++ < 30) return } waited = 0; log("notes header", w.notesHeaderForTest()); break }
                if (step === 108) { shot("ainotes-notes"); break }
                if (step === 109) { w.close(); Qt.quit(); return }
                break
            }
            case 33: {
                const ev = eventsView.item
                log("events", ev ? ev.stateForTest() : "no view")
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-recap-highlights.png")))
                break
            }
            case 35: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
