// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// --open-perf=<chat id>,<chat id>,… (TASK-0457): how long a conversation
// takes to open, from the pick to its messages on screen. Each round
// opens every chat in turn (the first round finds none loaded: cold; the
// later ones reopen them: warm), waiting until its messages show and the
// load has settled. --open-perf-rounds=<n> (default 2). Then, in the first
// chat, --open-perf-older=<n> (default 2) older pages are loaded as
// scrolling up does. OPENPERF lines (times and counts, never content);
// with RUST_LOG=ost_perf=debug the stages are logged too. Without ids it
// lists the chats (OPENPERF chat <index> <id> <kind>) and quits.
// Nothing is sent.
Item {
    id: root
    property var win
    // The window's views by name (HarnessTests.qml).
    property var refs
    readonly property var args: Qt.application.arguments
    function arg(k, d) { const a = args.find(x => x.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d }
    readonly property var ids: arg("open-perf", "").split(",").filter(s => s.length > 0)
    readonly property int rounds: Number(arg("open-perf-rounds", "2"))
    readonly property int olderPages: Number(arg("open-perf-older", "2"))
    property int round: 0
    property int at: 0
    property int phase: 0          // 0 pick, 1 wait for messages, 2 settle, 3 older pages, 4 done
    property double pickedAt: 0
    property double shownAt: 0
    property int shownCount: 0
    property int quiet: 0
    property int lastCount: -1
    property string lastJson: ""
    property int olderDone: 0
    property double olderAt: 0
    property int olderFrom: 0
    property var results: []
    // --open-perf-keyed: in the first chat, a reaction added to the newest
    // message from someone else and taken off again: the message delegates
    // made before must all still be there (an update keeps them), the
    // reaction must show, and the view must stay where it was scrolled to.
    // OPENPERF keyed lines. (The reaction is taken off again.)
    readonly property bool keyed: args.indexOf("--open-perf-keyed") >= 0
    // --open-perf-own (with --open-perf-keyed): then in your notes, a test
    // message sent, edited and deleted (OPENPERF own lines).
    readonly property bool own: args.indexOf("--open-perf-own") >= 0
    readonly property string ownText: "OST TEST 457 keyed list " + Date.now()
    property int kstep: 0
    property double kAt: 0
    property var kTarget: null
    property real kY: 0
    function tagged(list) {
        let n = 0, all = 0
        for (let i = 0; i < list.count; i++) { const it = list.itemAtIndex(i); if (it) { all++; if (it.objectName === "openperf-kept") n++ } }
        return [n, all]
    }
    function hasMine(c, id, key) {
        const m = c.messages.find(m => m.id === id)
        return !!m && (m.reactions || []).some(r => r.key === key && r.mine)
    }
    function keyedStep(chatBe, c) {
        const list = c.listForTest()
        if (kstep === 0) {
            kTarget = c.messages.filter(m => !m.mine && m.kind === "message" && !m.deleted && !(m.reactions || []).some(r => r.key === "like" && r.mine)).pop() || null
            if (!kTarget) { console.warn("OPENPERF keyed skipped: no message from someone else"); finish(); return }
            for (let i = 0; i < list.count; i++) { const it = list.itemAtIndex(i); if (it) it.objectName = "openperf-kept" }
            console.warn("OPENPERF keyed tagged", tagged(list)[0])
            chatBe.toggleReaction(kTarget.id, "like", true)
            kAt = Date.now(); kstep = 1
        } else if (kstep === 1) {
            if (!hasMine(c, kTarget.id, "like")) { if (Date.now() - kAt > 20000) { console.warn("OPENPERF keyed FAIL reaction never showed"); finish() } return }
            const t = tagged(list)
            console.warn("OPENPERF keyed reaction shown ms", Date.now() - kAt, "delegates kept", t[0], "of", t[1], t[0] === t[1] ? "ok" : "FAIL")
            list.positionViewAtEnd()
            kstep = 2; kAt = Date.now()
        } else if (kstep === 2) {
            if (Date.now() - kAt < 1500) return
            kY = list.contentY
            chatBe.toggleReaction(kTarget.id, "like", false)
            kstep = 3; kAt = Date.now()
        } else if (kstep === 3) {
            if (hasMine(c, kTarget.id, "like")) { if (Date.now() - kAt > 20000) { console.warn("OPENPERF keyed FAIL reaction never went"); finish() } return }
            if (Date.now() - kAt < 1500) return
            console.warn("OPENPERF keyed reaction removed; scrolled view", Math.abs(list.contentY - kY) < 1 ? "kept ok" : "moved FAIL", kY, list.contentY)
            if (!root.own) { finish(); return }
            // Your own message in your notes (48:notes, no one else's chat):
            // sent, edited and deleted again.
            chatBe.selectChat("48:notes", "")
            kstep = 4; kAt = Date.now()
        } else if (kstep === 4) {
            if (c.chatId !== "48:notes" || Date.now() - kAt < 4000) return
            chatBe.sendMessage(root.ownText)
            kstep = 5; kAt = Date.now()
        } else if (kstep === 5) {
            const m = c.messages.find(m => m.mine && (m.text || "") === root.ownText && /^[0-9]+$/.test(String(m.id)) && !m.send_state)
            if (!m) { if (Date.now() - kAt > 30000) { console.warn("OPENPERF own FAIL the message never showed"); finish() } return }
            if (Date.now() - kAt < 2000) return
            kTarget = m
            const row0 = c.listRows.length ? c.listRows[0].id : ""
            console.warn("OPENPERF own sent: newest row", row0 === m.id ? "ok" : "FAIL", "view at the newest", list.atYEnd ? "ok" : "FAIL")
            for (let i = 0; i < list.count; i++) { const it = list.itemAtIndex(i); if (it) it.objectName = "openperf-kept" }
            chatBe.editMessage(m.id, root.ownText + " (edited)")
            kstep = 6; kAt = Date.now()
        } else if (kstep === 6) {
            const m = c.messages.find(m => m.id === kTarget.id)
            if (!m || !m.edited || (m.text || "").indexOf("(edited)") < 0) { if (Date.now() - kAt > 30000) { console.warn("OPENPERF own FAIL the edit never showed"); finish() } return }
            if (Date.now() - kAt < 2000) return
            const t = tagged(list)
            const it = list.itemAtIndex(0)
            console.warn("OPENPERF own edited: delegates kept", t[0], "of", t[1], t[0] === t[1] ? "ok" : "FAIL", "shown text", it && it.modelData && (it.modelData.text || "").indexOf("(edited)") >= 0 ? "ok" : "FAIL")
            chatBe.deleteMessage(kTarget.id)
            kstep = 7; kAt = Date.now()
        } else if (kstep === 7) {
            const m = c.messages.find(m => m.id === kTarget.id)
            if (m && !m.deleted) { if (Date.now() - kAt > 30000) { console.warn("OPENPERF own FAIL the delete never showed"); finish() } return }
            console.warn("OPENPERF own deleted", m ? "(shown deleted)" : "(gone)")
            // Unread jump: the newest message from someone else marked unread (as
            // Teams' Mark as unread), another chat, then this one again
            // (its kept messages show first): it must land on "Last read".
            root.refs.kChatList.chatSelected(root.ids[0], "")
            kstep = 8; kAt = Date.now()
        } else if (kstep === 8) {
            if (c.chatId !== root.ids[0] || chatBe.messagesCached || Date.now() - kAt < 4000) return
            const msgs = c.messages.filter(m => m.kind === "message" && !m.deleted && /^[0-9]+$/.test(String(m.id)))
            if (msgs.length < 5) { console.warn("OPENPERF unread skipped: too few messages"); finish(); return }
            // (Someone else's: it then becomes the first unread itself.)
            kTarget = msgs.filter(m => !m.mine).pop() || null
            if (!kTarget) { console.warn("OPENPERF unread skipped: no message from someone else"); finish(); return }
            chatBe.markMessageUnread(kTarget.id, kTarget.client_message_id || "")
            kstep = 9; kAt = Date.now()
        } else if (kstep === 9) {
            if (Date.now() - kAt < 4000) return
            root.refs.kChatList.chatSelected(root.ids[1], "")
            kstep = 10; kAt = Date.now()
        } else if (kstep === 10) {
            if (c.chatId !== root.ids[1] || chatBe.messagesCached || Date.now() - kAt < 4000) return
            root.refs.kChatList.chatSelected(root.ids[0], "")
            kstep = 11; kAt = Date.now()
        } else if (kstep === 11) {
            if (c.chatId !== root.ids[0] || chatBe.messagesCached || Date.now() - kAt < 3000) return
            const i = c.listRows.findIndex(m => m.lastRead === true)
            const it = i >= 0 ? list.itemAtIndex(i) : null
            const shown = !!it && it.y + it.height > list.contentY && it.y < list.contentY + list.height
            console.warn("OPENPERF unread: Last read line", i >= 0 ? "at row " + i : "missing FAIL", "in view", shown ? "ok" : "FAIL", "above the marked message", i >= 0 && c.listRows[i].id === kTarget.id ? "ok" : "(row " + (i >= 0 ? c.listRows[i].id : "") + ")")
            finish()
        }
    }
    function finish() { console.warn("OPENPERF done"); phase = 4; Qt.quit() }
    Component.onCompleted: {
        console.warn("OPENPERF loaded", ids.length, "chats", rounds, "rounds")
        if (startup) console.warn("OPENPERF startup qml_ready", Date.now() - t0)
    }

    // --open-perf-startup (TASK-0484): start-up, from --perf-t0=<epoch ms>
    // (when the launch began; else when this loaded): OPENPERF startup
    // lines for Main.qml made (qml_ready), the first frame, the chat list
    // shown (signed in, rows there, a frame drawn), and interactive: the
    // chat open at start (or, with none, the first listed id, else the
    // first chat other than your notes, picked as soon as the list shows,
    // as a click would) with its messages on
    // screen. Then "busy": the longest the GUI thread was stuck between the
    // first frame and interactive, and "quiet": when it last was (a gap of
    // over 100 ms between ticks of a 16 ms timer) before 3 s with none.
    // With ids, the --open-perf rounds follow; without, it quits.
    readonly property bool startup: args.indexOf("--open-perf-startup") >= 0
    readonly property double t0: Number(arg("perf-t0", "0")) || Date.now()
    property int sPhase: 0       // 0 first frame, 1 chat list, 2 interactive, 3 quiet, 4 done
    property string sChat: ""
    property bool sOpenAtStart: false
    property double sLastTick: 0
    property double sStallEnd: 0
    property int sStallMax: 0
    property double sInteractive: 0
    readonly property bool startupDone: !startup || sPhase === 4
    Timer {
        running: root.startup && root.sPhase < 4
        interval: 16; repeat: true
        onTriggered: {
            const now = Date.now()
            if (root.sLastTick > 0 && now - root.sLastTick > 100 && root.sPhase >= 1) {
                root.sStallEnd = now
                if (root.sPhase <= 2) root.sStallMax = Math.max(root.sStallMax, now - root.sLastTick)
            }
            root.sLastTick = now
            const w = root.win
            if (!w) return
            if (root.sPhase === 1 && root.refs.kBackend.signedIn && root.refs.kChatList.chats.length > 0) root.sPhase = 11
            else if (root.sPhase === 3 && now - Math.max(root.sStallEnd, root.sInteractive) >= 3000) {
                console.warn("OPENPERF startup busy", root.sStallMax, "quiet", Math.max(root.sStallEnd, root.sInteractive) - root.t0)
                root.sPhase = 4
                if (root.ids.length === 0) { console.warn("OPENPERF done"); root.phase = 4; Qt.quit() }
            }
        }
    }
    Connections {
        target: root.startup ? root.win : null
        ignoreUnknownSignals: true
        function onFrameSwapped() {
            const now = Date.now(), w = root.win
            if (root.sPhase === 0) {
                console.warn("OPENPERF startup first_frame", now - root.t0)
                root.sPhase = 1
            } else if (root.sPhase === 11) {
                console.warn("OPENPERF startup chatlist", now - root.t0, "chats", root.refs.kChatList.chats.length)
                root.sChat = root.refs.kChatBackend.currentChatId || ""
                root.sOpenAtStart = root.sChat !== ""
                if (!root.sChat) {
                    const first = root.refs.kChatList.chats.find(c => c.id !== "48:notes") || root.refs.kChatList.chats[0]
                    root.sChat = root.ids.length ? root.ids[0] : first.id
                    root.refs.kRail.current = "chat"
                    root.refs.kChatList.chatSelected(root.sChat, "")
                }
                root.sPhase = 2
            } else if (root.sPhase === 2 && root.refs.kConversation.chatId === root.sChat && root.refs.kConversation.messages.length > 0) {
                root.sInteractive = now
                console.warn("OPENPERF startup interactive", now - root.t0, "open_at_start", root.sOpenAtStart ? 1 : 0, "messages", root.refs.kConversation.messages.length)
                root.sPhase = 3
            }
        }
    }

    // Messages on screen: the conversation's list has rows and a frame has
    // been drawn since.
    Connections {
        target: root.win
        ignoreUnknownSignals: true
        function onFrameSwapped() {
            const c = root.refs.kConversation
            if (root.phase === 1 && c.messages.length > 0 && c.chatId === root.ids[root.at]) {
                root.shownAt = Date.now()
                root.shownCount = c.messages.length
                console.warn("OPENPERF shown", "round", root.round, "chat", root.at, "ms", root.shownAt - root.pickedAt, "messages", root.shownCount)
                root.phase = 2
                root.quiet = 0
            } else if (root.phase === 3 && root.olderAt > 0 && c.messages.length > root.olderFrom) {
                console.warn("OPENPERF older", "page", root.olderDone, "ms", Date.now() - root.olderAt, "messages", root.olderFrom, "->", c.messages.length)
                root.olderAt = 0
            }
        }
    }

    Timer {
        running: root.win && root.refs.backendReady && root.phase !== 4 && root.startupDone
        interval: 250; repeat: true
        onTriggered: {
            const be = root.refs.kBackend, chatBe = root.refs.kChatBackend, c = root.refs.kConversation
            if (root.ids.length === 0) {
                if (root.startup) return
                const chats = root.refs.kChatList.chats
                for (let i = 0; i < chats.length; i++) console.warn("OPENPERF chat", i, chats[i].id, chats[i].kind || "", chats[i].isGroup ? "group" : "")
                const teams = chatBe.teamsJson ? JSON.parse(chatBe.teamsJson) : []
                for (const t of teams) for (const ch of (t.channels || [])) console.warn("OPENPERF channel", ch.id, ch.layout || "")
                root.phase = 4
                Qt.quit()
                return
            }
            if (root.phase === 0) {
                const id = root.ids[root.at]
                const cc = root.refs.kChatList.chats.find(c => c.id === id)
                root.refs.kRail.current = "chat"
                root.pickedAt = Date.now()
                root.lastCount = -1; root.lastJson = ""
                // As a click on its row does (the chat list's signal).
                root.refs.kChatList.chatSelected(id, cc ? cc.name : "")
                root.phase = 1
            } else if (root.phase === 1) {
                if (Date.now() - root.pickedAt > 60000) { console.warn("OPENPERF timeout", "round", root.round, "chat", root.at); root.phase = 2 }
            } else if (root.phase === 2) {
                // Settled: the messages unchanged for 3 s (the load's
                // follow-ups, such as a refresh after cached ones, are in).
                const json = chatBe.messagesJson
                if (json === root.lastJson) root.quiet++
                else { root.quiet = 0; root.lastJson = json }
                if (root.quiet < 12) return
                console.warn("OPENPERF settled", "round", root.round, "chat", root.at, "ms", Date.now() - root.pickedAt - 3000, "messages", c.messages.length, "older", chatBe.messagesHasOlder)
                root.at++
                if (root.at >= root.ids.length) { root.at = 0; root.round++ }
                if (root.round >= root.rounds) {
                    root.phase = 3
                    root.at = 0
                    root.olderDone = 0
                    root.pickedAt = Date.now()
                    root.lastJson = ""
                    chatBe.selectChat(root.ids[0], "")
                    root.quiet = -12
                    return
                }
                root.phase = 0
            } else if (root.phase === 3) {
                if (root.quiet < 0) { root.quiet++; return }
                if (root.olderAt > 0 && Date.now() - root.olderAt > 30000) { console.warn("OPENPERF older timeout"); root.olderAt = 0 }
                if (root.olderAt > 0 || chatBe.messagesLoadingOlder) return
                if (root.olderDone >= root.olderPages || !chatBe.messagesHasOlder) {
                    if (root.keyed) { root.phase = 5; root.kstep = 0; return }
                    console.warn("OPENPERF done")
                    root.phase = 4
                    Qt.quit()
                    return
                }
                root.olderDone++
                root.olderFrom = c.messages.length
                root.olderAt = Date.now()
                chatBe.loadOlderMessages()
                root.quiet = -12
            }
            else if (root.phase === 5) root.keyedStep(chatBe, c)
        }
    }
}
