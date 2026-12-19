// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --activity-toasts --banner-watch --act-root
//
// A test-harness mode (TASK-0866's layout), measurement only (the shell
// agent's TASK-0725 run, 2026-12-19; not for main). HarnessTimers.qml makes
// it when the run has the flag above, in its own context.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --activity-toasts (run as OST Test 3): one of each activity for OST Test
    // 2's banners, each undone or deleted 20 s later and checked gone
    // (ACTTOAST lines): A a like on OST Test 2's newest message in your 1:1
    // chat with them; B a post in OST Test Team > General @mentioning OST Test
    // 2; C a post there @mentioning the team, only if every member of the
    // team is an OST test account (else skipped, and why); D a reply in the
    // newest General thread OST Test 2 started (skipped if there's none).
    // Refused unless the 1:1 chat is a test account's (harness.testOnlyChat).
    Timer {
        id: actToasts
        running: Qt.application.arguments.indexOf("--activity-toasts") >= 0 && backend.signedIn && chatList.chats.length > 0 && chatBackend.teamsJson.length > 2
        interval: 1000; repeat: true
        property int step: 0
        property real t0: 0
        property var chat: null
        property string peer: ""
        property var general: null
        property var team: null
        property var w: null
        property var roster: null
        /// The roster as read (team-roster's members), and the check made of it.
        property var rosterRaw: null
        function rosterCheck() {
            const names = (rosterRaw || []).map(m => m.name || m.displayName || "")
            const others = names.filter(n => !/^OST /.test(n) || /^OST Personal/.test(n))
            return { ok: rosterRaw !== null && names.length > 0 && others.length === 0, count: names.length, others: others.length }
        }
        property string phase: "start"
        property string target: ""
        property string sentId: ""
        property real phaseAt: 0
        readonly property string mark: "OST notification check (test accounts only; deleted right away)"
        function log(...a) { console.warn("ACTTOAST", new Date().toISOString(), ...a.map(x => typeof x === "string" ? x : JSON.stringify(x))) }
        function go(p) { phase = p; phaseAt = Date.now() }
        function since() { return (Date.now() - phaseAt) / 1000 }
        function mineWith(tag) { return (w ? w.messages : []).find(m => m.mine && !m.deleted && /^[0-9]+$/.test(String(m.id)) && (m.text || "").indexOf(mark + " " + tag) >= 0) || null }
        onTriggered: {
            if (phase === "start") {
                const c = chatList.chats.find(x => x.name === "OST Test 2") || null
                if (!c || c.isGroup || !harness.testOnlyChat(c) || !c.peerMri) { harness.refuse("--activity-toasts: no 1:1 chat with OST Test 2"); Qt.quit(); return }
                chat = c; peer = c.peerMri
                const teams = JSON.parse(chatBackend.teamsJson)
                team = teams.find(t => t.name === "OST Test Team") || null
                general = team ? (team.channels.find(ch => ch.name === "General") || null) : null
                log("chat", c.id, "peer", peer, "team", team ? team.id : null, "general", general ? general.id : null)
                if (!general) { log("no OST Test Team > General"); Qt.quit(); return }
                chatBackend.channelAction("team-roster", team.id, general.id, "")
                go("roster"); return
            }
            if (phase === "roster") {
                if (rosterRaw === null && since() < 20) return
                roster = rosterCheck()
                log("roster", roster.count, "members;", roster.others, "not OST test accounts")
                chatBackend.selectChat(chat.id, chat.name); go("A-open"); return
            }
            // A: a like on OST Test 2's newest message in the 1:1 chat
            if (phase === "A-open") {
                if (since() < 5) return
                const msgs = JSON.parse(chatBackend.messagesJson || "[]")
                const m = msgs.filter(x => x.kind === "message" && !x.mine && !x.deleted && x.sender_mri === peer && /^[0-9]+$/.test(String(x.id))).pop()
                if (!m) { log("A skipped: no message from OST Test 2 in the chat"); go("B-open"); return }
                target = String(m.id)
                chatBackend.toggleReaction(target, "like", true); log("A like on", target); go("A-hold"); return
            }
            if (phase === "A-hold") {
                if (since() < 20) return
                chatBackend.toggleReaction(target, "like", false); log("A like removed", target); go("A-check"); return
            }
            if (phase === "A-check") {
                if (since() < 5) return
                const m = JSON.parse(chatBackend.messagesJson || "[]").find(x => String(x.id) === target)
                log("A gone", !!m && !(m.reactions || []).some(r => (r.key === "like" || r.type === "like") && (r.mine || r.me)))
                go("B-open"); return
            }
            // B: a General post @mentioning OST Test 2
            if (phase === "B-open") {
                if (!w) w = window.openChannelWindow(general.id)
                if (since() < 6) return
                const html = "<p>" + mark + " B <a href=\"mention:" + peer + "\">OST Test 2</a></p>"
                chatBackend.sendChannelPost(general.id, html, "[]", "{}"); log("B posted"); go("B-sent"); return
            }
            if (phase === "B-sent" || phase === "C-sent" || phase === "D-sent") {
                const tag = phase[0]
                const m = mineWith(tag)
                if (m) { sentId = String(m.id); log(tag + " sent", sentId); go(tag + "-hold"); return }
                if (since() > 40) { log(tag + " not seen sent in 40 s"); go(tag === "B" ? "C-open" : tag === "C" ? "D-open" : "end"); }
                return
            }
            if (phase === "B-hold" || phase === "C-hold" || phase === "D-hold") {
                if (since() < 20) return
                chatBackend.deleteMessage(sentId); log(phase[0] + " deleted", sentId); go(phase[0] + "-check"); return
            }
            if (phase === "B-check" || phase === "C-check" || phase === "D-check") {
                if (since() < 6) return
                const m = (w ? w.messages : []).find(x => String(x.id) === sentId)
                log(phase[0] + " gone", !m || !!m.deleted)
                go(phase[0] === "B" ? "C-open" : phase[0] === "C" ? "D-open" : "end"); return
            }
            // C: a General post @mentioning the team, test accounts only (the
            // roster read again right before it)
            if (phase === "C-open") {
                // (The same roster again sets the same result, which signals
                // nothing: clear it first, so the new read is seen.)
                rosterRaw = null; try { chatBackend.channelActionResult = "" } catch (e) { log("result not clearable", String(e)) }
                chatBackend.channelAction("team-roster", team.id, general.id, ""); go("C-roster"); return
            }
            if (phase === "C-roster") {
                if (rosterRaw === null && since() < 20) return
                roster = rosterCheck()
                log("roster again before C", roster.count, "members;", roster.others, "not OST test accounts")
                if (!roster.ok) { log("C skipped: the team's members aren't all OST test accounts (" + (roster ? roster.others : "?") + " others, " + (roster ? roster.count : 0) + " read)"); go("D-open"); return }
                const html = "<p><a href=\"mention-team:" + general.id + "\">OST Test Team</a> " + mark + " C</p>"
                chatBackend.sendChannelPost(general.id, html, "[]", "{}"); log("C posted"); go("C-sent"); return
            }
            // D: a reply in the newest General thread OST Test 2 started
            if (phase === "D-open") {
                const roots = (w ? w.messages : []).filter(m => m.kind === "message" && !m.deleted && m.sender_mri === peer && (!m.root_id || m.root_id === m.id) && /^[0-9]+$/.test(String(m.id)))
                if (!roots.length) { log("D skipped: no General post by OST Test 2 shown"); go("end"); return }
                target = String(roots[roots.length - 1].id)
                chatBackend.sendThreadReply(general.id, target, "<p>" + mark + " D</p>", "[]", "{}", false); log("D replied in", target); go("D-sent"); return
            }
            if (phase === "end") { log("done"); if (w) w.close(); Qt.quit() }
        }
    },
    Connections {
        target: chatBackend
        enabled: Qt.application.arguments.indexOf("--activity-toasts") >= 0
        function onChannelActionResultChanged() {
            const r = JSON.parse(chatBackend.channelActionResult || "{}")
            if (r.op === "team-roster") actToasts.rosterRaw = r.ok ? ((r.data || {}).members || []) : []
        }
    },
    // --act-root (run as OST Test 2, with --banner-watch): the General
    // channel's notification setting as the service has it (Teams' Channel
    // settings › Notifications: teamsJson's notify), then a post in OST
    // Test Team > General for OST Test 3's reply (phase D), deleted 200 s
    // later and checked gone (ACTROOT lines).
    Timer {
        id: actRoot
        running: Qt.application.arguments.indexOf("--act-root") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 1000; repeat: true
        property string phase: "start"
        property real phaseAt: 0
        property var general: null
        property var w: null
        property string sentId: ""
        readonly property string mark: "OST notification check (test accounts only; deleted right away) R"
        function log(...a) { console.warn("ACTROOT", new Date().toISOString(), ...a.map(x => typeof x === "string" ? x : JSON.stringify(x))) }
        function go(p) { phase = p; phaseAt = Date.now() }
        function since() { return (Date.now() - phaseAt) / 1000 }
        onTriggered: {
            if (phase === "start") {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team") || null
                general = team ? (team.channels.find(ch => ch.name === "General") || null) : null
                log("team", team ? team.id : null, "general", general ? general.id : null, "notify", general ? (general.notify || "(none: the default)") : null,
                    "all channels", team ? team.channels.map(ch => ch.name + "=" + (ch.notify || "-")) : [])
                if (!general) { go("done"); return }
                w = window.openChannelWindow(general.id); go("open"); return
            }
            if (phase === "open") {
                if (since() < 6) return
                chatBackend.sendChannelPost(general.id, "<p>" + mark + "</p>", "[]", "{}"); log("posted"); go("sent"); return
            }
            if (phase === "sent") {
                const m = (w ? w.messages : []).find(x => x.mine && !x.deleted && /^[0-9]+$/.test(String(x.id)) && (x.text || "").indexOf(mark) >= 0)
                if (m) { sentId = String(m.id); log("sent", sentId); go("hold"); return }
                if (since() > 40) { log("not seen sent in 40 s"); go("done") }
                return
            }
            if (phase === "hold") { if (since() < 200) return; chatBackend.deleteMessage(sentId); log("deleted", sentId); go("check"); return }
            if (phase === "check") {
                if (since() < 6) return
                const m = (w ? w.messages : []).find(x => String(x.id) === sentId)
                log("gone", !m || !!m.deleted); go("done"); return
            }
            if (phase === "done") { log("done"); stop() }
        }
    },
    // --banner-watch=<dir> (run as OST Test 2): every banner OST is asked to
    // show (BANNERWATCH, its JSON) and a picture of the banners' window 0.8
    // s later (bw-<n>.png).
    Connections {
        target: backend
        enabled: Qt.application.arguments.some(a => a.startsWith("--banner-watch="))
        property int n: 0
        function onBannerRequested(json) {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--banner-watch=")) || "--banner-watch=.").slice(15) + "/"
            const k = n++
            console.warn("BANNERWATCH", k, new Date().toISOString(), json)
            actBannerShot.path = dir + "bw-" + k + ".png"; actBannerShot.due = true
        }
    },
    Timer {
        id: actBannerShot
        property string path: ""
        property bool due: false
        running: Qt.application.arguments.some(a => a.startsWith("--banner-watch=")) && due
        interval: 800
        onTriggered: { const p = path; banners.contentItem.grabToImage(r => r.saveToFile(p)); due = false }
    }
    ]
}
