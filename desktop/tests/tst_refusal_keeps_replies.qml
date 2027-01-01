// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A refused sign-in (a_refused_accounts_windows_go: the chats' boxes saved,
// draftsDue, the drafts sealed, the views go, accountGone) while a reply is being written in a
// posts channel's boxes, which keep no draft of their own (Codex on #976):
// at draftsDue each keeps what it holds under its post's key
// ("{channel};messageid={post}"), its quote and delivery option with it,
// before its window closes, beside what is kept there already, and the same
// account signing in again finds it where it was written. A channel's own
// window keeps its new post (a title alone too) as the channel's draft,
// beside one the channel holds. The backend's drafts
// are a small store here that keeps nothing while sealed and gives the
// next box only what it holds (draftJson), as ChatBackend's; another
// account's load drops them there (a_refused_accounts_drafts_never_reach_
// the_next_account). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend {
        id: chatBackend
        mockReturns: ({
            keepBoxBeside: (k, held) => top.beside(k, JSON.parse(held)),
            setDraft: (k, text) => { if (!top.sealed && !text) top.drop(k) },
            draftJson: k => top.store[k] ? JSON.stringify(top.store[k]) : ""
        })
    }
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

    property bool sealed: false
    property var store: ({})
    // keepBoxBeside as box_beside_kept does it (its Rust tests check the
    // joining itself): nothing while sealed or for an empty box; the box's
    // text alone over none or its own (it owns it and the draft is still
    // what it took); left as it is when the kept text holds the box's;
    // else the box's first and the kept one after it. The box's options
    // and post fields over the kept ones. Each box's `held` is in `helds`.
    property var helds: []
    function beside(k, held) {
        helds = helds.concat([[k, held]])
        const text = String(held.text || "").trim()
        const post = held.post && String(held.post.subject || "").trim() ? held.post : null
        if (sealed || (!text && !(held.media || []).length && !post)) return ""
        const kept = store[k]
        const keptText = kept ? String(kept.text || "").trim() : ""
        const own = !keptText || (held.owns && keptText === String(held.took || "").trim())
        if (!own && text && (keptText === text || keptText.startsWith(text + "\n") || keptText.endsWith("\n" + text)) && !post)
            return "joined"
        const s = Object.assign({}, store)
        s[k] = { text: own ? text : (text ? text + "\n" + keptText : keptText), html: held.html, media: held.media || [],
                 quote: held.quote || (kept ? kept.quote : null), importance: held.importance || (kept ? kept.importance : ""),
                 scheduleAt: held.scheduleAt || (kept ? kept.scheduleAt : 0), post: held.post || (kept ? kept.post : null) }
        store = s
        return own ? "own" : "joined"
    }
    function drop(k) { const s = Object.assign({}, store); delete s[k]; store = s }

    readonly property string channel: "19:posts@thread.tacv2"
    readonly property string threadKey: channel + ";messageid=100"
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "the quoted line" })

    // The Conversation's part ChannelPosts asks of its host.
    QtObject {
        id: postsHost
        property var quickReactions: ["like", "heart"]
        property string editingId: ""
        property string chatId: top.channel
        function replyAttached(list, i) { return false }
        function dayLabel(t) { return "" }
        function deleteFailed(m) { return false }
        function missedChannels(m) { return null }
        function missedChannelNames(e) { return [] }
        function editFailed(m) { return false }
        function conversationStamp(t) { return "" }
        function highlight(id) {}
        function menuOpenFor(id) { return false }
        function splitReactions(reactions) { return { main: reactions || [], overflow: [] } }
    }
    Component { id: threadWindow; Ost.ThreadWindow {} }
    // A thread in a pane of the main window (Followed threads, Activity).
    Component { id: spy; SignalSpy {} }
    Component { id: paneThread; Ost.PostThread { width: 600; height: 800; inPane: true } }
    Component { id: channelWindow; Ost.ChannelWindow {} }
    Component {
        id: postsComponent
        Ost.ChannelPosts {
            width: 1000
            height: 900
            host: postsHost
            messages: [{ id: "200", kind: "message", text: "a post", html: "<p>a post</p>", sender: "OST Test 3", sender_mri: "8:orgid:other",
                         mine: false, time: "2026-12-20T10:00:00.000Z", reactions: [], files: [] }]
        }
    }

    TestCase {
        name: "RefusalKeepsReplies"
        when: windowShown

        function init() { top.store = ({}); top.sealed = false; top.helds = [] }
        function heldFor(k) {
            const h = top.helds.filter(e => e[0] === k)
            return h.length ? h[h.length - 1][1] : null
        }

        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        // The refusal's order (a_refused_accounts_windows_go).
        function refuse() {
            chatBackend.draftsDue()
            top.sealed = true
            chatBackend.accountGone()
        }
        function openThread() {
            const w = threadWindow.createObject(null, { channelId: top.channel, rootId: "100", channelName: "General", teamName: "OST Test Team" })
            verify(w, "the thread's window")
            w.show()
            return w
        }

        function test_a_refusal_keeps_the_reply_typed_in_a_threads_window() {
            const w = openThread()
            let closed = false
            w.closing.connect(() => { closed = true; w.destroy() })
            const box = w.composeForTest()
            verify(box, "its reply box")
            box.setDraftState({ text: "the reply being written" })
            box.quote = top.quote
            box.importance = "high"
            compare(top.store[top.threadKey], undefined, "nothing kept while typing (no draft of its own)")

            refuse()
            verify(closed, "the window closed")
            verify(top.store[top.threadKey], "kept under the thread's key before the seal")
            compare(top.store[top.threadKey].text, "the reply being written")
            compare(top.store[top.threadKey].quote, top.quote)
            compare(top.store[top.threadKey].importance, "high")

            // The same account signing in again: the thread opened again
            // has the reply in its box, with its quote and option.
            top.sealed = false
            const again = openThread()
            const back = again.composeForTest()
            compare(back.plainText(), "the reply being written")
            compare(back.quote, top.quote)
            compare(back.importance, "high")
            // Kept until the box is empty again (sent, or emptied).
            back.clear()
            back.quote = null
            tryVerify(() => back.empty)
            compare(top.store[top.threadKey], undefined, "gone once the box is empty")
            again.destroy()
        }

        // Another account's load drops the account before's drafts in the
        // backend: a thread opened then shows none, and nothing of the
        // reply stays anywhere else for it to take.
        function test_another_account_doesnt_get_the_reply() {
            const w = openThread()
            w.closing.connect(() => w.destroy())
            w.composeForTest().setDraftState({ text: "the reply being written" })
            refuse()
            verify(top.store[top.threadKey])
            // (views_of_another_go: the sealed drafts dropped, the next
            // account's opened.)
            top.store = ({})
            top.sealed = false
            const next = openThread()
            compare(next.composeForTest().plainText(), "")
            next.destroy()
        }

        function test_a_posts_channels_reply_box_keeps_its_reply() {
            const view = postsComponent.createObject(top)
            const box = view.openReplyForTest("200")
            verify(box, "the post's reply box")
            box.setDraftState({ text: "a reply under the post" })
            box.importance = "urgent"
            refuse()
            const key = top.channel + ";messageid=200"
            verify(top.store[key], "kept under the post's key")
            compare(top.store[key].text, "a reply under the post")
            compare(top.store[key].importance, "urgent")
            view.destroy()
            // Opened again: the box takes it.
            top.sealed = false
            const again = postsComponent.createObject(top)
            compare(again.openReplyForTest("200").plainText(), "a reply under the post")
            again.destroy()
        }

        function test_a_channel_windows_new_post_is_kept_as_the_channels_draft() {
            const w = channelWindow.createObject(null, { channelId: top.channel, channelName: "General", teamName: "OST Test Team" })
            verify(w, "the channel's window")
            let closed = false
            w.closing.connect(() => { closed = true; w.destroy() })
            w.show()
            w.posting = true
            const box = find(w.contentItem, i => i.post === true && typeof i.postFields === "function" && typeof i.setDraftState === "function")
            verify(box, "its new post's box")
            box.setDraftState({ text: "a new post" })
            refuse()
            verify(closed, "the window closed")
            verify(top.store[top.channel], "kept as the channel's draft")
            compare(top.store[top.channel].text, "a new post")
            verify(top.store[top.channel].post, "with the post's fields")
        }

        function newPostBox(w) {
            w.show()
            w.posting = true
            const box = find(w.contentItem, i => i.post === true && typeof i.postFields === "function" && typeof i.setDraftState === "function")
            verify(box, "its new post's box")
            return box
        }
        function test_a_channel_windows_new_post_is_kept_beside_the_channels_own_draft() {
            top.store = ({ [top.channel]: { text: "the channel's own draft", html: "", media: [] } })
            const w = channelWindow.createObject(null, { channelId: top.channel, channelName: "General", teamName: "OST Test Team" })
            w.closing.connect(() => w.destroy())
            newPostBox(w).setDraftState({ text: "a new post" })
            refuse()
            compare(top.store[top.channel].text, "a new post\nthe channel's own draft", "both kept, neither written over")
        }
        function test_a_new_posts_title_alone_is_kept() {
            const w = channelWindow.createObject(null, { channelId: top.channel, channelName: "General", teamName: "OST Test Team" })
            w.closing.connect(() => w.destroy())
            const box = newPostBox(w)
            box.subject = "Plans"
            compare(box.plainText(), "")
            refuse()
            verify(top.store[top.channel], "kept with no text")
            compare(top.store[top.channel].post.subject, "Plans")
        }

        // A post's reply box in the posts list and the same post's thread
        // in its window, each with its own reply: both kept under the one
        // key, and the reply box (which stays open in the main window)
        // emptied later doesn't take the window's reply with it.
        function test_two_boxes_of_one_post_keep_both_replies() {
            const view = postsComponent.createObject(top)
            const box = view.openReplyForTest("200")
            box.setDraftState({ text: "under the post" })
            const w = threadWindow.createObject(null, { channelId: top.channel, rootId: "200", channelName: "General", teamName: "OST Test Team" })
            w.closing.connect(() => w.destroy())
            w.show()
            w.composeForTest().setDraftState({ text: "in the thread's window" })
            refuse()
            const key = top.channel + ";messageid=200"
            const kept = top.store[key].text
            verify(kept.indexOf("under the post") >= 0 && kept.indexOf("in the thread's window") >= 0, "both: " + kept)
            top.sealed = false
            box.clear()
            tryVerify(() => box.empty)
            compare(top.store[key].text, kept, "the window's reply stays")
            view.destroy()
        }

        // The main window's posts list outlives the account (Codex on
        // #976): its reply boxes are the account before's. Kept at the
        // refusal, then gone; the next account's refusal keeps nothing of
        // them, and the post opens with an empty box.
        function test_the_main_windows_reply_boxes_go_with_the_account() {
            const view = createTemporaryObject(postsComponent, top)
            const box = view.openReplyForTest("200")
            box.setDraftState({ text: "the account before's reply" })
            const key = top.channel + ";messageid=200"
            refuse()
            compare(top.store[key].text, "the account before's reply", "kept for the account before")
            compare(view.replyBoxForTest("200"), null, "no box left")
            compare(Object.keys(view.replyOpen).length, 0)
            // The next account: its drafts (none), then its own refusal.
            top.store = ({})
            top.sealed = false
            chatBackend.draftsDue()
            compare(Object.keys(top.store).length, 0, "nothing in the next account's drafts")
            compare(view.openReplyForTest("200").plainText(), "", "the post opens with an empty box")
        }
        // A closed box still waiting for its sent Loop component's title
        // goes too, at once.
        function test_a_box_waiting_for_its_loop_title_goes_with_the_account() {
            const view = createTemporaryObject(postsComponent, top)
            const box = view.openReplyForTest("200")
            box.loopSending = { title: "" }
            view.closeReply("200")
            compare(view.loopBoxes.length, 1, "waiting for its title")
            refuse()
            compare(view.loopBoxes.length, 0, "gone with the account")
        }

        // A thread in a pane of the main window (Followed threads, and
        // Activity's post through the same handler): its reply is kept at
        // the refusal, then the box is emptied and the pane lets go of the
        // post; the next account keeps nothing of it.
        function test_a_panes_thread_lets_the_account_go() {
            // (Gone at the test's end even when it fails: a view left
            // behind would keep its box at the other tests' draftsDue.)
            const view = createTemporaryObject(paneThread, top, { channelId: top.channel, rootId: "100", teamName: "OST Test Team", channelName: "General" })
            tryVerify(() => view.openedKey === top.threadKey)
            const let_go = createTemporaryObject(spy, top, { target: view, signalName: "accountLetGo" })
            view.composeForTest().setDraftState({ text: "a reply in the pane" })
            refuse()
            compare(top.store[top.threadKey].text, "a reply in the pane", "kept for the account before")
            compare(view.composeForTest().plainText(), "", "the box emptied")
            compare(let_go.count, 1, "the pane lets go of the post")
            top.store = ({})
            top.sealed = false
            chatBackend.draftsDue()
            compare(Object.keys(top.store).length, 0, "nothing in the next account's drafts")
        }

        // Whose draft it is (Codex on #976): a channel window's new post
        // never owns the channel's draft, even with the same text; a reply
        // box owns the draft it took, and no longer once its reply was kept
        // beside another's.
        function test_only_the_box_that_has_the_draft_owns_it() {
            top.store = ({ [top.channel]: { text: "the same text", html: "", media: [], post: { subject: "Kept title" } } })
            const w = channelWindow.createObject(null, { channelId: top.channel, channelName: "General", teamName: "OST Test Team" })
            w.closing.connect(() => w.destroy())
            newPostBox(w).setDraftState({ text: "the same text" })
            refuse()
            compare(heldFor(top.channel).owns, false, "the window's post doesn't own the channel's draft")
            compare(top.store[top.channel].post.subject, "Kept title", "the kept draft isn't replaced")

            top.sealed = false
            top.store = ({ [top.threadKey]: { text: "taken", html: "", media: [] } })
            const t = openThread()
            t.closing.connect(() => t.destroy())
            const box = t.composeForTest()
            compare(box.plainText(), "taken")
            box.insertHtmlAt(box.plainText().length, ", typed on")
            compare(box.plainText(), "taken, typed on")
            refuse()
            compare(heldFor(top.threadKey).owns, true, "the box that took it owns it")
            compare(heldFor(top.threadKey).took, "taken")
            compare(top.store[top.threadKey].text, "taken, typed on", "replaced as a whole")

            top.sealed = false
            const key = top.channel + ";messageid=200"
            top.store = ({ [key]: { text: "another box's", html: "", media: [] } })
            const view = createTemporaryObject(postsComponent, top)
            const reply = view.openReplyForTest("200")
            compare(reply.plainText(), "another box's")
            reply.clear()
            tryVerify(() => reply.empty)
            top.store = ({ [key]: { text: "another box's", html: "", media: [] } })
            reply.setDraftState({ text: "its own reply" })
            chatBackend.draftsDue()
            compare(heldFor(key).owns, false, "emptied: it gave the draft up")
            compare(top.store[key].text, "its own reply\nanother box's")
            chatBackend.draftsDue()
            compare(heldFor(key).owns, false, "kept beside another's: still not its own")
            compare(top.store[key].text, "its own reply\nanother box's", "once each")
        }
    }
}
