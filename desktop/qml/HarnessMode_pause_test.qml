// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --pause-test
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

    // --pause-test --shots=<dir>: Pause notifications: the flyout and its
    // menu (pz-menu), 10 minutes (paused; pz-paused with the banner, and
    // the edit menu pz-edit), Custom's dialog (pz-custom) and its calendar
    // (pz-calendar), cancelled; then Resume (pz-resumed). Logs what the
    // flyout says. Changes only ost-test1's own status, and puts it back.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--pause-test")) && backend.signedIn && backend.userMail.length > 0
        interval: 2500; repeat: true
        property int step: 0
        property int waitedForWl: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const log = n => console.warn("PZ", n, "presence", titleBar.presence, "until", backend.myStatusEnds, "paused", titleBar.paused, "banner", window.dndBanner)
            // --pause-test=hold: pause 10 minutes and quit; =resume: resume and quit.
            const mode = (Qt.application.arguments.find(a => a.startsWith("--pause-test=")) || "").slice(13)
            if (mode === "hold") { if (step === 1) titleBar.pauseForTest("10 minutes"); else if (step === 4) { log("held"); Qt.quit() } step++; return }
            // =wl-show: the profile flyout as it is (a workplace check-in's
            // "In <building>"), without changing the work location.
            if (mode === "wl-show") {
                // Wait (up to ~100 s) for your presence to name a building.
                if (step === 1 && backend.myWorkLocationDetail.indexOf("\"building\":\"\"") >= 0 && waitedForWl++ < 40) return
                if (step === 1) titleBar.pauseForTest("flyout"); else if (step === 3) { console.warn("WL show", backend.myWorkLocation, backend.myWorkLocationDetail); shot("wl-show") } else if (step === 4) Qt.quit()
                step++; return
            }
            // =work: Set work location: the menu (wl-menu), Office (wl-office
            // and its menu wl-office-menu), Remote (wl-remote), then clear.
            if (mode === "work") {
                const lg = n => console.warn("WL", n, backend.myWorkLocation)
                if (step === 1) { lg("start"); titleBar.pauseForTest("flyout") }
                else if (step === 2) titleBar.pauseForTest("work")
                else if (step === 3) shot("wl-menu")
                else if (step === 4) titleBar.pauseForTest("Office")
                else if (step === 7) { lg("office"); titleBar.pauseForTest("flyout") }
                else if (step === 8) shot("wl-office")
                else if (step === 9) titleBar.pauseForTest("work")
                else if (step === 10) shot("wl-office-menu")
                else if (step === 11) titleBar.pauseForTest("Remote")
                else if (step === 14) { lg("remote"); titleBar.pauseForTest("flyout") }
                else if (step === 15) shot("wl-remote")
                else if (step === 16) titleBar.pauseForTest("clear")
                else if (step === 19) { lg("cleared"); Qt.quit() }
                step++; return
            }
            // =note-on: a pinned status message until today's end and a
            // 10-minute pause; =note-off: clear both.
            if (mode === "note-on" || mode === "note-off") {
                if (step === 1) backend.setStatusNote(mode === "note-on" ? "OST test 81 pinned status message" : "", mode === "note-on", "Today", "")
                else if (step === 2) titleBar.pauseForTest(mode === "note-on" ? "10 minutes" : "resume")
                else if (step === 5) { console.warn("NB", mode, backend.myNoteJson, window.noteBanner, window.dndBanner); shot("nb-" + mode) }
                else if (step === 6) Qt.quit()
                step++; return
            }
            // =oof-on: OST's Out of office on, "OST test 83 out of office",
            // for a period from now to tomorrow; =oof-off: off with the
            // message cleared (as before the tests).
            if (mode === "oof-on" || mode === "oof-off") {
                const o = needSettings().oofForTest()
                if (step === 1) { rail.current = "settings"; needSettings().pageForTest("general", "oof") }
                else if (step === 3) { console.warn("OOF before", JSON.stringify(o.setting)); o.on = mode === "oof-on"; o.typeForTest(mode === "oof-on" ? "OST test 83 out of office" : ""); o.period = mode === "oof-on"; console.warn("OOF canSave", o.canSave); shot(mode) }
                else if (step === 4) { if (o.canSave) o.save(o.value()) }
                else if (step === 7) settingsBackend.loadSettings()
                else if (step === 9) { console.warn("OOF after", JSON.stringify(JSON.parse(settingsBackend.settingsJson).mt.oof), settingsBackend.settingsError); Qt.quit() }
                step++; return
            }
            // =list-prefs: previews and time stamps on (cl-previews), filters
            // off (cl-nofilters), then all three back as they were.
            if (mode === "list-prefs") {
                const set = (k, v) => settingsBackend.changeSetting("prop", "simpleCollabUserSettings", JSON.stringify({ [k]: v }))
                if (step === 1) { rail.current = "chat"; set("hasUserEnabledMessagePreviews", true) }
                else if (step === 3) set("hasUserEnabledShowTimeStamps", true)
                else if (step === 5) shot("cl-previews")
                else if (step === 6) set("hasUserDisabledShowingFilterAtTop", true)
                else if (step === 8) shot("cl-nofilters")
                else if (step === 9) set("hasUserDisabledShowingFilterAtTop", false)
                else if (step === 11) set("hasUserEnabledShowTimeStamps", false)
                else if (step === 13) set("hasUserEnabledMessagePreviews", false)
                else if (step === 15) settingsBackend.loadSettings()
                else if (step === 17) { console.warn("CL after", JSON.stringify(chatList.collab), settingsBackend.settingsError); shot("cl-back"); }
                else if (step === 18) Qt.quit()
                step++; return
            }
            // =profile:<mri>: open that person's profile card (pc-overview),
            // its Profile (pc-profile), Organization (pc-org) and LinkedIn
            // (pc-linkedin) tabs.
            if (mode.indexOf("profile:") === 0) {
                if (step === 1) backend.requestProfile(mode.slice(8), "", "")
                else if (step === 4) { console.warn("PC", backend.profileCardJson.slice(0, 600)); shot("pc-overview") }
                else if (step === 5) needProfileCard().tab = "profile"
                else if (step === 6) shot("pc-profile")
                else if (step === 7) needProfileCard().tab = "organization"
                else if (step === 8) shot("pc-org")
                else if (step === 9) needProfileCard().tab = "linkedin"
                else if (step === 10) shot("pc-linkedin")
                else if (step === 11) { needProfileCard().close(); Qt.quit() }
                step++; return
            }
            // =landing: mark the 1:1 with OST Test 2 unread, open it (lr-open).
            // =compact: Message density Compact (cp-compact), then Comfy again.
            if (mode === "compact") {
                const c = chatList.chats.find(c => !c.isGroup && c.name === "OST Test 2")
                if (step === 1) { if (!c) { step = 0; return } rail.current = "chat"; chatBackend.selectChat(c.id, c.name); settingsBackend.changeSetting("prop", "messageDensity", JSON.stringify("COMPACT")) }
                else if (step === 5) shot("cp-compact")
                else if (step === 6) settingsBackend.changeSetting("prop", "messageDensity", JSON.stringify("COMFY"))
                else if (step === 8) { console.warn("CP", JSON.parse(settingsBackend.settingsJson).props.messageDensity); Qt.quit() }
                step++; return
            }
            // =threads: open "OST threads test" (th-channel), its first thread
            // with a reply (th-pane).
            if (mode === "threads") {
                if (step === 1) { const t = JSON.parse(chatBackend.teamsJson || "[]").find(t => t.name === "OST Test Team"); const c = t && t.channels.find(c => c.name === "OST threads test"); if (!c) { step = 0; return } rail.current = "chat"; chatBackend.selectChat(c.id, c.name) }
                else if (step === 5) { console.warn("TH layout", conversation.channelLayout, conversation.threadsLayout, JSON.stringify(conversation.threadStarters(conversation.messages).map(m => [m.text, m.thread_replies, !!m.shared_in_main, m.thread_title || ""]))); shot("th-channel") }
                else if (step === 6) conversation.toggleThreads()
                else if (step === 8) { console.warn("TH list", threadsPane.shown, JSON.stringify(threadsPane.threads.map(t => [t.text, t.thread_replies, t.following, t.thread_last_text]))); shot("th-list") }
                else if (step === 9) { const s = threadsPane.threads[0]; if (s) threadsPane.openThread(s.id) }
                else if (step === 12) { console.warn("TH pane", threadsPane.rootId, threadsPane.shown, conversation.openThreadRoot); shot("th-pane") }
                else if (step === 13 && Qt.application.arguments.indexOf("--threads-send") >= 0) chatBackend.sendThreadReply(threadsPane.channelId, threadsPane.rootId, "<p>" + Qt.application.arguments.find(a => a.startsWith("--threads-text=")).slice(15) + "</p>", "[]", "", Qt.application.arguments.indexOf("--threads-channel") >= 0)
                else if (step === 14 && Qt.application.arguments.some(a => a.startsWith("--threads-html="))) { chatBackend.setNextPost(JSON.stringify({ threads: true })); chatBackend.sendRich(decodeURIComponent(Qt.application.arguments.find(a => a.startsWith("--threads-html=")).slice(15))) }
                else if (step === 14 && Qt.application.arguments.some(a => a.startsWith("--threads-subject="))) { conversation.composeBox.formatting = true; conversation.composeBox.subject = Qt.application.arguments.find(a => a.startsWith("--threads-subject=")).slice(18); const body = Qt.application.arguments.find(a => a.startsWith("--threads-root=")); conversation.input.text = body ? body.slice(15) : "" }
                else if (step === 15 && Qt.application.arguments.some(a => a.startsWith("--threads-code"))) {
                    const mode = (Qt.application.arguments.find(a => a.startsWith("--threads-code=")) || "=rust").split("=")[1]
                    const c = conversation.composeBox, ed = conversation.input; c.formatting = true
                    const lines = mode === "short" ? ["let x = 1; // hi"] : ["use std::io;", "fn main() {", "    let mut s = String::new();", "    io::stdin().read_line(&mut s).unwrap();", "}"]
                    // (insert() of HTML into an empty code line resets its
                    // format, which typing doesn't: start under a plain line.)
                    ed.insert(0, "Code:")
                    for (const l of lines) { ed.cursorPosition = ed.length; c.format("codeblock", ""); ed.cursorPosition = ed.length; ed.insert(ed.length, c.escapeHtml(l).replace(/ /g, "&nbsp;")) }
                    if (mode === "rust") c.format("lang", "rust")
                    c.refreshRichState()
                    console.warn("TH code", mode, JSON.stringify(c.richRegions))
                }
                
                // Leave no draft behind.
                else if (step === 19 && (Qt.application.arguments.some(a => a.startsWith("--threads-code")) || Qt.application.arguments.indexOf("--threads-clear") >= 0)) { conversation.composeBox.clear(); conversation.composeBox.resetPost(); conversation.composeBox.formatting = false; chatBackend.setDraft(chatBackend.currentChatId, "") }
                else if (step === 16 && Qt.application.arguments.some(a => a.startsWith("--threads-subject="))) shot("th-subject")
                else if (step === 16 && Qt.application.arguments.some(a => a.startsWith("--threads-code"))) shot("th-code")
                else if (step === 18 && Qt.application.arguments.some(a => a.startsWith("--threads-subject=")) && Qt.application.arguments.some(a => a.startsWith("--threads-root="))) conversation.sendCompose()
                else if (step === 14 && Qt.application.arguments.some(a => a.startsWith("--threads-root="))) { conversation.input.text = Qt.application.arguments.find(a => a.startsWith("--threads-root=")).slice(15); conversation.sendCompose() }
                else if (step === 15 && Qt.application.arguments.indexOf("--threads-unread") >= 0) { const t = threadsPane.threads.find(t => t.id === threadsPane.rootId); chatBackend.setThreadRead(t.id, "unread", t.thread_last_id) }
                else if (step === 17) threadsPane.closed()
                else if (step === 20) { console.warn("TH sent", JSON.stringify(conversation.threadStarters(conversation.messages).map(m => [m.text, m.thread_replies, !!m.shared_in_main, m.thread_read_to, m.thread_bookmark, m.thread_unread]))); shot("th-sent") }
                else if (step === 21 && Qt.application.arguments.indexOf("--threads-unread") >= 0) { const s = threadsPane.threads[0]; threadsPane.channelId = chatBackend.currentChatId; threadsPane.openThread(s.id) }
                else if (step === 24) { console.warn("TH reopened", threadsPane.rootId); shot("th-reopen") }
                else if (step === 25) Qt.quit()
                step++; return
            }
            // =schedule: in the test group chat, open Schedule message (sc-popup),
            // schedule "OST TEST 91" for tomorrow 8:00 AM (sc-compose,
            // sc-pending), then --schedule-cancel cancels it (sc-cancelled).
            if (mode === "schedule") {
                const c = conversation.composeBox, has = f => Qt.application.arguments.indexOf(f) >= 0
                const mine = () => JSON.parse(chatBackend.scheduledJson || "[]").filter(x => /OST TEST 9[0-9]/.test(x.message.text || ""))
                if (step === 1) { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } if (!ch) { step = 0; return } rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
                else if (step === 5) { console.warn("SC pending before", chatBackend.scheduledJson); c.scheduleAt = c.nextEight() + (c.nextEight() - Date.now() < 3600000 ? 86400000 : 0); conversation.input.text = "OST TEST 94 scheduled from OST"; shot("sc-compose") }
                else if (step === 6 && has("--schedule-send")) conversation.sendCompose()
                else if (step === 6 && has("--schedule-popup")) c.openScheduleForTest(c)
                else if (step === 8 && has("--schedule-popup")) shot("sc-popup")
                else if (step === 12) { console.warn("SC pending", chatBackend.scheduledJson); shot("sc-pending") }
                else if (step === 13 && has("--schedule-edit")) { const it = conversation.scheduledItems[0]; if (it) conversation.startEdit(it) }
                else if (step === 15 && has("--schedule-edit")) shot("sc-edit")
                else if (step === 16 && has("--schedule-edit")) { const x = mine()[0]; if (x) chatBackend.editScheduled(x.id, x.message.client_message_id || "", "<p>OST TEST 94 scheduled from OST, edited</p>", "[]", String(x.send_at_ms + 1800000), "", "{}"); conversation.editingId = "" }
                else if (step === 21) { console.warn("SC edited", JSON.stringify(mine().map(x => [x.message.text, new Date(x.send_at_ms).toString()]))); shot("sc-edited") }
                else if (step === 22 && has("--schedule-cancel")) { for (const x of mine()) chatBackend.cancelScheduled(x.id) }
                else if (step === 27) { console.warn("SC after", chatBackend.scheduledJson); shot("sc-cancelled") }
                else if (step === 28) { c.scheduleAt = 0; c.clear(); chatBackend.setDraft(chatBackend.currentChatId, ""); Qt.quit() }
                step++; return
            }
            // =chat:<name>[|<text>]: open that chat, jump to the first message
            // containing <text>, and shot it (chat-open).
            if (mode.startsWith("chat:")) {
                const [name, text] = mode.slice(5).split("|")
                if (step === 1) { const c = JSON.parse(chatBackend.chatsJson || "[]").find(c => c.name === name); if (!c) { if (++chatTries > 60) Qt.quit(); step = 0; return } console.warn("CHAT id", c.id); rail.current = "chat"; chatBackend.selectChat(c.id, c.name) }
                else if (step === 7 && text) { const m = conversation.messages.find(m => (m.text || "").indexOf(text) >= 0 || (m.html || "").indexOf(text) >= 0); console.warn("CHAT jump", m ? m.id : "none"); if (m) conversation.jumpToMessage(m.id) }
                else if (step === 9) { console.warn("CHAT kinds", JSON.stringify(conversation.messages.filter(m => (m.text || m.html || "").indexOf(text || "~") >= 0).slice(0, 6).map(m => [m.kind, (m.text || "").slice(0, 80)]))); shot("chat-open") }
                else if (step === 10) Qt.quit()
                step++; return
            }
            // =livecall: log the chats' live calls.
            if (mode === "livecall") {
                if (step === 10) { console.warn("LIVE chats", JSON.parse(chatBackend.chatsJson || "[]").length); for (const c of JSON.parse(chatBackend.chatsJson || "[]")) if (c.liveCall) console.warn("LIVE", c.name, JSON.stringify(c.liveCall)) }
                else if (step === 11) Qt.quit()
                step++; return
            }
            // =layouts: log every channel's layout.
            if (mode === "layouts") {
                if (step === 3) { console.warn("LAY", JSON.stringify(JSON.parse(chatBackend.teamsJson || "[]").map(t => [t.name, (t.channels || []).map(c => [c.name, c.layout, c.id.slice(0, 16)])]))); Qt.quit() }
                step++; return
            }
            // =followed: log Quick views ▸ Followed threads' rows.
            if (mode === "followed") {
                if (step === 1) chatBackend.channelAction("quick-followed", "", "", "")
                else if (step === 4) { const r = JSON.parse(chatBackend.channelActionResult || "{}"); console.warn("FT", JSON.stringify((r.data || []).map(i => [i.parent_preview, i.thread_id.slice(0, 12)]).slice(0, 6))); Qt.quit() }
                step++; return
            }
            if (mode === "landing") {
                const c = chatList.chats.find(c => !c.isGroup && c.name === "OST Test 2")
                if (step === 1) { if (!c) { step = 0; return } chatBackend.setChatUnread(c.id, true) }
                else if (step === 6) { rail.current = "chat"; chatBackend.selectChat(c.id, c.name) }
                else if (step === 10) { console.warn("LR", JSON.stringify(JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.first_unread).map(m => m.id))); shot("lr-open") }
                else if (step === 16) Qt.quit()
                step++; return
            }
            if (mode === "wl-office" || mode === "wl-clear") { if (step === 1) titleBar.pauseForTest(mode === "wl-office" ? "Office" : "clear"); else if (step === 4) { console.warn("WL", mode, backend.myWorkLocation); Qt.quit() } step++; return }
            if (mode === "resume") { if (step === 1) titleBar.pauseForTest("resume"); else if (step === 4) { log("resumed"); Qt.quit() } step++; return }
            if (step === 1) { log("start"); titleBar.pauseForTest("flyout") }
            else if (step === 2) titleBar.pauseForTest("menu")
            else if (step === 3) { console.warn("PZ dbg", titleBar.pauseForTest("dbg")); shot("pz-menu") }
            else if (step === 4) titleBar.pauseForTest("10 minutes")
            else if (step === 7) { log("paused"); titleBar.pauseForTest("flyout") }
            else if (step === 8) shot("pz-paused")
            else if (step === 9) titleBar.pauseForTest("edit")
            else if (step === 10) shot("pz-edit")
            else if (step === 11) titleBar.pauseForTest("custom")
            else if (step === 12) shot("pz-custom")
            else if (step === 13) titleBar.pauseForTest("calendar")
            else if (step === 14) shot("pz-calendar")
            else if (step === 15) titleBar.pauseForTest("close")
            else if (step === 16) titleBar.pauseForTest("resume")
            else if (step === 19) { log("resumed"); titleBar.pauseForTest("flyout") }
            else if (step === 20) shot("pz-resumed")
            else if (step === 21) { titleBar.pauseForTest("close"); Qt.quit() }
            step++
        }
    }
    ]
}
