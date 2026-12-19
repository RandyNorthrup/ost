// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chatlist-parity-test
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

    // --chatlist-parity-test=<dir>: TASK-0403's checks, read only. Logs
    // CLPARITY lines and saves <dir>/clp-*.png: the pills in Teams' order
    // (and More filters' rows), the Chat badge and what it counts (no chat
    // Teams leaves out), chats you left that are unread, the Chats page and
    // See more (then one See more), a chat's, a channel's and a team's
    // tooltip, the Communities rows, and the first community's page.
    Timer {
        readonly property string dir: (Qt.application.arguments.find(a => a.startsWith("--chatlist-parity-test=")) || "").slice(23)
        running: dir.length > 0 && backend.signedIn && chatList.chats.length > 1 && chatBackend.foldersJson.length > 2
        interval: 2500
        property int step: 0
        property Item tipAt: null
        property var openedBelow: []
        repeat: true
        onTriggered: {
            // (Grabs finish after the step: what they show stays until the next.)
            const grab = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "/clp-" + n + ".png"))
            const log = (n, v) => console.warn("CLPARITY", n, JSON.stringify(v))
            const sec = kind => chatList.sections.find(s => s.folder.kind === kind)
            const rowsOf = kind => { var s = sec(kind); return s ? s.rows.map(r => r.type === "chat" ? "chat" : r.type === "seeMore" ? "seeMore:" + r.count : r.type === "community" ? "community:" + r.community.name : r.type) : [] }
            const tip = () => { var t = chatList.rowTipForTest(); return { opened: t.opened, x: Math.round(t.x), y: Math.round(t.y), w: Math.round(t.width), h: Math.round(t.height), title: chatList.tipData.title, sub: chatList.tipData.sub } }
            const hover = (r, on) => { if (r) chatList.rowHover(r, on, ...r.tipArgs()) }
            const firstChannel = () => { for (var t of chatList.shownTeams) for (var c of t.channels) if (chatList.rowsForTest["ch:" + c.id]) return c; return null }
            // Each step's grab finishes after it, so what it shows stays
            // until the next step.
            const steps = [
                () => {
                    rail.current = "chat"; chatList.clearFilters()
                    log("pills", { order: chatList.pillDefs.map(p => p.key), first: chatList.pillRows.first.map(p => p.key), more: chatList.pillRows.more.map(r => r.map(p => p.key)), width: chatList.width })
                    log("badge", { rail: rail.unreadChats, chats: chatList.badgeChats, mentions: chatList.mentionsUnread, followed: chatList.followedUnread,
                                   leftOut: chatList.chats.filter(c => c.unread && !c.muted && (c.unlisted || c.hidden)).map(c => c.name) })
                    log("left", chatList.chats.filter(c => c.left).map(c => [c.name, c.unread, !!c.unlisted]))
                },
                () => {
                    log("chats", { first: chatList.firstPage("RecentChats"), rows: rowsOf("RecentChats"), listed: chatList.others.length })
                    log("communities", { list: chatList.communities.map(c => [c.name, c.community_id, c.unread]), rows: rowsOf("EngageCommunities") })
                    grab("list")
                },
                () => { chatList.moreFiltersOpen = true },
                () => { log("pills-open", { rows: chatList.moreRows }); grab("pills") },
                () => { chatList.moreFiltersOpen = false; var last = chatList.others[chatList.firstPage("RecentChats") - 1]; if (last) chatList.revealForTest(chatList.rowsForTest[last.id]) },
                () => grab("see-more-row"),
                () => chatList.seeMore("RecentChats"),
                () => { log("see-more", { rows: rowsOf("RecentChats").length, tail: rowsOf("RecentChats").slice(-2) }); grab("see-more") },
                () => chatList.resetPages(),
                // The keyboard: Down from the page's last chat reaches See
                // more, Enter shows the next page.
                () => {
                    chatList.enterToOpen = true; chatList.forceActiveFocus()
                    var last = chatList.others[chatList.firstPage("RecentChats") - 1]
                    if (last) { chatList.focusId = last.id; chatList.moveFocus(1) }
                    var at = chatList.focusId
                    chatList.openFocused()
                    log("see-more-keys", { focus: at, rows: rowsOf("RecentChats").length })
                    chatList.enterToOpen = false; chatList.resetPages()
                },
                // GitHub #283: chats opened from below the page (as global
                // search opens them: chatBackend.selectChat) stay under it, in
                // the order opened, after a chat on the page is opened.
                () => {
                    var n = chatList.firstPage("RecentChats")
                    var below = chatList.others.slice(n).filter(c => chatList.isMeeting(c)).concat(chatList.others.slice(n)).filter((c, i, a) => a.indexOf(c) === i)
                    openedBelow = below.slice(0, 2).reverse().map(c => ({ id: c.id, name: c.name }))
                    if (openedBelow[0]) chatBackend.selectChat(openedBelow[0].id, openedBelow[0].name)
                },
                () => { if (openedBelow[1]) chatBackend.selectChat(openedBelow[1].id, openedBelow[1].name) },
                () => {
                    // Its senders' presence on their pictures (Teams shows it
                    // in group and meeting chats too).
                    var seen = {}
                    log("sender-presence", { chat: chatBackend.currentChatName, senders: conversation.messages.filter(m => !m.mine && String(m.sender_mri || "").startsWith("8:orgid:") && !seen[m.sender_mri] && (seen[m.sender_mri] = true)).map(m => [m.sender, conversation.senderPresence(m)]) })
                    var c = chatList.others[0]; if (c) chatBackend.selectChat(c.id, c.name)
                },
                () => {
                    var s = sec("RecentChats"), n = chatList.firstPage("RecentChats")
                    var names = s ? s.rows.filter(r => r.type === "chat").map(r => r.chat.name) : []
                    log("opened-below", { opened: openedBelow.map(c => c.name), current: chatBackend.currentChatName, page: n, afterPage: names.slice(n), held: chatList.openedBelow.length })
                    var last = s && s.rows.length ? s.rows[s.rows.length - 1] : null
                    if (last && last.type === "seeMore" && names.length) chatList.revealForTest(chatList.rowsForTest[chatList.others.find(c => c.name === names[names.length - 1]).id])
                },
                () => grab("opened-below"),
                // Tooltips: each row brought into view, then hovered (as its
                // HoverHandler does), then read after Teams' 1250 ms.
                () => { var c = chatList.others[1] || chatList.others[0]; tipAt = c ? chatList.rowsForTest[c.id] : null; chatList.revealForTest(tipAt) },
                () => hover(tipAt, true),
                () => { log("tip-chat", tip()); grab("tip-chat") },
                () => { hover(tipAt, false); var ch = firstChannel(); tipAt = ch ? chatList.rowsForTest["ch:" + ch.id] : null; chatList.revealForTest(tipAt) },
                () => hover(tipAt, true),
                () => { log("tip-channel", tip()); grab("tip-channel") },
                () => { hover(tipAt, false); var t = chatList.shownTeams[0]; tipAt = t ? chatList.rowsForTest["team:" + t.id] : null; chatList.revealForTest(tipAt) },
                () => hover(tipAt, true),
                () => { log("tip-team", tip()); grab("tip-team") },
                () => { hover(tipAt, false); var c = chatList.communities[0]; tipAt = c ? chatList.rowsForTest[c.id] : null; chatList.revealForTest(tipAt) },
                () => hover(tipAt, true),
                () => { log("tip-community", tip()); grab("tip-community") },
                // The community opened from the keyboard: Down from the row
                // above it, then Enter.
                () => {
                    hover(tipAt, false)
                    var c = chatList.communities[0]
                    if (!c) return
                    var nav = chatList.navItems, i = nav.findIndex(x => x.id === c.id)
                    chatList.enterToOpen = true; chatList.forceActiveFocus()
                    chatList.focusId = i > 0 ? nav[i - 1].id : ""
                    chatList.moveFocus(1)
                    log("community-keys", { focus: chatList.focusId === c.id })
                    chatList.openFocused(); chatList.enterToOpen = false
                },
                // Teams' MarkAsRead for the picked community (it's read
                // already here; a failure logs "community read:").
                () => { if (chatList.communities[0]) chatBackend.communityMarkRead(chatList.communities[0].id) },
                () => {}, () => {}, () => {}, () => {}, () => {},
                () => { log("community", { open: chatList.communityOpen, url: communityPage.url, visible: communityPage.visible, host: communityPage.item ? JSON.parse(communityPage.item.hostStateForTest()) : null }); grab("community") },
                () => Qt.quit()
            ]
            if (step < steps.length) steps[step]()
            step++
        }
    },

    // --chatlist-parity-test [--shots=dir] (TASK-0365): the chat list as
    // Teams' (New items, the filter box over the pills with its marks and
    // Clear filter text, the Jump to bar, Quick views' rows and counts, an
    // empty Drafts, New channel's team picker); shots of each, the rows
    // logged. Nothing is changed; quit.
    Timer {
        running: Qt.application.arguments.indexOf("--chatlist-parity-test") >= 0 && backend.signedIn && chatList.chats.length > 0 && chatList.teams.length > 0
        interval: 2500; repeat: true
        property int step: 0
        property var parityWin: null
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "parity-" + n + ".png"))
            const qv = () => (chatList.sections.find(s => s.folder.kind === "QuickViews") || { rows: [] }).rows.map(r => [r.label, r.unread, r.badge])
            const st = step++
            if (st === 0) { rail.current = "chat"; console.warn("PARITY quick views", JSON.stringify(qv()), "followed", chatList.followedCount, chatList.followedUnread, "saved", chatList.savedCount, "mentions", chatList.mentionsUnread) }
            else if (st === 1) shot("list")
            else if (st === 2) { chatList.openNewItemsForTest(); console.warn("PARITY new items", JSON.stringify(chatList.newItems.map(i => i.separator ? "|" : i.label + (i.keys ? " " + i.keys : "")))) }
            else if (st === 3) shot("new-items")
            else if (st === 4) { chatList.newItemsMenuForTest().close(); chatList.openFilter() }
            else if (st === 5) shot("filter-open")
            else if (st === 6) chatList.setFilterTextForTest("ost")
            else if (st === 7) { console.warn("PARITY filtered quick views", JSON.stringify(qv())); shot("filter-ost") }
            else if (st === 8) { chatList.closeFilter(); console.warn("PARITY jump shown", chatList.jumpShown) }
            else if (st === 9) shot("jump")
            else if (st === 10) { chatList.jumpToTeams(); }
            else if (st === 11) { console.warn("PARITY after jump", chatList.jumpShown); shot("jumped") }
            else if (st === 12) chatList.openDrafts()
            else if (st === 13) shot("drafts")
            else if (st === 14) { chatList.draftsOpen = false; chatList.newChannelDialogForTest().startPick() }
            else if (st === 15) shot("new-channel")
            else if (st === 16) chatList.newChannelDialogForTest().openPicker()
            else if (st === 17) shot("new-channel-pick")
            else if (st === 18) { chatList.newChannelDialogForTest().close(); parityWin = window.popOutCore("chat") }
            else if (st === 21) { if (parityWin) parityWin.contentItem.grabToImage(r => r.saveToFile(dir + "parity-chat-window.png")); console.warn("PARITY window", !!parityWin) }
            else if (st === 22) { if (parityWin) parityWin.close(); Qt.quit() }
        }
    }
    ]
}
