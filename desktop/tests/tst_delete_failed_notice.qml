// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A message whose delete the service refuses says so (delete_failed): a
// channel's post or reply "Failed to delete." on its name line, in a
// channel's window, a thread's window and Discover (TASK-1166), a chat's
// message "Delete failed" by its name, as Teams. Deleting it again takes the notice
// off, and a delete that goes through shows none. Beside it Retry asks for the
// delete again and Cancel gives it up (TASK-1253). Each view is driven as a
// person would: Delete in the message's menu, then the backend's answer.
// Offscreen, with the backends' stand-ins (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 900

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({ picture: "", numericDate: "",
                        regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d",
                                                             longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
    ChatBackend { id: chatBackend; mockReturns: ({ sendRefusal: "" }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What the views still read from Main.qml's context.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.calendar = calendarBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string channel: "19:delete-refused@thread.tacv2"
    function msg(id, text, extra) {
        return Object.assign({ id: id, kind: "message", text: text, html: "<p>" + text + "</p>", sender: "OST Test 1",
                               sender_mri: "8:orgid:me", mine: true, time: "2026-12-20T10:00:00.000Z", root_id: "100",
                               reactions: [], files: [] }, extra || {})
    }
    /// The post (100) and its three replies, the second grouped under the
    /// first (the same person's), `extra` over the message `id`.
    function thread(id, extra) {
        return [msg("100", "the post"), msg("101", "first reply"), msg("102", "second reply"),
                msg("103", "third reply", { sender: "OST Test 2", sender_mri: "8:orgid:two", mine: false })]
            .map(m => m.id === id ? Object.assign({}, m, extra) : m)
    }
    function show(rows) {
        const all = {}
        all["win:" + channel] = rows
        all[channel + ";messageid=100"] = rows
        chatBackend.setThreadWindowsJson(JSON.stringify(all))
    }

    Component { id: channelWindow; Ost.ChannelWindow { channelId: top.channel; channelName: "General"; teamName: "OST Test Team" } }
    Component { id: threadWindow; Ost.ThreadWindow { channelId: top.channel; rootId: "100"; channelName: "General"; teamName: "OST Test Team" } }
    Component { id: discover; Ost.DiscoverView { width: 1100; height: 900; visible: false } }
    Component { id: conversation; Ost.Conversation { width: 1000; height: 760 } }

    Component { id: spoken; SignalSpy { signalName: "announce" } }

    TestCase {
        name: "DeleteFailedNotice"
        when: windowShown

        function init() { top.show(top.thread()); chatBackend.setFailedActionsJson("{}"); chatBackend.mockCalls = [] }

        function all(item, test, out) {
            if (!item || item.visible === false) return out
            if (test(item)) out.push(item)
            for (let i = 0; i < item.children.length; ++i) all(item.children[i], test, out)
            return out
        }
        /// The texts `text` drawn in a view.
        function notices(view, text) { return all(view, o => o.text === text && o.font !== undefined && o.width > 0, []) }
        /// The one text `text` drawn in a view (a message's body).
        function body(view, text) { return all(view, o => o.message !== undefined && o.message && o.message.text === text && o.implicitHeight > 0, [])[0] }

        /// Delete in the message's menu, as a person picks it.
        function pickDelete(host, id, context) {
            const m = host.messages.find(m => m.id === id)
            verify(m, "message " + id + " is shown")
            host.openMessageMenu(m, host, true, 10, 10, context)
            const menu = host.messageMenuNow()
            const i = menu.items.findIndex(e => e.key === "delete")
            verify(i >= 0, "its menu has Delete")
            menu.picked(i)
            menu.close()
            const calls = chatBackend.mockCalls.filter(c => c[0] === "deleteMessage")
            compare(calls[calls.length - 1][1], id, "the backend is asked to delete it")
        }

        /// `id` (its text `text`) refused, asked again and refused again,
        /// then deleted: the notice on its name line only while refused.
        /// `alone`: a reply grouped under the one before it, which has a
        /// line only while there is something to say on it.
        function refusedThenDeleted(view, host, id, text, context, alone) {
            compare(notices(view, "Failed to delete.").length, 0, "none before")
            // (From the message to the last reply: the lists keep their end
            // in view, so places in the window move.)
            const top_ = o => o.mapToItem(view, 0, 0).y
            const gap = () => top_(body(view, "third reply")) - top_(body(view, text))
            // (Rows just made are placed a moment later: once in order.)
            const rows = () => ["first reply", "second reply", "third reply"].map(t => body(view, t))
            tryVerify(() => rows().every((r, i, l) => i === 0 || top_(r) >= top_(l[i - 1]) + l[i - 1].height), 2000, "the replies stand in order")
            const before = gap()
            const said = createTemporaryObject(spoken, top, { target: host })
            pickDelete(host, id, context)
            compare(notices(view, "Failed to delete.").length, 0, "none while it is on its way")
            compare(said.count, 0)

            chatBackend.deleteFailed(id)
            tryVerify(() => notices(view, "Failed to delete.").length === 1, 2000, "the refusal shows")
            compare(said.signalArguments.map(a => a[0]), ["Message deletion failed. Please try again"], "read out once")
            const notice = notices(view, "Failed to delete.")[0]
            compare(String(notice.color).toUpperCase(), String(theme.redForeground3).toUpperCase())
            // Over the message's text and under the one before it.
            const b = body(view, text)
            tryVerify(() => top_(notice) + notice.height <= top_(b) + 1, 2000, "over the message's text")
            verify(top_(b) - top_(notice) < 50, "on its own name line")
            const time = notices(view, host.conversationStamp(top.msg("", "").time)).filter(t => t.parent === notice.parent && t.visible)
            compare(time.length, alone ? 0 : 1, "beside the time")
            if (!alone) tryVerify(() => notice.x >= time[0].x + time[0].width, 2000, "after the time")
            // (A post's Retry and Cancel stand under it, 48 tall.)
            const more = context === "post" ? 48 : 0
            tryVerify(() => Math.abs(gap() - before - more) < 0.5, 2000, "what follows keeps its distance")

            // Deleting it again clears it, and another refusal shows again.
            pickDelete(host, id, context)
            compare(notices(view, "Failed to delete.").length, 0, "deleting it again clears the notice")
            chatBackend.deleteFailed(id)
            compare(notices(view, "Failed to delete.").length, 1, "refused again")
            compare(said.count, 2, "read out again")

            // Through this time: the tombstone, no notice, nor after Undo.
            pickDelete(host, id, context)
            top.show(top.thread(id, { deleted: true, undoable: true }))
            compare(notices(view, "Failed to delete.").length, 0, "none on a deleted message")
            top.show(top.thread())
            compare(notices(view, "Failed to delete.").length, 0, "none once it is back")
        }

        function openChannel() {
            const w = createTemporaryObject(channelWindow, top)
            verify(w)
            w.show()
            tryVerify(() => !!body(w.contentItem, "first reply"), 3000, "the channel's posts")
            return w
        }
        function openThread() {
            const w = createTemporaryObject(threadWindow, top)
            verify(w)
            w.show()
            tryVerify(() => !!body(w.contentItem, "first reply"), 3000, "the thread")
            return w
        }
        function openDiscover() {
            const v = createTemporaryObject(discover, top)
            verify(v)
            v.visible = true
            tryVerify(() => v.loading, 2000, "Discover loads its feed")
            chatBackend.channelActionResult = JSON.stringify({ op: "discover-feed", req: v.feedReq, ok: true, data: { req: v.feedReq, items: [
                { feedback_id: "f1", channel_id: top.channel, post_id: "100", team_name: "OST Test Team", author_name: "OST Test 1", team_thread: "", team_group_id: "" }] } })
            tryVerify(() => !!body(v, "first reply"), 3000, "the post's card")
            return v
        }
        function discoverHost(v) { return all(v, o => o.discoverActions === true, [])[0] }

        function test_a_channel_windows_post_and_reply() {
            const w = openChannel()
            const host = w.postsForTest().host
            refusedThenDeleted(w.contentItem, host, "100", "the post", "post")
            refusedThenDeleted(w.contentItem, host, "101", "first reply", "reply")
            refusedThenDeleted(w.contentItem, host, "102", "second reply", "reply", true)
        }

        function test_a_thread_windows_post_and_reply() {
            const w = openThread()
            refusedThenDeleted(w.contentItem, w.hostForTest(), "100", "the post", "post")
            refusedThenDeleted(w.contentItem, w.hostForTest(), "101", "first reply", "reply")
            refusedThenDeleted(w.contentItem, w.hostForTest(), "102", "second reply", "reply", true)
        }

        function test_a_reply_in_discover() {
            const v = openDiscover()
            refusedThenDeleted(v, discoverHost(v), "101", "first reply", "reply")
            refusedThenDeleted(v, discoverHost(v), "102", "second reply", "reply", true)
        }

        // Discover's own menu for a post has no Delete (Teams' neither):
        // the delete was made where the post is open too.
        function test_a_post_in_discover() {
            const v = openDiscover()
            chatBackend.deleteFailed("100")
            compare(notices(v, "Failed to delete.").length, 1, "the refusal shows on its card")
            const n = notices(v, "Failed to delete.")[0]
            verify(n.mapToItem(v, 0, n.height).y <= body(v, "the post").mapToItem(v, 0, 0).y, "over the post's text")
            discoverHost(v).deleteRequested("100")
            compare(notices(v, "Failed to delete.").length, 0, "deleting it again clears the notice")
        }

        // Refused where two views show it, then deleted from one of them:
        // the other's mark goes with the message, so Undo brings none back.
        function test_a_delete_made_in_another_view_clears_it_too() {
            const c = openChannel()
            const t = openThread()
            const inChannel = createTemporaryObject(spoken, top, { target: c.postsForTest().host })
            const inThread = createTemporaryObject(spoken, top, { target: t.hostForTest() })
            pickDelete(t.hostForTest(), "101", "reply")
            chatBackend.deleteFailed("101")
            compare(inThread.count, 1, "read out by the view that asked")
            compare(inChannel.count, 0, "and by no other")
            compare(notices(c.contentItem, "Failed to delete.").length, 1, "in the channel")
            compare(notices(t.contentItem, "Failed to delete.").length, 1, "in the thread")
            pickDelete(t.hostForTest(), "101", "reply")
            top.show(top.thread("101", { deleted: true, undoable: true }))
            top.show(top.thread())
            compare(notices(c.contentItem, "Failed to delete.").length, 0)
            compare(notices(t.contentItem, "Failed to delete.").length, 0)
        }

        /// Every place a refused delete shows: [tag, view, message, its
        /// text, whether it is a post].
        function places() {
            const out = []
            for (const view of ["channel", "thread", "discover"])
                for (const [id, text] of [["100", "the post"], ["101", "first reply"], ["102", "second reply"]])
                    out.push({ tag: view + ", " + text, view: view, id: id, text: text, post: id === "100" })
            return out
        }
        function test_retry_asks_again_data() { return places() }
        function test_cancel_gives_it_up_data() { return places() }
        function test_by_keyboard_data() { return places() }

        /// The view of `row` with its message's delete refused: {view, host}.
        function refused(row) {
            const v = row.view === "channel" ? openChannel() : row.view === "thread" ? openThread() : openDiscover()
            const at = { view: row.view === "discover" ? v : v.contentItem,
                         host: row.view === "channel" ? v.postsForTest().host : row.view === "thread" ? v.hostForTest() : discoverHost(v) }
            compare(buttons(at.view).length, 0, "no buttons before")
            at.host.deleteRequested(row.id)
            chatBackend.deleteFailed(row.id)
            tryVerify(() => buttons(at.view).length === 2, 2000, "Retry and Cancel show")
            waitForRendering(at.view)
            return at
        }
        /// Retry and Cancel as drawn in a view, in that order.
        function buttons(view) { return all(view, o => (o.label === "Retry" || o.label === "Cancel") && o.icon !== undefined && o.width > 0, []) }
        function asked(id) { return chatBackend.mockCalls.filter(c => c[0] === "deleteMessage" && c[1] === id).length }
        /// Cancel was pressed, once: the backend's word to every view.
        function canceled(id) {
            compare(chatBackend.mockCalls.filter(c => c[0] === "cancelDelete"), [["cancelDelete", id]])
            chatBackend.deleteCanceled(id)
        }
        /// Neither the text nor its buttons, and the message is there as before.
        function gone(at, row) {
            return notices(at.view, "Failed to delete.").length === 0 && buttons(at.view).length === 0 && !!body(at.view, row.text)
        }

        function test_retry_asks_again(row) {
            const at = refused(row), [retry, cancel] = buttons(at.view), notice = notices(at.view, "Failed to delete.")[0]
            compare([retry.Accessible.name, cancel.Accessible.name], ["Retry", "Cancel"])
            const box = o => o.mapToItem(at.view, 0, 0, o.width, o.height), card = box(body(at.view, row.text))
            const [r, c, n] = [box(retry), box(cancel), box(notice)]
            verify(c.x >= r.x + r.width, "side by side, Retry first")
            if (row.post) {
                verify(r.y >= card.y + card.height, "a post's in a bar under its text")
                verify(r.x < card.x + 1, "from the card's start")
                compare([r.height, c.height], [32, 32])
            } else {
                verify(r.y < n.y + n.height && r.y + r.height > n.y, "a reply's on its status line")
                verify(r.x >= n.x + n.width, "after the text")
                verify(c.x + c.width > card.x + card.width - 5, "at the end of the row")
                compare([r.height, c.height], [24, 24])
            }
            const before = asked(row.id)
            mouseClick(retry)
            compare(asked(row.id), before + 1, "the service is asked again")
            verify(gone(at, row), "no text or button while it is on its way")
            chatBackend.deleteFailed(row.id)
            tryVerify(() => buttons(at.view).length === 2, 2000, "refused again, offered again")
        }

        function test_cancel_gives_it_up(row) {
            const at = refused(row), before = asked(row.id)
            // (The message is open in another window too.)
            const other = row.view === "thread" ? openChannel() : openThread()
            chatBackend.deleteFailed(row.id)
            tryVerify(() => buttons(other.contentItem).length === 2, 2000, "the other view offers them as well")
            const said = createTemporaryObject(spoken, top, { target: at.host })
            mouseClick(buttons(at.view)[1])
            canceled(row.id)
            verify(gone(at, row), "the text goes, the message stays as it was")
            verify(gone({ view: other.contentItem }, row), "in the other view too")
            compare(said.signalArguments.map(a => a[0]), ["Canceled delete"], "said once")
            compare(asked(row.id), before, "and the service isn't asked")
        }

        // A reply's icons stand 18 from the card's end; the narrower the
        // window, the nearer to it, to keep 8 off the edited and saved
        // marks, but never past it.
        function test_narrow_data() { return [{ tag: "channel" }, { tag: "thread" }] }
        function test_narrow(row) {
            top.show(top.thread().map(m => m.mine ? Object.assign(m, { edited: true, saved: true }) : m))
            const w = row.tag === "channel" ? openChannel() : openThread()
            for (const id of ["101", "102"]) {
                chatBackend.deleteFailed(id)
                tryVerify(() => buttons(w.contentItem).length === 2, 2000)
                const [retry, cancel] = buttons(w.contentItem), line = notices(w.contentItem, "Failed to delete.")[0].parent
                const card = retry.parent.parent.parent
                const start = () => retry.mapToItem(card, 0, 0).x, toEdge = () => card.width - cancel.mapToItem(card, cancel.width, 0).x
                const off = () => start() - line.mapToItem(card, line.width, 0).x
                let nearer = 0
                for (const width of [900, 600, 500, 420, 380, 340]) {
                    w.width = width
                    const where = () => id + " in " + width + ": " + off() + " off the marks, " + toEdge() + " to the edge"
                    tryVerify(() => w.contentItem.width === width && toEdge() > -0.1 && toEdge() < 18.1 && (off() > 7.9 || toEdge() < 0.1), 2000, "kept off or at the edge")
                    waitForRendering(w.contentItem, 200)
                    verify(toEdge() > -0.1 && toEdge() < 18.1 && (off() > 7.9 || toEdge() < 0.1), where())
                    if (toEdge() < 17.9) ++nearer
                }
                verify(nearer > 0, "the narrowest needs it")
                chatBackend.deleteCanceled(id)
            }
        }

        // Tab comes to both; Enter and Space press them, once. The focus
        // stays in their place: refused again, it is on Retry.
        function test_by_keyboard(row) {
            const at = refused(row), before = asked(row.id)
            let [retry, cancel] = buttons(at.view)
            retry.forceActiveFocus(Qt.TabFocusReason)
            verify(retry.activeFocus)
            keyClick(Qt.Key_Tab)
            verify(cancel.activeFocus, "Tab goes on to Cancel")
            keyClick(Qt.Key_Backtab)
            verify(retry.activeFocus, "and back")
            keyClick(Qt.Key_Return)
            compare(asked(row.id), before + 1, "Enter on Retry")
            verify(gone(at, row))
            keyClick(Qt.Key_Return)
            compare(asked(row.id), before + 1, "Enter again, while it is on its way, does nothing")
            chatBackend.deleteFailed(row.id)
            tryVerify(() => buttons(at.view).length === 2, 2000)
            verify(buttons(at.view)[0].activeFocus, "the focus is on Retry again")
            keyClick(Qt.Key_Tab)
            const said = createTemporaryObject(spoken, top, { target: at.host })
            keyClick(Qt.Key_Space)
            canceled(row.id)
            verify(gone(at, row), "Space on Cancel")
            keyClick(Qt.Key_Space)
            compare(chatBackend.mockCalls.filter(c => c[0] === "cancelDelete").length, 1)
            compare(said.count, 1, "once")
            compare(asked(row.id), before + 1)
        }

        // A chat's message keeps its own words, by its name.
        function test_a_chats_message() {
            const rows = [top.msg("1797900000001", "one", { root_id: "" }), top.msg("1797900000002", "two", { root_id: "" })]
            const conv = createTemporaryObject(conversation, top, { chatId: "19:delete-refused@thread.v2", isGroup: true, messages: rows })
            verify(conv)
            tryVerify(() => conv.listForTest().count === 2, 3000, "the messages' rows")
            const said = createTemporaryObject(spoken, top, { target: conv.msgHostForTest() })
            conv.deleteMessage("1797900000002")
            chatBackend.deleteFailed("1797900000002")
            tryVerify(() => notices(conv, "Delete failed").length === 1, 2000, "the refusal shows")
            compare(said.signalArguments.map(a => a[0]), ["Message deletion failed. Please try again"], "read out once")
            compare(notices(conv, "Failed to delete.").length, 0)
            compare(buttons(conv).length, 0, "and has no Retry and Cancel")
            conv.deleteMessage("1797900000002")
            compare(notices(conv, "Delete failed").length, 0, "deleting it again clears it")
            chatBackend.deleteFailed("1797900000001")
            compare(notices(conv, "Delete failed").length, 1)
            conv.chatId = "19:another@thread.v2"
            compare(notices(conv, "Delete failed").length, 0, "another chat has none")
        }

        // An edit or a delete kept over a quit and then dropped (TASK-1204):
        // its row says so whenever it's shown, until a new attempt takes it
        // out of the backend's list; nothing on a message deleted since.
        function test_what_was_kept_over_a_quit_and_dropped() {
            chatBackend.setFailedActionsJson(JSON.stringify({ "100": "edit", "102": "edit", "103": "delete", "1797900000002": "edit" }))
            const c = openChannel(), t = openThread(), cards = openDiscover()
            for (const v of [c.contentItem, t.contentItem, cards]) {
                tryVerify(() => notices(v, "Failed to edit.").length === 2, 3000, "the post and its reply")
                compare(notices(v, "Failed to delete.").length, 1)
                // (Its Retry and Cancel, TASK-1253; an edit has none.)
                compare(buttons(v).length, 2)
                mouseClick(buttons(v)[1])
                canceled("103")
                chatBackend.mockCalls = []
            }
            const rows = [top.msg("1797900000001", "one", { root_id: "" }), top.msg("1797900000002", "two", { root_id: "" })]
            const conv = createTemporaryObject(conversation, top, { chatId: "19:delete-refused@thread.v2", isGroup: true, messages: rows })
            tryVerify(() => notices(conv, "Edit failed").length === 1, 3000, "a chat's message, in a group of one person's")
            compare(notices(conv, "Delete failed").length, 0)
            // (Another chat, and back: it's still there.)
            conv.chatId = "19:another@thread.v2"
            conv.chatId = "19:delete-refused@thread.v2"
            tryVerify(() => notices(conv, "Edit failed").length === 1, 3000)
            top.show(top.thread("102", { deleted: true, text: "", html: "" }))
            tryVerify(() => notices(c.contentItem, "Failed to edit.").length === 1, 2000, "none on a deleted message")
            chatBackend.setFailedActionsJson("{}")
            for (const v of [c.contentItem, t.contentItem, cards, conv]) {
                compare(notices(v, "Failed to edit.").length + notices(v, "Edit failed").length, 0, "a new attempt")
                compare(notices(v, "Failed to delete.").length, 0)
            }
        }
    }
}
