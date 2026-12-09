import QtQuick
import QtTest

// --chat-keys-test (TASK-0599): Teams' keyboard in the chat list and the
// messages, pressed as real key events and checked step by step (CHATKEYS
// ok / FAIL lines, `CHATKEYS done, failures: N`; with --shots=<dir>,
// chatkeys-*.png). `--open-chat=<id>` picks the chat (default: the first
// one-on-one with messages in Chats). Nothing is written to the service
// except folding and unfolding the Chats section (put back at once);
// `--chat-keys-write` also presses S and P twice on the newest message
// (save and unsave, pin and unpin) and U (mark as unread), and drops a
// chat moved with Alt+Shift+Up into Favorites back where it was.
// Needs the QtTest QML module.
Item {
    id: root
    property var win
    property var refs
    property int step: 0
    property var fails: []
    property string chatId: ""
    property string newestId: ""
    readonly property bool write: Qt.application.arguments.indexOf("--chat-keys-write") >= 0
    function check(name, ok) { console.warn("CHATKEYS", ok ? "ok  " : "FAIL", name); if (!ok) fails.push(name) }
    function log(...a) { console.warn("CHATKEYS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x))) }
    function shot(name) {
        const p = Qt.application.arguments.find(a => a.startsWith("--shots="))
        if (p) win.contentItem.grabToImage(r => r.saveToFile(p.slice(8) + "/chatkeys-" + name + ".png"))
    }
    readonly property var list: refs ? refs.kChatList : null
    readonly property var conv: refs ? refs.kConversation : null
    function focusItem() { return win.activeFocusItem }
    function focusedMessageId() { const f = focusItem(); return f && f.modelData && f.modelData.id !== undefined && f.selfFocused !== undefined ? f.modelData.id : "" }
    TestCase { id: t; when: false; name: "chatkeys" }
    function k(key, mods) { t.keyClick(key, mods || Qt.NoModifier) }
    Timer {
        interval: 800; repeat: true; running: !!root.win && !!root.refs && root.refs.backendReady
        onTriggered: {
            const w = root.win, L = root.list, C = root.conv, s = root.step++
            if (root.filters) { root.filterStep(s); return }
            switch (s) {
            case 0: {
                root.refs.kRail.current = "chat"
                const arg = Qt.application.arguments.find(a => a.startsWith("--open-chat="))
                const c = arg ? L.chats.find(x => x.id === arg.slice(12)) : L.others.find(x => x.peerMri && !x.isSelf && x.preview)
                if (!c) { root.check("a chat to test in", false); root.step = 200; return }
                root.chatId = c.id
                root.refs.kChatBackend.selectChat(c.id, c.name)
                return
            }
            case 1: w.requestActivate(); return
            case 3:
                root.log("window active", w.active, "current", L.currentId === root.chatId, "listed", !!L.navItem(root.chatId), "focus item", String(w.activeFocusItem))
                w.requestActivate()
                L.focusCurrentRow()
                root.log("after focusCurrentRow", L.focusId === root.chatId, L.activeFocus, String(w.activeFocusItem))
                root.check("the open chat's row has the keyboard and its ring", L.activeFocus && L.focusId === root.chatId && L.ringOn(root.chatId))
                root.shot("ring")
                root.k(Qt.Key_Down)
                return
            case 4: {
                const it = L.navItem(L.focusId)
                root.log("down", it ? it.kind + " " + it.label : "none")
                root.check("Down moves the ring to the next row", L.focusId !== root.chatId)
                // (Teams opens a chat 200 ms after the focus lands on it.)
                if (it && it.kind === "chat") root.check("Down opens the chat it lands on (focus follows selection)", L.currentId === it.id)
                root.k(Qt.Key_Up)
                return
            }
            case 5:
                root.check("Up comes back and opens it", L.focusId === root.chatId && L.currentId === root.chatId)
                root.k(Qt.Key_Left)
                return
            case 6: {
                const it = L.navItem(L.focusId)
                root.check("Left goes to the row's section header", !!it && it.kind === "section")
                root.shot("section")
                root.k(Qt.Key_Right)
                return
            }
            case 7: {
                const it = L.navItem(L.focusId)
                root.check("Right on an open section: its ··· if it has one, else the focus stays", !!it && it.kind === "section" && (L.focusOnMore === L.hasMore(it)))
                L.focusCurrentRow()
                root.k(Qt.Key_Right)
                return
            }
            case 8:
                root.check("Right on a chat moves to its ··· More chat options", L.focusOnMore && L.moreRingOn(root.chatId))
                root.shot("more")
                root.k(Qt.Key_Down)
                return
            case 9: {
                const row = L.rowsForTest[root.chatId]
                root.check("Down on the ··· opens the chat's menu", !!row && row.menuOpen)
                root.k(Qt.Key_Escape)
                return
            }
            case 10: {
                const row = L.rowsForTest[root.chatId]
                root.check("Esc closes the menu, the keyboard back on the ···", !!row && !row.menuOpen && L.activeFocus && L.focusOnMore)
                root.k(Qt.Key_Left)
                return
            }
            case 11: {
                root.check("Left from the ··· goes back to the row", !L.focusOnMore && L.ringOn(root.chatId))
                root.k(Qt.Key_F10, Qt.ShiftModifier)
                return
            }
            case 12: {
                const row = L.rowsForTest[root.chatId]
                root.check("Shift+F10 opens the row's menu", !!row && row.menuOpen)
                root.k(Qt.Key_Escape)
                return
            }
            case 13: {
                // Typeahead: the next row whose name starts with a letter.
                const items = L.navItems, at = items.findIndex(x => x.id === L.focusId)
                let target = null
                for (let n = 1; n < items.length && !target; n++) { const x = items[(at + n) % items.length]; if (x.label && /^[a-z]/i.test(x.label)) target = x }
                root.typed = target ? target.label.charAt(0).toLowerCase() : ""
                root.typedTarget = ""
                if (target) {
                    for (let n = 1; n <= items.length; n++) { const x = items[(at + n) % items.length]; if ((x.label || "").charAt(0).toLowerCase() === root.typed) { root.typedTarget = x.id; break } }
                    t.keyClick(root.typed)
                }
                return
            }
            case 14:
                root.check("a letter moves to the next row starting with it", !root.typed || L.focusId === root.typedTarget)
                root.k(Qt.Key_Home)
                return
            case 15:
                root.check("Home goes to the first row", L.focusId === L.navItems[0].id)
                root.k(Qt.Key_End)
                return
            case 16:
                root.check("End goes to the last row", L.focusId === L.navItems[L.navItems.length - 1].id)
                L.focusId = root.chatId
                root.k(Qt.Key_Return)
                return
            case 17:
                root.check("Enter opens the chat and puts the focus in its message box", L.currentId === root.chatId && C.composeFocused)
                root.shot("enter")
                L.focusCurrentRow()
                root.k(Qt.Key_Space)
                return
            case 19: {
                C.rowsNow()
                root.newestId = C.listRows.length ? C.listRows[0].id : ""
                const f = root.focusItem()
                root.check("Space puts the focus on the newest message, its ring and hover bar up", root.focusedMessageId() === root.newestId && !!f && f.selfFocused && !!C.hoverBarForTest(root.newestId) && C.hoverBarForTest(root.newestId).visible)
                root.shot("message")
                root.k(Qt.Key_Up)
                return
            }
            case 20:
                root.check("Up goes to the older message", C.listRows.length < 2 || root.focusedMessageId() === C.listRows[1].id)
                root.k(Qt.Key_Down)
                return
            case 21:
                root.check("Down comes back to the newest", root.focusedMessageId() === root.newestId)
                // (Shift+Up does nothing, as in Teams; keyClick is delivered at once.)
                root.k(Qt.Key_Up, Qt.ShiftModifier)
                root.check("Shift+Up leaves the focus where it is", root.focusedMessageId() === root.newestId)
                root.k(Qt.Key_Return)
                return
            case 22: {
                const bar = C.hoverBarForTest(root.newestId)
                root.check("Enter goes to the first quick reaction, the bar up", !!bar && bar.activeFocus && bar.kbIndex === 0 && bar.visible)
                root.shot("reaction")
                root.k(Qt.Key_Escape)
                return
            }
            case 23: {
                const bar = C.hoverBarForTest(root.newestId)
                root.check("Esc on the reactions comes back to the message, its bar still up", root.focusedMessageId() === root.newestId && !!bar && bar.visible)
                root.k(Qt.Key_R)
                return
            }
            case 24: {
                const bar = C.hoverBarForTest(root.newestId)
                root.check("R focuses the reactions, the bar up", !!bar && bar.activeFocus && bar.kbIndex === 0 && bar.visible)
                root.k(Qt.Key_Escape)
                return
            }
            case 25:
                root.k(Qt.Key_Q)
                return
            case 26:
                root.check("Q quotes the message in the message box, which takes the focus", !!C.quoting && C.quoting.message_id === root.newestId && C.composeFocused)
                root.shot("quote")
                C.quoting = null
                C.focusMessageAt(0)
                root.k(Qt.Key_Tab)
                return
            case 27:
                root.check("Tab from a message goes to the message box", C.composeFocused)
                root.k(Qt.Key_R, Qt.AltModifier | Qt.ShiftModifier)
                return
            case 28: {
                const m = C.listRows[0]
                const quotable = !!m && !m.deleted && m.kind !== "call" && m.kind !== "event"
                root.check("Alt+Shift+R quotes the last message (not a control message)", quotable ? !!C.quoting && C.quoting.message_id === m.id : !C.quoting)
                C.quoting = null
                C.focusMessageAt(0)
                root.k(Qt.Key_F)
                return
            }
            case 29: {
                const m = C.listRows[0]
                const fwd = !!m && !m.deleted && m.kind !== "call" && m.kind !== "event"
                const d = C.messageHostForTest ? C.messageHostForTest().forwardDialog : null
                root.check("F opens Forward for a message", !fwd || (!!d && d.opened))
                root.shot("forward")
                if (d && d.opened) d.close()
                C.focusMessageAt(0)
                return
            }
            case 30: {
                const m = C.listRows[0]
                root.mine = !!m && m.mine === true && !m.deleted && m.kind !== "call" && m.kind !== "event"
                root.k(Qt.Key_E)
                return
            }
            case 31:
                root.check("E edits your own message in place (nothing on someone else's)", root.mine ? C.editingId === root.newestId : C.editingId === "")
                C.editingId = ""
                C.focusMessageAt(0)
                return
            case 32:
                if (!root.write) { root.step = 40; return }
                root.k(Qt.Key_S)
                return
            case 34:
                root.check("S saves the message", C.listRows[0].saved === true)
                C.focusMessageAt(0); root.k(Qt.Key_S)
                return
            case 36:
                root.check("S again unsaves it", C.listRows[0].saved !== true)
                C.focusMessageAt(0); root.k(Qt.Key_P)
                return
            case 38:
                root.check("P pins it for everyone", C.listRows[0].pinned === true)
                C.focusMessageAt(0); root.k(Qt.Key_P)
                return
            case 40:
                if (root.write) root.check("P again unpins it", C.listRows[0].pinned !== true)
                C.focusMessageAt(0)
                root.k(Qt.Key_Escape)
                return
            case 41:
                root.check("Esc on a message goes to the chat list's open row", L.activeFocus && L.focusId === root.chatId && L.ringOn(root.chatId))
                // Teams' keyboard drag: Alt+Shift held, Up moves the row
                // (QtTest presses the modifiers with the key and lets them go
                // with its release).
                t.keyPress(Qt.Key_Up, Qt.AltModifier | Qt.ShiftModifier)
                return
            case 42: {
                root.check("Alt+Shift+Up picks the chat up (announced) and shows where it would go", !!L.kbDrag && /rearrange|position|moved/i.test(L.lastAnnounce))
                root.log("drag", L.lastAnnounce)
                root.shot("drag")
                if (root.write && L.kbDrag && L.kbDrag.at !== L.kbDrag.from) {
                    root.dropped = true
                    t.keyRelease(Qt.Key_Up, Qt.AltModifier | Qt.ShiftModifier)
                } else {
                    // Esc with the modifiers still down, then let go.
                    t.keyPress(Qt.Key_Escape, Qt.AltModifier | Qt.ShiftModifier)
                    t.keyRelease(Qt.Key_Escape, Qt.NoModifier)
                    t.keyRelease(Qt.Key_Up, Qt.AltModifier | Qt.ShiftModifier)
                }
                return
            }
            case 43:
                if (root.dropped) root.check("letting go of Alt / Shift drops it (announced)", !L.kbDrag && /placed|No changes/.test(L.lastAnnounce))
                else root.check("Esc puts it back (announced)", !L.kbDrag && !L.drag && /cancelled/.test(L.lastAnnounce))
                root.log("drop", L.lastAnnounce)
                return
            case 46:
                if (root.dropped) {
                    // Back where it was: down again, dropped.
                    L.focusId = root.chatId
                    t.keyClick(Qt.Key_Down, Qt.AltModifier | Qt.ShiftModifier)
                }
                return
            case 49: {
                L.focusId = root.chatId
                L.forceActiveFocus()
                const before = Object.keys(w.chatWindows || {}).length
                root.windowsBefore = before
                root.k(Qt.Key_Return, Qt.ControlModifier)
                return
            }
            case 51: {
                const ws = w.chatWindows || {}
                root.check("Ctrl+Enter opens the chat in a new window", !!ws[root.chatId])
                if (ws[root.chatId]) ws[root.chatId].close()
                return
            }
            case 53:
                console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails))
                Qt.quit()
                return
            }
            if (s > 200) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
        }
    }
    // --chat-filters-check (TASK-0608): the filters and header.
    readonly property bool filters: Qt.application.arguments.indexOf("--chat-filters-check") >= 0
    property var stickyBefore: null
    function filterStep(s) {
        const w = root.win, L = root.list
        if (s === 0) { root.refs.kRail.current = "chat"; w.requestActivate(); root.stickyBefore = root.refs.kSettingsBackend.setting("simpleCollabStickyFilter"); L.clearFilters() }
        else if (s === 2) { L.openFilter(); L.setFilterTextForTest("zzqq ost no match") }
        else if (s === 4) {
            root.check("a text with no match: \"We didn't find any matches.\"", L.nothingShown)
            root.check("the list is named \"Filter active\"", L.listNameForTest() === "Filter active")
            root.check("\"0 results\" announced", L.lastAnnounce === "0 results")
            root.shot("nomatch")
        }
        else if (s === 5) {
            L.clearFilters(); w.requestActivate(); L.focusCurrentRow(); root.log("active", w.active, String(w.activeFocusItem)); root.t.keyClick(Qt.Key_U, Qt.ControlModifier | Qt.AltModifier) }
        else if (s === 6) {
            const saved = JSON.parse(root.refs.kSettingsBackend.setting("simpleCollabStickyFilter") || "{}")
            root.check("Unread chosen is kept on the device (simpleCollabStickyFilter)", L.unreadOn && JSON.stringify(saved[L.stickyView]) === JSON.stringify({ pills: ["UNREAD"] }))
            // (As at the next start: nothing chosen, then the saved choice read.)
            L.stickyReady = false; L.unreadOn = false; L.restoreSticky()
            root.check("and restored", L.unreadOn)
            root.shot("unread")
            L.unreadOn = false
            root.t.keyClick(Qt.Key_Q, Qt.ControlModifier | Qt.AltModifier)
        }
        else if (s === 7) {
            root.check("Ctrl+Alt+Q toggles Unmuted", L.category === "unmuted" || L.pillOrder.indexOf("unmuted") < 0)
            root.t.keyClick(Qt.Key_Q, Qt.ControlModifier | Qt.AltModifier)
        }
        else if (s === 8) {
            root.check("Ctrl+Alt+Q again turns it off", L.category === "")
            root.log("new items to try", L.newItemsToTry)
            L.openListMenuForTest()
        }
        else if (s === 9) { root.shot("listmenu"); L.listMenuForTest().close(); L.clearFilters(); root.refs.kSettingsBackend.setSetting("simpleCollabStickyFilter", root.stickyBefore || "") }
        else if (s === 10) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
    }
    readonly property alias t: t
    property string typed: ""
    property string typedTarget: ""
    property bool mine: false
    property bool dropped: false
    property int windowsBefore: 0
}
