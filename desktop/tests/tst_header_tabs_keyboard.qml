// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The conversation header's tabs by keyboard (TASK-1150), as Teams' chat
// header tab list (teamsorder on testpc1, 2026-12-25): one Tab stop; Right
// and Left move the focus along the tabs, "+N" and Add a tab, and Home and
// End to the first tab and to Add a tab, without opening anything; Enter
// and Space open the focused one; Tab leaves the strip, Shift+Tab comes back
// to the tab the focus left. A tab that doesn't fit is reached through
// "+N". Each tab is a page tab named by its label, the strip a page tab
// list. The mouse still opens a tab. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1400
    height: 700

    Ost.Theme { id: theme }
    AppHostBackend { id: appHost }
    // (A work account: Add a tab shows.)
    Backend { id: core }
    QtObject {
        id: chatBackend
        property string currentChatId: root.chat
    }
    Component.onCompleted: { Backends.core = core; Backends.chat = chatBackend; Backends.appHost = appHost }
    readonly property string chat: "19:keys@thread.v2"

    Ost.Conversation { id: pane; width: root.width; height: root.height; chatId: root.chat; chatName: "Keys" }

    function appTab(id, name) {
        return { id: id, name: name, kind: "Extension", app_id: "11111111-2222-3333-4444-555555555555",
                 entity_id: "e-" + id, content_template: "about:blank", menu: [], context_menu: [] }
    }
    /// The tabs' answer; `menus`: tab name -> its menu (the selected tab's
    /// chevron menu).
    function answer(names, channel, menus) {
        return JSON.stringify({ channel: root.chat, kind: channel ? "channel" : "chat", tabs: names.map((n, i) => {
            const t = root.appTab("t" + i, n)
            if (menus && menus[n]) t.menu = menus[n]
            return t
        }) })
    }

    TestCase {
        name: "HeaderTabsKeyboard"
        when: windowShown

        function find(name) {
            const walk = it => {
                if (it.objectName === name) return it
                for (const c of it.children) { const r = walk(c); if (r) return r }
                return null
            }
            return walk(pane)
        }
        function strip() { return find("conversationTabs") }
        function tabItem(name) { return find("conversationTab_" + name) }
        /// The strip's item that has the keyboard focus (a tab, "+N" or Add
        /// a tab), by its accessible name; "" if the focus is elsewhere.
        function focused() {
            const a = root.Window.activeFocusItem
            for (let p = a; p; p = p.parent) {
                if (p === strip()) return a === p ? "(strip)" : a.Accessible.name
            }
            return ""
        }
        /// The chat's tabs (after Teams' own), or a channel's (Posts first).
        function tabsOf(names, channel, menus) {
            pane.isChannel = !!channel
            if (channel) names = ["Posts"].concat(names)
            appHost.channelTabsJson = root.answer(names, channel, menus)
            tryVerify(() => names.every(n => pane.tabNames.indexOf(n) >= 0), 2000, "tabs " + pane.tabNames)
            waitForRendering(pane)
        }
        /// Into the strip as Tab brings the focus there.
        function enter() {
            strip().forceActiveFocus(Qt.TabFocusReason)
            tryVerify(() => focused() !== "" && focused() !== "(strip)", 1000, "the focus is on a tab")
        }

        function init() {
            // (A menu a failed row left open would take the next row's keys.)
            pane.tabStripMenusForTest().forEach(m => m.close())
            pane.width = root.width
            pane.popout = false
            pane.isChannel = false
            appHost.mockCalls = []
            pane.windowTabs = false
            appHost.channelTabsJson = ""
            pane.tab = ""
        }

        function test_the_strip_and_its_tabs_for_a_screen_reader() {
            tabsOf(["Polls", "Site"])
            compare(strip().Accessible.role, Accessible.PageTabList)
            const first = pane.tabLabel(0)
            for (const n of [pane.tabNames[0], "Polls", "Site"]) {
                const t = tabItem(n)
                verify(t, "tab " + n)
                compare(t.Accessible.role, Accessible.PageTab, n)
                compare(t.Accessible.name, pane.tabLabel(pane.tabNames.indexOf(n)), n)
            }
            verify(tabItem(pane.tabNames[0]).Accessible.selected, first + " is selected")
            verify(!tabItem("Polls").Accessible.selected)
            compare(find("conversationAddTab").Accessible.role, Accessible.PageTab)
            compare(find("conversationAddTab").Accessible.name, "Add a tab")
        }

        // Teams: arrows, Home and End move the focus only; the selected tab
        // stays.
        function test_arrows_home_and_end_move_the_focus_only_data() {
            return [{ tag: "chat", popout: false, channel: false }, { tag: "pop-out", popout: true, channel: false },
                    { tag: "channel", popout: false, channel: true }]
        }
        function test_arrows_home_and_end_move_the_focus_only(d) {
            pane.popout = d.popout
            pane.windowTabs = d.popout
            tabsOf(["Polls", "Site"], d.channel)
            const first = pane.tabLabel(0)
            const last = pane.tabNames.length - 1
            enter()
            compare(focused(), first, "Tab lands on the selected tab")
            keyClick(Qt.Key_Right)
            compare(focused(), pane.tabLabel(1))
            compare(pane.tab, "", "Right selects nothing")
            keyClick(Qt.Key_End)
            compare(focused(), "Add a tab", "End: Add a tab, the strip's last")
            keyClick(Qt.Key_Left)
            // Before it "+N" if a tab didn't fit (fonts differ), else the
            // last tab.
            const more = find("conversationTabOverflow")
            compare(focused(), more.visible ? more.Accessible.name : pane.tabLabel(last))
            keyClick(Qt.Key_Home)
            compare(focused(), first)
            compare(pane.tab, "", "nothing selected by the arrows")
            verify(tabItem(pane.tabNames[0]).Accessible.selected)
        }

        function test_enter_and_space_open_the_focused_tab_data() {
            return [{ tag: "chat", channel: false }, { tag: "channel", channel: true }]
        }
        function test_enter_and_space_open_the_focused_tab(d) {
            tabsOf(["Polls", "Site"], d.channel)
            enter()
            keyClick(Qt.Key_Home)
            for (let i = 0; i < pane.tabNames.length && focused() !== "Polls"; i++) keyClick(Qt.Key_Right)
            verify(tabItem("Polls").visible && tabItem("Site").visible, "both fit at " + pane.width)
            compare(focused(), "Polls")
            keyClick(Qt.Key_Return)
            compare(pane.tab, "Polls", "Enter opens it")
            compare(focused(), "Polls", "the focus stays on it")
            verify(tabItem("Polls").Accessible.selected)
            keyClick(Qt.Key_Right)
            compare(focused(), "Site")
            keyClick(Qt.Key_Space)
            compare(pane.tab, "Site", "Space opens it")
        }

        // One Tab stop: Tab leaves the strip; Shift+Tab comes back to the
        // selected tab, not to the one the arrows left (Teams 26334's group
        // chat header, tabs1150 on testpc1, 2026-12-25).
        function test_the_strip_is_one_tab_stop() {
            tabsOf(["Polls", "Site"])
            enter()
            const first = focused()
            keyClick(Qt.Key_Right)
            verify(focused() !== first, "Right moved the focus")
            keyClick(Qt.Key_Tab)
            compare(focused(), "", "Tab leaves the strip")
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            compare(focused(), first, "Shift+Tab back on the selected tab")
            compare(pane.tab, "", "nothing selected on the way")
        }

        // A tab opened from "+N" leaves it: the open tab always shows in the
        // strip, so Tab back in finds it there, and the arrows go round past
        // "+N" (Teams 26334 at 1000 px: Recap under "1 more tabs.", which
        // stays in the arrow order before Add a tab).
        function test_back_in_on_a_tab_opened_from_plus_n() {
            const names = ["Alpha tab", "Bravo tab", "Charlie tab", "Delta tab", "Echo tab", "Foxtrot tab", "Golf tab", "Hotel tab"]
            pane.width = 640
            tabsOf(names)
            const more = find("conversationTabOverflow")
            tryVerify(() => more.visible, 2000, "some tabs are under +N")
            const hidden = pane.tabNames.filter(n => !tabItem(n).visible)
            compare(more.Accessible.role, Accessible.PageTab, "+N is a tab of the list, as Teams'")
            const opened = hidden[hidden.length - 1]
            pane.tab = opened
            tryVerify(() => tabItem(opened).visible, 1000, "the open tab shows in the strip")
            enter()
            compare(focused(), pane.tabLabelOf(opened), "Tab lands on the open tab")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Left)
            compare(focused(), "Add a tab", "round from the first tab to Add a tab")
            keyClick(Qt.Key_Left)
            compare(focused(), more.Accessible.name, "+N before Add a tab")
            // Tab out from "+N". (With a tab other than the chat open, the
            // test's pane has nothing else to take the focus, so Tab comes
            // straight back into the strip: where it lands is what counts.)
            keyClick(Qt.Key_Tab)
            compare(strip().current, tabItem(opened), "Tab out makes the open tab the way back in")
            compare(focused(), pane.tabLabelOf(opened), "back on the open tab, not on +N")
            compare(pane.tab, opened)
        }

        // Teams' arrows go round at either end of the strip: Left on the
        // first tab to Add a tab, Right on Add a tab to the first tab.
        function test_the_arrows_go_round_at_the_ends_data() {
            return [{ tag: "chat", channel: false }, { tag: "channel", channel: true }]
        }
        function test_the_arrows_go_round_at_the_ends(d) {
            tabsOf(["Polls", "Site"], d.channel)
            const first = pane.tabLabel(0)
            enter()
            compare(focused(), first)
            keyClick(Qt.Key_Left)
            compare(focused(), "Add a tab", "Left on the first tab: round to Add a tab")
            keyClick(Qt.Key_Right)
            compare(focused(), first, "Right on Add a tab: round to the first tab")
            compare(pane.tab, "", "nothing selected by going round")
        }

        // A tab that doesn't fit: "+N" in the order, Enter opens its menu,
        // and the menu's keys open the tab. Which tabs fit depends on the
        // width and the fonts (CI's put Teams' own Storyline under "+N" at
        // 640 too), so the hidden ones are read from the whole strip, at
        // three widths.
        function test_a_tab_under_plus_n_is_reached_data() {
            return [{ tag: "640", width: 640 }, { tag: "720", width: 720 }, { tag: "800", width: 800 }]
        }
        function test_a_tab_under_plus_n_is_reached(d) {
            const names = ["Alpha tab", "Bravo tab", "Charlie tab", "Delta tab", "Echo tab", "Foxtrot tab", "Golf tab", "Hotel tab"]
            pane.width = d.width
            tabsOf(names)
            const more = find("conversationTabOverflow")
            tryVerify(() => more.visible, 2000, "some tabs are under +N")
            // The tabs that don't fit, in the strip's order: Teams' own and
            // the chat's.
            const hidden = pane.tabNames.filter(n => !tabItem(n).visible)
            verify(hidden.length > 1, "two or more under +N: " + hidden)
            enter()
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Left)
            compare(focused(), more.Accessible.name, "+N comes before Add a tab")
            keyClick(Qt.Key_Return)
            tryVerify(() => pane.tab === "" && root.Window.activeFocusItem && focused() === "", 1000, "the menu has the keys")
            const menu = pane.tabStripMenusForTest()[1]
            compare(menu.items.map(e => e.label), hidden.map(n => pane.tabLabelOf(n)),
                    "+N lists the tabs that don't fit, in the strip's order")
            compare(menu.current, 0, "opened by keyboard, its first entry has the outline")
            // Down to the second, Enter opens it.
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryCompare(pane, "tab", hidden[1])
            verify(tabItem(hidden[1]).visible, "the opened tab shows in the strip")
        }

        /// The open menu that has the keys (a MenuPopup's row has the focus),
        /// or null.
        function menuWithKeys() {
            return pane.tabStripMenusForTest().find(m => m.opened && m.keysHere) || null
        }
        /// Escape closes the menu with the keys; the focus is back on `name`.
        function escapeBackTo(name) {
            keyClick(Qt.Key_Escape)
            tryVerify(() => menuWithKeys() === null, 1000, "Escape closes the menu")
            tryCompare(this, "focusedNow", name)
        }
        property string focusedNow: ""
        Timer { interval: 10; repeat: true; running: true; onTriggered: parent.focusedNow = parent.focused() }

        // The selected tab's menu (its chevron) opens by Enter with the
        // keyboard's outline; Down + Enter picks; Escape gives the focus
        // back to the tab.
        function test_a_tabs_menu_by_keyboard() {
            tabsOf(["Polls", "Site"], false, { Polls: [{ key: "copyLink", label: "Copy link to tab", enabled: true }] })
            mouseClick(tabItem("Polls"))
            compare(pane.tab, "Polls")
            enter()
            compare(focused(), "Polls")
            keyClick(Qt.Key_Return)
            tryVerify(() => menuWithKeys() !== null, 1000, "Enter opens the tab's menu")
            verify(menuWithKeys().focusRing, "with the keyboard's outline")
            escapeBackTo("Polls")
            keyClick(Qt.Key_Return)
            tryVerify(() => menuWithKeys() !== null, 1000)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => appHost.mockCalls.some(c => c[0] === "copyTabLink"), 1000, "Down + Enter picks: " + JSON.stringify(appHost.mockCalls))
        }

        // "+N" and a channel's Add a tab: Escape closes their menu and the
        // focus is back on them.
        function test_escape_closes_the_strips_menus() {
            const names = ["Alpha tab", "Bravo tab", "Charlie tab", "Delta tab", "Echo tab", "Foxtrot tab", "Golf tab", "Hotel tab"]
            pane.width = 640
            tabsOf(names, true)
            const more = find("conversationTabOverflow")
            tryVerify(() => more.visible, 2000, "some tabs are under +N")
            enter()
            keyClick(Qt.Key_End)
            compare(focused(), "Add a tab")
            keyClick(Qt.Key_Return)
            tryVerify(() => menuWithKeys() !== null, 1000, "Add a tab's menu")
            verify(menuWithKeys().focusRing)
            escapeBackTo("Add a tab")
            keyClick(Qt.Key_Left)
            compare(focused(), more.Accessible.name)
            keyClick(Qt.Key_Return)
            tryVerify(() => menuWithKeys() !== null, 1000, "+N's menu")
            verify(menuWithKeys().focusRing)
            escapeBackTo(more.Accessible.name)
        }

        // A tab opened by the mouse is where Tab lands in the strip.
        function test_tab_lands_on_the_selected_tab() {
            tabsOf(["Polls", "Site"])
            mouseClick(tabItem("Site"))
            compare(pane.tab, "Site")
            enter()
            compare(focused(), "Site")
        }

        // The mouse is as before.
        function test_a_click_still_opens_a_tab() {
            tabsOf(["Polls", "Site"])
            mouseClick(tabItem("Polls"))
            compare(pane.tab, "Polls")
        }
    }
}
