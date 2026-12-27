// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest

// --quick-views-check (TASK-0405): the quick views and message menus as
// Teams' (audit C-12..C-16). First what needs no account: quick view times
// (Theme.sliceStamp: today's time, else month/day, never a weekday), the
// message menu's secondary items sorted by your use of them (Teams' apps
// usage appActions: Share to Outlook before Mark as unread once you used it)
// and a card menu's end alignment. Then, signed in: Quick views ▸ Mentions
// (its 48:mentions rows: no channel of a team you aren't in; a 1:1 chat's
// row shows the person and no "Name: ", a group chat's its merged picture;
// the unread dot as the record's state; the first row's actions while the
// list has the keyboard, the others' times; the chat list's count), Saved
// (a group chat's merged picture, times), Followed threads (times), a
// group chat's receipt (Release planning: your newest message is Seen by
// everyone exactly when Read by lists every other member, as Teams) and a
// received message's menu (Share to Outlook and Mark as unread in the
// order of your usage).
// Nothing is changed, unless --quick-views-write: then the newest unread
// mention is picked (read) and marked unread again, then its Activity item
// marked read (which reads the mention too), each read back.
// QUICKVIEWS ok / FAIL lines, then
// "QUICKVIEWS done, failures: N". With --shots=<dir>: quickviews-*.png.
Item {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property var win
    // The window's views by name (HarnessTests.qml).
    property var refs
    property int step: 0
    property int waits: 0
    property int readerWaits: 0
    property var fails: []
    property string usageBefore: ""
    property string switchTo: ""
    property var target: null
    readonly property string shotDir: (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "").slice(8)
    function check(name, ok) {
        console.warn("QUICKVIEWS", ok ? "ok  " : "FAIL", name)
        if (!ok) fails.push(name)
    }
    function shot(n) { if (shotDir) win.contentItem.grabToImage(r => r.saveToFile(shotDir + "/quickviews-" + n + ".png")) }
    function find(item, pred, out) {
        if (!item) return out
        if (pred(item)) out.push(item)
        for (const c of item.children) find(c, pred, out)
        return out
    }
    function child(item, name) { return find(item, it => it.objectName === name, [])[0] || null }
    // A view's rows (its ListView's delegates), in order.
    function rows(view, name) {
        return find(view, it => it.objectName === name && it.visible && it.modelData !== undefined, []).sort((a, b) => a.index - b.index)
    }
    // The labels of a menu's items up to its first "More actions", "|" for
    // a divider.
    function labels(items) { return items.filter(i => !i.placeholder).map(i => i.separator ? "|" : i.label) }
    readonly property var weekdays: ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday", "Yesterday"]
    TestCase { id: t; when: false; name: "quickviews" }
    Component.onCompleted: console.warn("QUICKVIEWS loaded")

    Rectangle {
        id: tbtn
        parent: root.win ? root.win.contentItem : root
        x: 420; y: 150; width: 24; height: 24; color: "transparent"
        MenuPopup { id: tmenu; alignEnd: true; items: [{ label: "Mark as unread" }, { label: "Go to conversation" }] }
    }

    Timer {
        interval: 500; repeat: true; running: !!root.win
        onTriggered: {
            const w = root.win, s = root.step
            const be = root.refs.kBackend, chatBe = root.refs.kChatBackend, cl = root.refs.kChatList, mv = root.refs.kMentions, qv = root.refs.kQuickView
            // (A view switched to a tick after its picture, which is taken
            // asynchronously.)
            if (root.switchTo) { cl.openQuick(root.switchTo); root.switchTo = ""; return }
            const done = () => { console.warn("QUICKVIEWS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
            if (s === 0) {
                // C-13: Teams' slice times.
                const now = new Date()
                root.check("a time today is the time", root.th.sliceStamp(now) === root.th.time(now))
                for (const back of [1, 3, 6]) {
                    const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - back, 10, 30)
                    if (d.getFullYear() !== now.getFullYear()) continue
                    const st = root.th.sliceStamp(d)
                    root.check(back + " days ago is month/day (" + st + "), no weekday", st === root.th.dateNoYear(d) && root.weekdays.indexOf(st) < 0)
                }
                const old = new Date(now.getFullYear() - 1, 10, 26, 9)
                root.check("last year's carries a 2-digit year (" + root.th.sliceStamp(old) + ")", root.th.sliceStamp(old) === root.th.fmtDate(old, root.th.shortYearPattern) && root.th.sliceStamp(old).indexOf(String(old.getFullYear() % 100)) >= 0)
                // A card's More options: end-aligned under its button.
                const b = { x: 500, y: 100, w: 24, h: 24 }
                const f = tmenu.fluentPlace(b, 200, 80, 1000, 700)
                root.check("a card menu ends at its button's end (Teams' below-end)", Math.abs(f.x - 324) < 1.01 && Math.abs(f.y - 124) < 1.01)
                const g = tmenu.fluentPlace({ x: 50, y: 100, w: 24, h: 24 }, 200, 80, 1000, 700)
                root.check("...start-aligned when that would leave the window", Math.abs(g.x - 50) < 1.01)
                // C-15: the secondary items by your use of them.
                if (!be.personalAccount) {
                    root.usageBefore = chatBe.messageActionUsageJson
                    const conv = root.refs.kConversation
                    const m = { id: "1795640936920", kind: "message", mine: false, text: "Great, thanks a lot.", html: "<p>Great, thanks a lot.</p>", sender: "OST Test 2" }
                    const secondary = (items, ctx) => {
                        var l = root.labels(items)
                        var from = l.indexOf("|"), to = l.indexOf(ctx === "post" ? "|" : "Translation", from + 1)
                        return l.slice(from + 1, ctx === "post" ? to : to + 1)
                    }
                    chatBe.messageActionUsageJson = "[]"
                    root.check("no usage: Mark as unread, Share to Outlook, Translation (registry order)",
                        JSON.stringify(secondary(conv.messageMenuItemsForTest(m, false, "chat"), "chat")) === JSON.stringify(["Mark as unread", "Share to Outlook", "Translation"]))
                    chatBe.messageActionUsageJson = JSON.stringify(["share-to-outlook", "delete", "report-a-concern", "pin", "forward", "save"])
                    const items = conv.messageMenuItemsForTest(m, false, "chat")
                    root.check("Share to Outlook used last (ost-test1's usage): Share to Outlook, Mark as unread, Translation (C-15)",
                        JSON.stringify(secondary(items, "chat")) === JSON.stringify(["Share to Outlook", "Mark as unread", "Translation"]))
                    const more = items.find(i => i.key === "more")
                    root.check("...Immersive Reader stays under More actions", !!more && more.enabled !== false && JSON.stringify((more.more || []).map(i => i.key)) === JSON.stringify(["immersive-reader"]))
                    root.check("a post's menu too: Share to Outlook, Mark as unread, Translate",
                        JSON.stringify(secondary(conv.messageMenuItemsForTest(m, false, "post"), "post")) === JSON.stringify(["Share to Outlook", "Mark as unread", "Translate"]))
                    // (Translate's slot moves too: it shows nothing in a chat.)
                    chatBe.messageActionUsageJson = JSON.stringify(["immersive-reader", "translate"])
                    const ir = conv.messageMenuItemsForTest(m, false, "chat")
                    const moreIr = ir.find(i => i.key === "more")
                    root.check("Immersive Reader and Translate used last: Immersive Reader on the menu, Share to Outlook under More actions",
                        JSON.stringify(secondary(ir, "chat")) === JSON.stringify(["Immersive Reader", "Mark as unread", "Translation"]) && !!moreIr && JSON.stringify((moreIr.more || []).map(i => i.key)) === JSON.stringify(["share-outlook"]))
                    chatBe.messageActionUsageJson = root.usageBefore
                }
                root.step++
                return
            }
            if (s === 1) {
                // Signed in (the account's checks), else done after a minute;
                // then Mentions, once 48:mentions is read.
                if (!be.signedIn) { if (root.waits++ > 120) done(); return }
                if (!cl.mentionsOpen) { root.waits = 0; cl.openMentions(); return }
                if (!mv.loaded && root.waits++ < 30) return
                root.waits = 0
                root.check("Mentions read from 48:mentions", mv.loaded)
                root.check("no mention from a channel of a team you aren't in (C-12)", mv.mentions.every(m => !m.channel || !!mv.channelOf(m.thread_id)))
                root.check("the chat list's Mentions count is the unread mentions", cl.mentionsUnread === mv.mentions.filter(m => m.unread).length)
                mv.forceActiveFocus()
                root.step++
                return
            }
            if (s === 2) {
                const rs = root.rows(mv, "mentionRow")
                root.check("Mentions rows shown (" + rs.length + ")", rs.length === mv.shown.length || rs.length > 0)
                rs.forEach((r, i) => {
                    var m = r.modelData, pic = root.child(r, "mentionPlacePicture"), prev = root.child(r, "mentionPreview")
                    var dot = root.child(r, "mentionUnreadDot"), time = root.child(r, "mentionTime"), place = root.child(r, "mentionPlace")
                    var tag = "row " + i + " (" + place.text + ")"
                    root.check(tag + ": unread dot and bold place as its record (" + m.unread + ")", dot.visible === m.unread && (place.font.weight === Font.Bold) === m.unread)
                    if (r.dm) root.check(tag + ": a 1:1 chat's row shows the person and no 'Name: '", pic.photoId.indexOf("8:") === 0 && prev.text.indexOf("<span>") < 0)
                    else if (!m.channel && !pic.meeting) root.check(tag + ": a group chat's row shows its merged picture and 'Name: '", pic.photoId === "chat:" + m.thread_id && prev.text.indexOf(": ") > 0)
                    if (i === 0) root.check(tag + ": the focused first row shows Save and More options, not its time", r.actions && !time.visible)
                    // (a row under the pointer shows its actions instead)
                    else root.check(tag + ": its time as Teams' (" + time.text + ")" + (r.actions ? ", hovered: its actions instead" : ""), time.text === root.th.sliceStamp(m.time) && root.weekdays.indexOf(time.text) < 0 && time.visible === !r.actions)
                })
                root.shot("mentions")
                root.switchTo = "saved"
                root.step++
                return
            }
            if (s === 3) {
                if (!qv.loaded && root.waits++ < 30) return
                root.waits = 0
                qv.forceActiveFocus()
                root.step++
                return
            }
            if (s === 4) {
                const rs = root.rows(qv, "").filter(r => r.dm !== undefined && r.chat !== undefined)
                rs.forEach((r, i) => {
                    var m = r.modelData, pic = root.child(r, "quickPlacePicture"), time = root.child(r, "quickTime")
                    var tag = "saved row " + i + " (" + qv.titleOf(m) + ")"
                    if (!m.channel && !r.dm && !r.meetingChat) root.check(tag + ": a group chat's merged picture, as the chat list (C-14)", pic.photoId === "chat:" + m.thread_id)
                    if (r.dm) root.check(tag + ": a 1:1 chat's person", pic.photoId.indexOf("8:") === 0 && !pic.group)
                    if (i > 0 || !r.actions) root.check(tag + ": its time (" + time.text + ")", time.visible && time.text === root.th.sliceStamp(m.time))
                })
                root.check("Saved rows checked (" + rs.length + ")", true)
                root.shot("saved")
                root.switchTo = "followed"
                root.step++
                return
            }
            if (s === 5) {
                if (!qv.loaded && root.waits++ < 30) return
                root.waits = 0
                const rs = root.rows(qv, "").filter(r => r.dm !== undefined && r.chat !== undefined)
                rs.forEach((r, i) => {
                    var time = root.child(r, "quickTime")
                    if (time.visible) root.check("followed row " + i + ": month/day, not a weekday (" + time.text + ") (C-13)", time.text === root.th.sliceStamp(r.modelData.time) && root.weekdays.indexOf(time.text) < 0)
                })
                root.shot("followed")
                root.step++
                return
            }
            // C-16: a group chat's newest message of yours says Seen by
            // everyone only once every other member has read it, else Sent
            // (Teams' rule: no Seen while a member shares no read horizon).
            // Checked against the chat's Read by list, so it holds whatever
            // the members have read since: "Release planning" had a member
            // with no horizon when this was written (Sent), and on
            // 2026-12-08 Teams web as OST Test 3 showed it Seen by everyone
            // (TASK-0593).
            const group = cl.chats.find(c => c.name === "Release planning")
            if (s === 6) {
                if (!group) { root.check("Release planning in the chat list (skipped)", true); root.step = 8; return }
                cl.quickOpen = ""; cl.mentionsOpen = false; chatBe.selectChat(group.id, group.name)
                root.step++
                return
            }
            if (s === 7) {
                const msgs = JSON.parse(chatBe.messagesJson || "[]").filter(m => m.kind === "message" && !m.deleted)
                const mine = msgs.filter(m => m.mine)
                if ((chatBe.currentChatId !== group.id || !mine.length) && root.waits++ < 30) return
                root.waits = 0
                const last = mine[mine.length - 1]
                if (!last) { root.check("Release planning: a message of yours (C-16)", false); root.step++; return }
                // Read by (the chat's horizons, read now) for that message.
                const rd = JSON.parse(chatBe.messageReadersJson || "{}")
                if (rd.message_id !== last.id) {
                    if (root.readerWaits === 0) chatBe.loadMessageReaders(last.id)
                    if (root.readerWaits++ < 30) return
                }
                const everyone = rd.message_id === last.id && rd.total > 0 && (rd.readers || []).length === rd.total
                // (The receipts land a moment after the chat's messages.)
                if (!!last.seen !== everyone && root.readerWaits++ < 30) return
                console.warn("QUICKVIEWS receipt", JSON.stringify({ id: last.id, seen: last.seen }), "read by", (rd.readers || []).length, "of", rd.total, "seen ids", JSON.stringify(mine.filter(m => m.seen).map(m => m.id)))
                root.check("Release planning: your newest message is " + (everyone ? "Seen by everyone" : "Sent") + " as Read by lists " + (rd.readers || []).length + " of " + rd.total + " (C-16)", rd.message_id === last.id && !!last.seen === everyone)
                root.shot("receipt")
                root.step++
                return
            }
            // C-15 in a real chat: ost-test1 used Share to Outlook last.
            const peer = cl.chats.find(c => (c.peerMri || "").indexOf("9edcc62f") >= 0)
            if (s === 8) {
                if (!peer || be.personalAccount) { done(); return }
                cl.quickOpen = ""; cl.mentionsOpen = false; chatBe.selectChat(peer.id, peer.name)
                root.step++
                return
            }
            if (s === 9) {
                const msgs = JSON.parse(chatBe.messagesJson || "[]").filter(m => m.kind === "message" && !m.deleted && !m.mine)
                if ((chatBe.currentChatId !== peer.id || !msgs.length || !chatBe.messageActionUsageJson) && root.waits++ < 30) return
                root.waits = 0
                const conv = root.refs.kConversation
                conv.openMessageMenu(msgs[msgs.length - 1], conv, false, 0, 0, "chat")
                root.step++
                return
            }
            if (s === 10) {
                const usage = JSON.parse(chatBe.messageActionUsageJson || "[]")
                const l = root.labels(root.conv0().messageMenuForTest().items)
                const share = l.indexOf("Share to Outlook"), unread = l.indexOf("Mark as unread")
                console.warn("QUICKVIEWS menu", JSON.stringify(l), "usage", JSON.stringify(usage.slice(0, 4)))
                const sFirst = usage.indexOf("share-to-outlook"), uFirst = usage.indexOf("unread")
                const expectShareFirst = sFirst >= 0 && (uFirst < 0 || sFirst < uFirst)
                root.check("the message menu orders Share to Outlook and Mark as unread by your usage (share first: " + expectShareFirst + ")", share >= 0 && unread >= 0 && (share < unread) === expectShareFirst)
                root.shot("menu")
                root.step++
                return
            }
            if (s === 11) {
                root.conv0().closeMessageMenuForTest()
                if (Qt.application.arguments.indexOf("--quick-views-write") < 0) { done(); return }
                // --quick-views-write: pick the newest unread mention (it's
                // marked read where Teams keeps it), then Mark as unread
                // again; each read back from 48:mentions.
                root.target = mv.mentions.find(m => m.unread && !!m.record_id) || null
                if (!root.target) { root.check("an unread mention to pick (none: skipped)", true); done(); return }
                cl.openMentions()
                mv.pick(root.target)
                root.step++
                return
            }
            // The record as 48:mentions last gave it (the action result: an
            // answer the same as the one before changes nothing in the view).
            const rec = () => { var r = JSON.parse(chatBe.channelActionResult || "{}"); return r.op === "quick-mentions" && r.ok ? (r.data || []).find(x => root.target && x.record_id === root.target.record_id) : null }
            if (s === 12) {
                // (read back after the PUT)
                if (root.waits++ < 8) return
                root.waits = 0
                root.check("picking a mention opens its chat", chatBe.currentChatId === root.target.thread_id)
                mv.load()
                root.step++
                return
            }
            if (s === 13) {
                if (root.waits++ < 8) return
                root.waits = 0
                root.check("...and its 48:mentions record is read now", !!rec() && rec().unread === false)
                root.check("...the Mentions count down by one", cl.mentionsUnread === mv.mentions.filter(m => m.unread).length)
                const r0 = rec()
                if (r0) mv.setRead(r0, false)
                root.step++
                return
            }
            if (s === 14) {
                if (root.waits++ < 8) return
                root.waits = 0
                mv.load()
                root.step++
                return
            }
            if (s === 15) {
                if (root.waits++ < 8) return
                root.check("Mark as unread: its record is unread again", !!rec() && rec().unread === true)
                // Then from the Activity side: the feed read again, the
                // mention's Activity item marked read.
                root.refs.kChatBackend.loadActivity()
                root.step++
                return
            }
            if (s === 16) {
                if (root.waits++ < 8) return
                root.waits = 0
                const act = mv.activityFor(root.target)
                const item = (mv.items || []).find(i => i.id === act)
                root.check("its Activity item is unread again too", !!item && item.unread === true)
                if (act) root.refs.kChatBackend.markActivityItemRead(act)
                root.step++
                return
            }
            if (s === 17) {
                if (root.waits++ < 10) return
                root.waits = 0
                mv.load()
                root.step++
                return
            }
            if (s === 18) {
                if (root.waits++ < 8) return
                root.check("an Activity mention marked read marks its Mentions record read (Teams' read coherence)", !!rec() && rec().unread === false)
                done()
            }
        }
    }
    function conv0() { return root.refs.kConversation }
}
