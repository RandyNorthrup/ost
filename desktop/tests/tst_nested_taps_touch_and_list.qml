// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Nested TapHandlers in ChatList, CallsView, and EffectTile (TASK-1235):
// - ChatList ReorderButtons (3415 -> 2734, 3357, 3465) inside chat/channel/team rows
// - ChatList SectionHeader See read and More inside toggle
// - CallsView call history row More and Call inside openDetails
// - EffectTile Blur chevron and upload More inside picked()
// Tests both mouse (hovered & unhovered) and real touch events where HoverHandler
// guards previously broke without hover. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
    }

    NestedTapCase {
        name: "NestedTapsTouchAndList"

        function touchTap(item, x, y) {
            const t = touchEvent(item)
            t.press(0, item, x, y)
            t.commit()
            t.release(0, item, x, y)
            t.commit()
        }

        function test_chat_list_reorder_buttons_do_not_open_chat_channel_or_toggle_team() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChatList.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const chats = [
                { id: "19:c1@thread.v2", name: "Chat One", title: "Chat One", kind: "group", time: "2026-12-23T10:01:00Z", unread: false, preview: "Hi" },
                { id: "19:c2@thread.v2", name: "Chat Two", title: "Chat Two", kind: "group", time: "2026-12-23T10:00:00Z", unread: false, preview: "Yo" }
            ]
            const teams = [
                { id: "t1", name: "Alpha Team", thread_id: "19:t1@thread.tacv2", channels: [
                    { id: "19:ch1@thread.tacv2", name: "General", shown: true },
                    { id: "19:ch2@thread.tacv2", name: "Random", shown: true }
                ] },
                { id: "t2", name: "Beta Team", thread_id: "19:t2@thread.tacv2", channels: [
                    { id: "19:ch3@thread.tacv2", name: "General", shown: true }
                ] }
            ]
            chatBackend.foldersJson = JSON.stringify({ folders: [
                { id: "fav", kind: "Favorites", title: "Favorites", expanded: true, sort: "UserDefinedCustomOrder", items: ["19:c1@thread.v2", "19:c2@thread.v2", "19:ch1@thread.tacv2"] },
                { id: "chats", kind: "RecentChats", title: "Chats", expanded: true, items: [] },
                { id: "teams", kind: "TeamsAndChannels", title: "Teams and channels", expanded: true, items: [] }
            ] })
            const l = createTemporaryObject(c, top, { width: 420, height: 900, chats: chats, teams: teams })
            verify(l)
            let openedIds = []
            l.chatSelected.connect((id, _name) => openedIds.push(id))
            tryVerify(() => !!l.rowsForTest["19:c1@thread.v2"] && !!l.rowsForTest["19:ch1@thread.tacv2"] && !!l.rowsForTest["team:t1"], 3000, "rows rendered")
            waitForRendering(l)

            // 1. ChatRow: Move Down reorders without opening chat.
            const chatRow = l.rowsForTest["19:c1@thread.v2"]
            l.startReorder("fav", "19:c1@thread.v2")
            let upBtn = null, downBtn = null
            tryVerify(() => {
                upBtn = find(chatRow, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Move Up")
                downBtn = find(chatRow, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Move Down")
                return !!upBtn && !!downBtn && upBtn.activeFocus
            }, 2000, "ChatRow Move Up/Down ready")
            openedIds = []
            chatBackend.mockCalls = []
            mouseClick(downBtn, downBtn.width / 2, downBtn.height / 2)
            compare(openedIds.length, 0, "Move Down on ChatRow must not also open the chat")
            verify(chatBackend.mockCalls.some(x => x[0] === "folderAction"), "Move Down sent folderAction")

            // Keyboard Return and Space on Move Down reorder without opening chat.
            openedIds = []
            chatBackend.mockCalls = []
            downBtn.forceActiveFocus()
            verify(downBtn.activeFocus, "Move Down focused")
            keyClick(Qt.Key_Return)
            compare(openedIds.length, 0, "Return on Move Down does not open chat")
            verify(chatBackend.mockCalls.some(x => x[0] === "folderAction"), "Return on Move Down reordered")
            chatBackend.mockCalls = []
            downBtn.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(openedIds.length, 0, "Space on Move Down does not open chat")
            verify(chatBackend.mockCalls.some(x => x[0] === "folderAction"), "Space on Move Down reordered")

            // Double click, long press, and drag away on Move Down do not open chat.
            openedIds = []
            mouseDoubleClickSequence(downBtn, downBtn.width / 2, downBtn.height / 2)
            compare(openedIds.length, 0, "double click on Move Down does not open chat")
            chatBackend.mockCalls = []
            longPress(downBtn, downBtn.width / 2, downBtn.height / 2)
            compare(openedIds.length, 0); compare(chatBackend.mockCalls.filter(x => x[0] === "folderAction").length, 0)
            dragAway(downBtn, downBtn.width / 2, downBtn.height / 2, -100, 0)
            compare(openedIds.length, 0); compare(chatBackend.mockCalls.filter(x => x[0] === "folderAction").length, 0)

            // Outer ChatRow click beside ReorderButtons still opens chat.
            l.stopReorder()
            mouseClick(chatRow, 80, chatRow.height / 2)
            compare(openedIds, ["19:c1@thread.v2"], "clicking ChatRow beside buttons opens chat once")

            // 2. ChannelRow: Move Up reorders without opening channel.
            const chRow = l.rowsForTest[l.channelNavId("19:ch1@thread.tacv2", l.favoritesFolder)]
            verify(chRow, "Favorites ChannelRow")
            l.startReorder("fav", "19:ch1@thread.tacv2")
            let chUp = null
            tryVerify(() => !!(chUp = find(chRow, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Move Up")), 2000, "ChannelRow Move Up")
            openedIds = []
            chatBackend.mockCalls = []
            mouseClick(chUp, chUp.width / 2, chUp.height / 2)
            compare(openedIds.length, 0, "Move Up on ChannelRow must not also open the channel")
            verify(chatBackend.mockCalls.some(x => x[0] === "folderAction"), "Move Up on ChannelRow sent folderAction")
            l.stopReorder()
            mouseClick(chRow, 80, chRow.height / 2)
            compare(openedIds, ["19:ch1@thread.tacv2"], "clicking ChannelRow beside buttons opens channel once")

            // 3. TeamRows: Move Down reorders without collapsing/expanding the team.
            const teamRow = l.rowsForTest["team:t1"]
            const openBefore = l.teamOpen(teams[0])
            l.startReorder("teams", "19:t1@thread.tacv2")
            let tDown = null
            tryVerify(() => !!(tDown = find(teamRow, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Move Down")), 2000, "TeamRows Move Down")
            chatBackend.mockCalls = []
            mouseClick(tDown, tDown.width / 2, tDown.height / 2)
            compare(l.teamOpen(teams[0]), openBefore, "Move Down on TeamRows must not toggle team expansion")
            verify(chatBackend.mockCalls.some(x => x[0] === "reorderTeams"), "Move Down on TeamRows sent reorderTeams")
            l.stopReorder()
            mouseClick(teamRow, 80, teamRow.height / 2)
            compare(l.teamOpen(teams[0]), !openBefore, "clicking TeamRows beside buttons toggles expansion")
        }

        function test_chat_list_section_header_buttons_do_not_toggle_section_without_hover() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChatList.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const chats = [{ id: "19:c1@thread.v2", name: "Chat One", title: "Chat One", kind: "group", time: "2026-12-23T10:01:00Z", unread: false, preview: "Hi" }]
            chatBackend.foldersJson = JSON.stringify({ folders: [
                { id: "chats", kind: "RecentChats", title: "Chats", expanded: true, view: "UnreadOnly", items: [] }
            ] })
            const l = createTemporaryObject(c, top, { width: 420, height: 900, chats: chats, teams: [] })
            verify(l)
            let sh = null
            tryVerify(() => !!(sh = l.rowsForTest["sec:chats"]), 3000, "Chats SectionHeader")
            waitForRendering(l)

            // Show buttons via keyboard focus without hovering mouse over them (touch / unhovered state).
            mouseMove(top, 2, 2)
            l.forceActiveFocus()
            l.keyboardNav = true
            l.focusId = sh.navId
            let moreBtn = null, seeReadBtn = null
            tryVerify(() => {
                moreBtn = find(sh, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "More section options")
                seeReadBtn = find(sh, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "See read")
                return !!moreBtn && !!seeReadBtn
            }, 2000, "SectionHeader buttons shown without hover")

            let toggles = 0, seeReads = 0, menus = 0
            sh.toggled.connect(() => toggles++)
            sh.seeReadRequested.connect(() => seeReads++)
            sh.menuRequested.connect(() => menus++)

            // Unhovered mouse click on See read must not toggle the section.
            mouseClick(seeReadBtn, seeReadBtn.width / 2, seeReadBtn.height / 2)
            compare(seeReads, 1, "See read fired once")
            compare(toggles, 0, "See read click without hover must not toggle section")
            keyClick(Qt.Key_Escape)

            // Touch tap on See read must not toggle the section.
            mouseMove(top, 2, 2)
            l.forceActiveFocus(); l.keyboardNav = true; l.focusId = sh.navId
            touchTap(seeReadBtn, seeReadBtn.width / 2, seeReadBtn.height / 2)
            compare(seeReads, 2, "See read touch tap fired once")
            compare(toggles, 0, "See read touch tap must not toggle section")
            keyClick(Qt.Key_Escape)

            // Unhovered mouse click on More section options must not toggle the section.
            mouseMove(top, 2, 2)
            l.forceActiveFocus(); l.keyboardNav = true; l.focusId = sh.navId
            mouseClick(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(menus, 1, "More section options fired once")
            compare(toggles, 0, "More section options click without hover must not toggle section")
            keyClick(Qt.Key_Escape)

            // Touch tap on More section options must not toggle the section.
            mouseMove(top, 2, 2)
            l.forceActiveFocus(); l.keyboardNav = true; l.focusId = sh.navId
            touchTap(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(menus, 2, "More section options touch tap fired once")
            compare(toggles, 0, "More section options touch tap must not toggle section")
            keyClick(Qt.Key_Escape)

            // Keyboard Menu key on focused SectionHeader opens menu without toggling.
            mouseMove(top, 2, 2)
            l.forceActiveFocus(); l.keyboardNav = true; l.focusId = sh.navId
            keyClick(Qt.Key_Menu)
            compare(menus, 3, "Menu key opened section menu once")
            compare(toggles, 0, "Menu key must not toggle section")
            keyClick(Qt.Key_Escape)

            // Double click (with pointer on button), long press, and drag away on buttons do not toggle.
            mouseMove(seeReadBtn, seeReadBtn.width / 2, seeReadBtn.height / 2)
            mouseDoubleClickSequence(seeReadBtn, seeReadBtn.width / 2, seeReadBtn.height / 2)
            compare(toggles, 0, "double click on See read must not toggle")
            keyClick(Qt.Key_Escape)
            mouseMove(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            mouseDoubleClickSequence(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(toggles, 0, "double click on More must not toggle")
            keyClick(Qt.Key_Escape)
            mouseMove(top, 2, 2)
            l.forceActiveFocus(); l.keyboardNav = true; l.focusId = sh.navId
            longPress(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(toggles, 0)
            dragAway(moreBtn, moreBtn.width / 2, moreBtn.height / 2, -100, 0)
            compare(toggles, 0)

            // Clicking SectionHeader beside buttons toggles once.
            mouseClick(sh, 60, sh.height / 2)
            compare(toggles, 1, "clicking SectionHeader beside buttons toggles section once")
        }

        Component {
            id: callsViewComp
            Ost.CallsView { width: 1200; height: 800; myMri: "8:orgid:me" }
        }

        function test_calls_view_more_and_call_do_not_open_details_without_hover() {
            const cv = createTemporaryObject(callsViewComp, top, {
                calls: [{
                    message_id: "call1", peer_mri: "8:orgid:ann", peer_name: "Ann Lee",
                    direction: "missed", is_group: false, start_time: "2026-12-20T10:00:00Z", duration: 0, unread: true
                }]
            })
            verify(cv)
            let row = null
            tryVerify(() => !!(row = find(cv, i => i.visible && i.Accessible.role === Accessible.ListItem && String(i.Accessible.name).indexOf("Ann Lee") >= 0 && i.width > 0)), 3000, "call history row")
            waitForRendering(cv)

            // Reveal More and Call via testHover without mouse hover over the buttons (simulates touch / unhovered).
            mouseMove(top, 2, 2)
            cv.testHover = 0
            let moreBtn = null, callBtn = null
            tryVerify(() => {
                moreBtn = find(row, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "More actions")
                callBtn = find(row, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Call Ann Lee")
                return !!moreBtn && !!callBtn
            }, 2000, "More and Call buttons shown")

            let callsStarted = 0
            cv.callPerson.connect(() => callsStarted++)

            // Unhovered click on More must not open Details.
            mouseClick(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(cv.selectedId, "", "More click without hover must not also open Details")
            keyClick(Qt.Key_Escape)

            // Unhovered click on Call calls back once and must not open Details.
            mouseMove(top, 2, 2)
            mouseClick(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(callsStarted, 1, "Call button started call once")
            compare(cv.selectedId, "", "Call click without hover must not also open Details")

            // Touch tap on Call calls back once and must not open Details.
            mouseMove(top, 2, 2)
            touchTap(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(callsStarted, 2, "Call touch tap started call once")
            compare(cv.selectedId, "", "Call touch tap must not open Details")

            // Double click, long press, drag away on Call do not open Details.
            callsStarted = 0
            mouseDoubleClickSequence(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(cv.selectedId, "", "double-click on Call must not open Details")
            callsStarted = 0
            longPress(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(callsStarted, 0); compare(cv.selectedId, "")
            dragAway(callBtn, callBtn.width / 2, callBtn.height / 2, -120, 0)
            compare(callsStarted, 0); compare(cv.selectedId, "")

            // Clicking the row beside More/Call opens Details once.
            mouseClick(row, 80, row.height / 2)
            compare(cv.selectedId, "call1", "clicking row beside buttons opens Details")
        }

        function test_effect_tile_blur_chevron_and_more_do_not_pick_without_hover() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/EffectTile.qml"))
            compare(c.status, Component.Ready, c.errorString())

            // 1. Blur tile chevron: always visible, click without prior hover must not pick().
            const blur = createTemporaryObject(c, top, { x: 40, y: 40, kind: "blur", label: "Blur" })
            verify(blur)
            waitForRendering(blur)
            let blurPicks = 0
            blur.picked.connect(() => blurPicks++)
            const chev = find(blur, i => i.visible && i.Accessible.role === Accessible.ButtonMenu && i.Accessible.name === "Blur options")
            verify(chev, "Blur chevron")

            mouseMove(top, 2, 2)
            mouseClick(chev, chev.width / 2, chev.height / 2)
            compare(blurPicks, 0, "Blur chevron click without hover must not also pick tile")
            keyClick(Qt.Key_Escape)

            mouseMove(top, 2, 2)
            touchTap(chev, chev.width / 2, chev.height / 2)
            compare(blurPicks, 0, "Blur chevron touch tap must not also pick tile")
            keyClick(Qt.Key_Escape)

            // Double click, long press, drag away on chevron do not pick.
            mouseDoubleClickSequence(chev, chev.width / 2, chev.height / 2)
            compare(blurPicks, 0)
            keyClick(Qt.Key_Escape)
            longPress(chev, chev.width / 2, chev.height / 2)
            compare(blurPicks, 0)
            dragAway(chev, chev.width / 2, chev.height / 2, -40, 0)
            compare(blurPicks, 0)

            // Clicking tile beside chevron picks once.
            mouseClick(blur, 10, 10)
            compare(blurPicks, 1, "clicking Blur tile beside chevron picks once")

            // 2. Removable upload tile More: open menu via Menu key (no hover), click More to close.
            const up = createTemporaryObject(c, top, { x: 200, y: 40, kind: "image", label: "Custom", removable: true })
            verify(up)
            waitForRendering(up)
            let upPicks = 0
            up.picked.connect(() => upPicks++)

            // Keyboard Menu key opens remove menu without picking.
            mouseMove(top, 2, 2)
            up.forceActiveFocus()
            keyClick(Qt.Key_Menu)
            let moreBtn = null
            tryVerify(() => !!(moreBtn = find(up, i => i.visible && i.Accessible.role === Accessible.ButtonMenu && i.Accessible.name === "More options")), 2000, "More button shown while menu open")
            compare(upPicks, 0, "Menu key does not pick tile")

            // Clicking More without prior hover closes/toggles menu without picking.
            mouseClick(moreBtn, moreBtn.width / 2, moreBtn.height / 2)
            compare(upPicks, 0, "More click without hover must not also pick tile")

            // Clicking tile beside More picks once.
            mouseClick(up, 15, up.height - 15)
            compare(upPicks, 1, "clicking upload tile beside More picks once")
        }
    }
}
