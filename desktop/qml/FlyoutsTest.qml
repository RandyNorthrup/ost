// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest

// --flyouts-test (TASK-0404): menus and flyouts as Teams' (C-07..C-11),
// with real pointer and key events. First MenuPopup's Fluent placement as
// a function (below-start, top-start when it doesn't fit below, end-aligned
// at the window's right, kept in the window) and on a test button near the
// window's bottom and top; a menu closing when its view is hidden (not when
// its hover button hides); the title bar's Settings and more and profile
// flyout (take the keyboard, Esc closes them, a click elsewhere closes them,
// a click on the button toggles). Then, signed in: a channel row's ···
// (takes the keyboard without opening the channel, Teams' row items, under
// or above its button, Esc closes it), switching apps (the menu closes, the
// keyboard goes into Calendar), an event's card (takes the keyboard, Esc
// closes it, the keyboard back on its event), back to Chat (the keyboard in
// the chat list), and a chat row's ··· near the list's bottom (above its
// button, every row in the window). FLYOUTS ok / FAIL lines, then
// "FLYOUTS done, failures: N". With --shots=<dir>: flyouts-*.png.
Item {
    id: root
    property var win
    // The window's views by name (HarnessTests.qml).
    property var refs
    property int step: 0
    property var fails: []
    property string chanId: ""
    property string chatId: ""
    property string selectedBefore: ""
    property var tile: null
    property int waits: 0
    readonly property string shotDir: (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "").slice(8)
    function check(name, ok) {
        console.warn("FLYOUTS", ok ? "ok  " : "FAIL", name)
        if (ok) return
        fails.push(name)
        console.warn("FLYOUTS   window active:", win.active, "focus:", String(win.activeFocusItem))
    }
    // --flyouts-hold=<ms>: wait that long at each picture, with the menu
    // open on screen (a window grab leaves popups out), for a screenshot.
    readonly property int hold: parseInt((Qt.application.arguments.find(a => a.startsWith("--flyouts-hold=")) || "=0").split("=")[1]) || 0
    property real resumeAt: 0
    property int pendingKey: 0
    function shot(n) {
        if (shotDir) win.contentItem.grabToImage(r => r.saveToFile(shotDir + "/flyouts-" + n + ".png"))
        if (hold > 0) { console.warn("FLYOUTS hold", n); resumeAt = Date.now() + hold }
    }
    function within(item, outer) { for (let p = item; p; p = p.parent) if (p === outer) return true; return false }
    // A popup's surface and an item in the window's coordinates.
    function rectOf(item) { const p = item.mapToItem(null, 0, 0); return { x: p.x, y: p.y, w: item.width, h: item.height } }
    function menuRect(m) { return rectOf(m.contentItem.parent) }
    function near(a, b) { return Math.abs(a - b) <= 1.01 }
    function same(f, x, y, above) { return near(f.x, x) && near(f.y, y) && f.above === above }
    // Items under `item` that pass `pred` (the calendar's event tiles).
    function find(item, pred) {
        if (!item) return null
        if (pred(item)) return item
        for (const c of item.children) { const r = find(c, pred); if (r) return r }
        return null
    }
    TestCase { id: t; when: false; name: "flyouts" }
    // A channel row of the chat list (its rows are made again as the
    // teams load, so it's looked up each time).
    function chanRow(pred) { return find(refs.kChatList, it => it.channel !== undefined && it.moreForTest !== undefined && it.visible && !!it.channel && pred(it)) }
    // The chat list scrolled to its end (the teams and their channels).
    function listToEnd() {
        const cl = refs.kChatList
        cl.jumpToTeams()
        const f = find(cl, it => it.contentHeight !== undefined && it.contentY !== undefined && it.height > 200 && it.contentHeight > it.height)
        if (f) f.contentY = f.contentHeight - f.height
    }
    Component.onCompleted: console.warn("FLYOUTS loaded")

    // A button and its menu, moved to the window's bottom and top.
    Rectangle {
        id: tbtn
        parent: root.win ? root.win.contentItem : root
        x: 420; y: 150; width: 24; height: 24; color: "transparent"
        MenuPopup {
            id: tmenu
            items: [{ label: "Alpha" }, { label: "Bravo" }, { separator: true }, { label: "Charlie" }, { label: "Delta" }, { label: "Echo" }, { label: "Foxtrot" }]
        }
    }
    // A view with a hover-style button in it, and that button's menu.
    Item {
        id: view
        parent: root.win ? root.win.contentItem : root
        x: 480; y: 150; width: 200; height: 60
        Rectangle {
            id: vbtn
            width: 24; height: 24; color: "transparent"
            MenuPopup { id: vmenu; items: [{ label: "One" }, { label: "Two" }] }
        }
    }

    Timer {
        interval: 300; repeat: true; running: !!root.win
        onTriggered: {
            if (Date.now() < root.resumeAt) return
            // (A key held back while the picture was taken.)
            if (root.pendingKey) { t.keyClick(root.pendingKey); root.pendingKey = 0; return }
            const w = root.win, s = root.step++
            const k = key => { if (Date.now() < root.resumeAt) root.pendingKey = key; else t.keyClick(key) }
            const tb = root.refs.kTitleBar, cl = root.refs.kChatList
            if (s === 0) {
                w.requestActivate()
                // Fluent's placement (the overlay 1000 x 700, a 24 px button).
                const b = (x, y) => ({ x: x, y: y, w: 24, h: 24 })
                root.check("placement: below-start when it fits", root.same(tmenu.fluentPlace(b(100, 100), 200, 300, 1000, 700), 100, 124, false))
                root.check("placement: top-start when it fits above only (its bottom at the button's top)", root.same(tmenu.fluentPlace(b(100, 600), 200, 300, 1000, 700), 100, 300, true))
                root.check("placement: neither fits: kept in the window, ending at its bottom", root.same(tmenu.fluentPlace(b(100, 250), 200, 500, 1000, 700), 100, 200, false))
                root.check("placement: past the window's right: its end at the button's end", root.same(tmenu.fluentPlace(b(900, 100), 200, 300, 1000, 700), 724, 124, false))
                root.check("placement: wider than the room either way: at the window's left", root.same(tmenu.fluentPlace(b(50, 100), 1200, 300, 1000, 700), 0, 124, false))
                root.check("placement: at a point near the bottom: above the point", root.same(tmenu.fluentPlace({ x: 500, y: 650, w: 0, h: 0 }, 200, 300, 1000, 700), 500, 350, true))
                tbtn.y = w.contentItem.height - 40
                tmenu.openFor(tbtn)
            }
            else if (s === 1) {
                const r = root.menuRect(tmenu), bt = root.rectOf(tbtn)
                root.check("a menu that doesn't fit below its button opens above it (C-07)", tmenu.opened && root.near(r.y + r.h, bt.y) && root.near(r.x, bt.x))
                root.check("it takes the keyboard on its first row", !!w.activeFocusItem && tmenu.owns(w.activeFocusItem) && tmenu.current === 0)
                root.shot("above")
                k(Qt.Key_Escape)
            }
            else if (s === 2) {
                root.check("Esc closes it", !tmenu.opened)
                tbtn.y = 150
                tmenu.openFor(tbtn)
            }
            else if (s === 3) {
                const r = root.menuRect(tmenu), bt = root.rectOf(tbtn)
                root.check("a menu that fits opens under its button, start-aligned (C-08)", tmenu.opened && root.near(r.y, bt.y + bt.h) && root.near(r.x, bt.x))
                tmenu.close()
                vmenu.openFor(vbtn)
            }
            else if (s === 4) {
                root.check("the view's menu is open", vmenu.opened)
                vbtn.visible = false
            }
            else if (s === 5) {
                root.check("its button hiding itself (a hover button) leaves the menu open", vmenu.opened)
                vbtn.visible = true
            }
            else if (s === 6) { view.visible = false }
            else if (s === 7) {
                root.check("its view hidden (switching apps), the menu closes (C-10)", !vmenu.opened)
                view.visible = true
                t.mouseClick(tb.moreButtonForTest)
            }
            // Settings and more (C-11).
            else if (s === 8) {
                const f = tb.settingsFlyoutForTest
                root.check("Settings and more opens and takes the keyboard", f.visible && f.activeFocus)
                root.shot("settings-more")
                k(Qt.Key_Escape)
            }
            else if (s === 9) {
                root.check("Settings and more: Esc closes it (C-11)", !tb.settingsFlyoutForTest.visible)
                t.mouseClick(tb.moreButtonForTest)
            }
            else if (s === 10) {
                root.check("Settings and more opens again", tb.settingsFlyoutForTest.visible)
                t.mouseClick(w.contentItem, w.contentItem.width / 2, w.contentItem.height - 60)
            }
            else if (s === 11) {
                root.check("Settings and more: a click elsewhere closes it (C-11)", !tb.settingsFlyoutForTest.visible)
                t.mouseClick(tb.moreButtonForTest)
            }
            else if (s === 12) { t.mouseClick(tb.moreButtonForTest) }
            else if (s === 13) {
                root.check("Settings and more: its button opens and then closes it", !tb.settingsFlyoutForTest.visible)
                t.mouseMove(w.contentItem, w.contentItem.width / 2, w.contentItem.height - 60)
                t.mouseClick(tb.profileButtonForTest)
            }
            // The profile flyout (C-11).
            else if (s === 14) {
                const f = tb.profileFlyoutForTest
                root.check("the profile flyout opens and takes the keyboard", f.visible && f.activeFocus)
                root.shot("profile")
                k(Qt.Key_Escape)
            }
            else if (s === 15) {
                root.check("the profile flyout: Esc closes it (C-11)", !tb.profileFlyoutForTest.visible)
                t.mouseClick(tb.profileButtonForTest)
            }
            else if (s === 16) {
                root.check("the profile flyout opens again", tb.profileFlyoutForTest.visible)
                t.mouseClick(w.contentItem, w.contentItem.width / 2, w.contentItem.height - 60)
            }
            else if (s === 17) {
                root.check("the profile flyout: a click elsewhere closes it (C-11)", !tb.profileFlyoutForTest.visible)
                t.mouseClick(tb.profileButtonForTest)
            }
            else if (s === 18) { t.mouseClick(tb.profileButtonForTest) }
            else if (s === 19) {
                if (root.waits === 0) root.check("the profile flyout: its button opens and then closes it", !tb.profileFlyoutForTest.visible)
                if (!root.refs.backendReady) { if (++root.waits < 100) { root.step--; return } console.warn("FLYOUTS not signed in: the chat list's checks skipped"); root.step = 150; return }
                root.waits = 0
                root.refs.kRail.current = "chat"
                root.listToEnd()
            }
            // (Let the teams section settle: its rows are made again as it
            // loads.)
            else if (s === 20 && root.waits < 10) { root.waits++; root.step--; return }
            // A channel row's ··· (C-09, C-10, C-08).
            else if (s === 20) {
                const lh = w.contentItem.height
                const row = root.chanRow(r => { const p = root.rectOf(r); return p.y > 80 && p.y + p.h < lh - 20 })
                if (!row) {
                    // (Scrolled again as the list fills in.)
                    if (++root.waits < 130) { if (root.waits % 10 === 0) root.listToEnd(); root.step--; return }
                    root.check("a channel row in view", false); root.waits = 0; root.step = 27; return
                }
                root.chanId = row.channel.id
                root.selectedBefore = cl.currentId
                t.mouseMove(row, 40, 14)
            }
            else if (s === 21) { const b = root.chanRow(r => r.channel.id === root.chanId).moreForTest; t.mouseMove(b); t.mouseClick(b) }
            else if (s === 22) {
                const cm = cl.channelMenuForTest(), m = cm.menu, keys = m.items.map(i => i.key || "-")
                const r = root.menuRect(m), bt = root.rectOf(root.chanRow(r => r.channel.id === root.chanId).moreForTest)
                root.check("a channel row's ··· opens its menu on the first row, with the keyboard (C-10)", m.opened && !!w.activeFocusItem && m.owns(w.activeFocusItem) && m.current === 0)
                root.check("...without opening the channel", cl.currentId === root.selectedBefore)
                root.check("Teams' row items: no See new posts or Recommend; Open in new window, Mark as read/unread, Manage notifications, Move to section, Copy link, Get email address, Workflows (C-09)",
                           !keys.some(k => ["top", "bottom", "recommend", "unrecommend"].indexOf(k) >= 0)
                           && ["window", "notify", "move", "link", "email", "workflows"].every(k => keys.indexOf(k) >= 0)
                           && (keys.indexOf("read") >= 0 || keys.indexOf("unread") >= 0) && keys[0] === "window")
                root.check("under its ··· or above it, start-aligned, in the window (C-07, C-08)", root.near(r.x, bt.x) && (root.near(r.y, bt.y + bt.h) || root.near(r.y + r.h, bt.y)) && r.y >= 0 && r.y + r.h <= w.contentItem.height + 1)
                console.warn("FLYOUTS channel row items", JSON.stringify(m.items.map(i => i.label || "-")), "open", m.opened, "menu", JSON.stringify(r), "button", JSON.stringify(bt), String(w.activeFocusItem))
                root.shot("channel-row")
                k(Qt.Key_Escape)
            }
            else if (s === 23) {
                root.check("Esc closes the channel row's menu (C-10)", !cl.channelMenuForTest().menu.opened)
                t.mouseMove(root.chanRow(r => r.channel.id === root.chanId), 40, 14)
            }
            else if (s === 24) { const b = root.chanRow(r => r.channel.id === root.chanId).moreForTest; t.mouseMove(b); t.mouseClick(b) }
            else if (s === 25) {
                root.check("the channel row's menu opens again", cl.channelMenuForTest().menu.opened)
                root.refs.kRail.current = "calendar"
            }
            else if (s === 26) {
                root.check("switching apps closes it (C-10)", !cl.channelMenuForTest().menu.opened)
                root.check("switching to Calendar moves the keyboard into it (C-10)", root.within(w.activeFocusItem, root.refs.kCalendar))
                root.waits = 0
            }
            // An event's card (C-10).
            else if (s === 27) {
                if (root.refs.kRail.current !== "calendar") root.refs.kRail.current = "calendar"
                const cv = root.refs.kCalendar
                const tile = root.find(cv, it => it.visible && it.ev !== undefined && !!it.ev && !!it.ev.id && it.width > 20 && it.height > 10 && (() => { const p = root.rectOf(it); return p.y > 220 && p.y + 20 < w.contentItem.height && p.x > 0 })())
                if (!tile) { if (++root.waits < 100) { root.step--; return } root.check("an event in view", false); root.step = 31; return }
                root.tile = tile
                console.warn("FLYOUTS tile", JSON.stringify(root.rectOf(tile)), tile.ev.subject)
                t.mouseMove(tile, tile.width / 2, Math.min(10, tile.height / 2))
                t.mouseClick(tile, tile.width / 2, Math.min(10, tile.height / 2))
            }
            else if (s === 28) {
                const d = root.refs.kCalendar.detailsForTest
                root.check("an event's card takes the keyboard (C-10)", d.opened && root.within(w.activeFocusItem, d.contentItem.parent))
                console.warn("FLYOUTS card", d.opened, String(w.activeFocusItem), root.tile && root.tile.ev ? root.tile.ev.subject : "-", String(root.tile))
                root.shot("event-card")
                k(Qt.Key_Escape)
            }
            else if (s === 29) {
                root.check("Esc closes the event's card (C-10)", !root.refs.kCalendar.detailsForTest.opened)
                root.check("...the keyboard back on its event (Teams)", !!root.tile && root.tile.activeFocus)
                root.refs.kRail.current = "chat"
            }
            else if (s === 30) { root.check("switching to Chat moves the keyboard into the chat list (Teams)", root.within(w.activeFocusItem, cl)) }
            // A chat row's ··· near the list's bottom (C-07).
            else if (s === 31) {
                if (root.refs.kRail.current !== "chat") root.refs.kRail.current = "chat"
                const lh = w.contentItem.height
                const rows = Object.keys(cl.rowsForTest).map(i => cl.rowsForTest[i]).filter(r => r && r.chat && r.visible && r.moreForTest)
                    .map(r => ({ r: r, p: root.rectOf(r) })).filter(o => o.p.y > 80 && o.p.y + o.p.h < lh - 4)
                rows.sort((a, b) => b.p.y - a.p.y)
                if (!rows.length) { root.check("a chat row in view", false); root.step = 150; return }
                root.chatId = rows[0].r.chat.id
                t.mouseMove(rows[0].r, 40, 14)
            }
            else if (s === 32) { const b = cl.rowsForTest[root.chatId].moreForTest; t.mouseMove(b); t.mouseClick(b) }
            else if (s === 33) {
                const m = cl.rowsForTest[root.chatId].menu(), r = root.menuRect(m), bt = root.rectOf(cl.rowsForTest[root.chatId].moreForTest)
                const lh = w.contentItem.height
                const below = bt.y + bt.h + r.h <= lh
                root.check("the bottom chat row's ··· menu: " + (below ? "under its button" : "above its button") + ", start-aligned, every row in the window (C-07, C-08)",
                           m.opened && root.near(r.x, bt.x) && (below ? root.near(r.y, bt.y + bt.h) : root.near(r.y + r.h, bt.y)) && r.y >= 0 && r.y + r.h <= lh + 1)
                root.check("...with the keyboard", !!w.activeFocusItem && m.owns(w.activeFocusItem))
                root.shot("chat-row-bottom")
                k(Qt.Key_Escape)
            }
            else if (s === 34) {
                root.check("Esc closes the chat row's menu", !cl.rowsForTest[root.chatId].menu().opened)
                root.step = 150
            }
            else if (s > 150) { console.warn("FLYOUTS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
        }
    }
}
