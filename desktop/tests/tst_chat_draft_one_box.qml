// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// One unsent message lives in one box (TASK-1112): a chat open in a window
// of its own and in the main window has two boxes, and each has a draft of
// its own. Before, both had the chat's one draft: the same message sat in
// two boxes, and two Sends put it out twice; or the box saved last replaced
// what the other held. The message moves into the window as that opens and
// back as it closes (WindowBoxes), whole or not at all. Two real
// Conversations, as Main.qml has them, over a stand-in for ChatBackend's
// drafts (its own rules: desktop/src/backend_draft_boxes_tests.rs).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }

    readonly property string a: "19:one-box@unq.gbl.spaces"
    readonly property string b: "19:other-box@unq.gbl.spaces"
    readonly property string own: a + ";window"
    readonly property string picture: Qt.resolvedUrl("../../docs/logo_ost.png").toString()
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })
    readonly property var card: ({ key: "https://example.sharepoint.com/a.docx", name: "a.docx", kind: "docx", loading: false, seq: 1,
                                   file: { name: "a.docx", object_url: "https://example.sharepoint.com/a.docx" } })
    // ChatBackend's drafts file, by key, and the files of messages that
    // didn't go while no box showed their chat.
    property var drafts: ({})
    property var returned: ({})
    // The key of the box that took the last message given back.
    property string taker: ""

    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }
    function options(key, json) {
        const d = top.drafts[key]
        if (!d) return false
        const o = JSON.parse(json)
        top.drafts[key] = Object.assign({}, d, { quote: o.quote, importance: o.importance, scheduleAt: o.scheduleAt })
        return true
    }
    readonly property var store: ({
        draftJson: k => top.drafts[k] ? JSON.stringify(top.drafts[k]) : "",
        saveDraft: (k, text, html, media) => {
            if (text.trim()) top.drafts[k] = Object.assign({ quote: null, importance: "", scheduleAt: 0 }, top.drafts[k], { text: text, html: html, media: JSON.parse(media || "[]") })
            else delete top.drafts[k]
        },
        // (Only a draft that has some takes them so: draft_options_from_box.)
        setDraftOptions: (k, json) => {
            const d = top.drafts[k]
            if (d && (d.quote || d.importance || d.scheduleAt > 0)) top.options(k, json)
        },
        keepDraftOptions: (k, json) => top.options(k, json),
        moveDraft: (from, to) => {
            if (!top.drafts[from] || top.drafts[to]) return false
            top.drafts[to] = top.drafts[from]
            delete top.drafts[from]
            chatBackend.draftArrived(from); chatBackend.draftArrived(to)
            return true
        },
        takeReturned: k => { if (top.taker) return false; top.taker = k; return true },
        takeReturnedFiles: k => { const f = top.returned[k]; delete top.returned[k]; return f ? JSON.stringify(f) : "" },
        shownQuote: (k, q) => q
    })

    Component { id: boxesC; Ost.WindowBoxes { chats: chatBackend } }
    Component { id: heldC; Ost.HeldMessages { chats: chatBackend; account: backend } }

    TestCase {
        name: "ChatDraftOneBox"
        when: windowShown

        property var main: null
        property var boxes: null

        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        function conversation(props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, Object.assign({ width: 500, height: 760, messages: [] }, props))
            verify(conv)
            // (RichText here is a stand-in that records calls: it gives the
            // box's HTML and takes it back, as the real one does.)
            const compose = conv.composeForTest()
            const rich = find(compose, i => i.mockCalls !== undefined && typeof i.exportHtml === "function")
            verify(rich, "the box's rich text")
            rich.mockReturns = { exportHtml: () => compose.editorHtml(), importHtml: (h, x) => compose.insertHtmlAt(0, h) }
            return conv
        }
        // The chat's own window, as Main.openChatWindow opens and closes it.
        function openWindow() {
            const box = boxes.opening(top.a)
            const view = conversation({ popout: true, ownDraft: true, x: 500 })
            view.chatId = top.a
            boxes.opened(view, box)
            return view
        }
        function closeWindow(view) { boxes.closing(view); view.destroy(); wait(0) }

        function init() {
            top.drafts = {}; top.returned = {}; top.taker = ""
            chatBackend.mockReturns = top.store
            backend.signedIn = false; backend.userMri = ""
            chatBackend.currentChatId = top.a
            main = conversation({})
            boxes = createTemporaryObject(boxesC, top, { main: main })
            main.chatId = top.a
            chatBackend.mockCalls = []; filesBackend.mockCalls = []
        }

        function write(conv, text) {
            const box = conv.composeForTest()
            box.setPlain(text)
            conv.saveDraft(conv.draftChat)
        }
        function text(conv) { return conv.composeForTest().plainText().replace(/\uFFFC/g, "").trim() }
        function empty(conv, why) {
            const box = conv.composeForTest()
            compare([text(conv), box.mediaInUse().length, conv.pendingFiles.length, conv.pendingCloud.length, conv.quoting, box.importance, box.scheduleAt],
                    ["", 0, 0, 0, null, "", 0], why)
        }
        // Everything a message can have that both boxes take.
        readonly property double at: Date.now() + 3600 * 1000
        function fill(conv, words) {
            const box = conv.composeForTest()
            write(conv, words)
            box.insertMedia({ kind: "sticker", src: top.picture, title: "Hello", url: "https://example.com/s.png" })
            conv.pendingFiles = ["/tmp/one-box.pdf"]
            conv.cloudAttachForTest().pending = [top.card]
            conv.quoting = top.quote
            box.importance = "urgent"
            box.scheduleAt = at
        }
        function holds(conv, words, why) {
            const box = conv.composeForTest()
            compare(text(conv), words, why + ": its text")
            compare(box.mediaInUse().map(m => m.src), [top.picture], why + ": its picture")
            compare(conv.pendingFiles, ["/tmp/one-box.pdf"], why + ": its file")
            compare(conv.pendingCloud.map(c => c.name), ["a.docx"], why + ": its cloud file")
            compare(conv.quoting, top.quote, why + ": its quote")
            compare([box.importance, box.scheduleAt], ["urgent", at], why + ": its delivery option and time")
        }
        // What went out since `from`, by the call that sent it.
        function sends(from) {
            return chatBackend.mockCalls.slice(from || 0).filter(c => /^send/.test(c[0]) && c[0] !== "sendRefusal" && c[0] !== "sendTyping")
        }

        // Typed in the chat's window: the main window showing the chat has
        // an empty box, whichever was there first.
        function test_the_main_window_holds_no_second_copy_of_the_windows_message() {
            main.chatId = top.b
            const view = openWindow()
            const box = view.composeForTest()
            box.focusEditor()
            for (const ch of "only once") keyClick(ch)
            tryVerify(() => Object.keys(top.drafts).length === 1, 3000, "saved")
            compare(Object.keys(top.drafts), [top.own], "as the window's own draft")
            main.chatId = top.a
            empty(main, "the main window's box")
            compare(text(view), "only once", "the window keeps its message")
        }

        // The window opens: the whole message goes into it, from the box
        // that shows the chat or from what the box left for it.
        function test_the_window_takes_the_message_whole_data() {
            return [{ tag: "chat shown", away: false }, { tag: "another chat shown", away: true }]
        }
        function test_the_window_takes_the_message_whole(data) {
            fill(main, "for the window")
            if (data.away) main.chatId = top.b
            const view = openWindow()
            holds(view, "for the window", "the window")
            compare(Object.keys(top.drafts), [top.own])
            if (data.away) { empty(main, "the other chat's box"); main.chatId = top.a }
            empty(main, "the main window's box")
            // Sent from the window: once, whole, and it is in no box.
            main.sendCompose()
            compare(sends().length, 0, "nothing to send in the main window")
            view.sendCompose()
            const went = sends()
            compare(went.length, 1, JSON.stringify(went))
            compare(went[0].slice(0, 2), ["sendChatWindowFilesHtml", top.own], "named by its box")
            compare(went[0][2].split("\n").length, 2, "both files")
            compare(top.drafts, {}, "its draft is gone with it")
            view.sendCompose(); main.sendCompose()
            compare(sends().length, 1, "not a second time")
            closeWindow(view)
            empty(main, "the main window's box, the window closed")
        }

        // The window closes: back whole, into the box that shows the chat
        // or for when it does.
        function test_the_message_goes_back_whole_data() {
            return [{ tag: "chat shown", away: false }, { tag: "another chat shown", away: true }]
        }
        function test_the_message_goes_back_whole(data) {
            const view = openWindow()
            fill(view, "back again")
            // Its draft holds all of it but its files, should OST be
            // restarted now.
            view.saveDraft(view.draftChat)
            const kept = top.drafts[top.own]
            compare([kept.quote, kept.importance, kept.scheduleAt, kept.media.length], [top.quote, "urgent", at, 1])
            if (data.away) main.chatId = top.b
            closeWindow(view)
            compare(Object.keys(top.drafts), [top.a])
            if (data.away) { empty(main, "the other chat's box"); main.chatId = top.a }
            holds(main, "back again", "the main window")
            main.sendCompose()
            compare(sends().map(c => c[0]), ["sendFilesHtml"])
        }

        // Without a time as well, the window's draft holds its quote and its
        // delivery option (a call's chat pane, which shows the main window's
        // draft, keeps them only with one).
        function test_the_windows_draft_holds_its_options_without_a_time() {
            const view = openWindow()
            write(view, "quoted")
            view.quoting = top.quote
            view.composeForTest().importance = "urgent"
            view.saveDraft(view.draftChat)
            const kept = top.drafts[top.own]
            compare([kept.quote, kept.importance, kept.scheduleAt], [top.quote, "urgent", 0])
        }

        // A call's chat pane shows the main window's draft: it follows as
        // the message goes to the window and comes back, so it holds no
        // second copy, nor saves an older one over it.
        function test_a_calls_chat_pane_follows() {
            write(main, "one message")
            const pane = conversation({ popout: true, x: 500 })
            pane.chatId = top.a
            compare(text(pane), "one message")
            const view = openWindow()
            compare([text(main), text(view), text(pane)], ["", "one message", ""], "the window opens")
            closeWindow(view)
            compare([text(main), text(pane)], ["one message", "one message"], "the window closes")
            pane.saveDraft(pane.draftChat)
            compare(top.drafts[top.a].text, "one message")
        }

        // Typed in both: each keeps its own, however often either is saved,
        // left and shown again. The main window's older text never replaces
        // the window's newer one, nor the other way.
        function test_typed_in_both_neither_replaces_the_other_data() {
            return [{ tag: "main older", first: "main" }, { tag: "window older", first: "view" }]
        }
        function test_typed_in_both_neither_replaces_the_other(data) {
            const view = openWindow()
            const say = { main: [main, "the main window's"], view: [view, "the window's"] }
            for (const who of data.first === "main" ? ["main", "view"] : ["view", "main"]) write(say[who][0], say[who][1])
            // (Each saves once more, the older one last: a refused sign-in
            // has every box save, in no fixed order.)
            main.composeForTest().scheduleAt = at
            chatBackend.boxesSaveDue()
            main.chatId = top.b; main.chatId = top.a
            compare([text(main), text(view)], ["the main window's", "the window's"])
            compare([main.composeForTest().scheduleAt, view.composeForTest().scheduleAt], [at, 0])
            compare([top.drafts[top.a].text, top.drafts[top.own].text], ["the main window's", "the window's"])

            // The window closes: both are there still, the window's in its
            // own draft, with its file.
            view.pendingFiles = ["/tmp/one-box.pdf"]
            closeWindow(view)
            compare(text(main), "the main window's")
            compare(main.pendingFiles, [], "nor its file")
            compare(top.drafts[top.own].text, "the window's")
            // Opened again: its message is in it, the main window's stays.
            const again = openWindow()
            compare([text(main), text(again)], ["the main window's", "the window's"])
            compare(again.pendingFiles, ["/tmp/one-box.pdf"])
            // Sent from the main window, then the window closes: its
            // message goes there now.
            write(main, "")
            main.composeForTest().scheduleAt = 0
            closeWindow(again)
            compare(text(main), "the window's")
            compare(main.pendingFiles, ["/tmp/one-box.pdf"])
            compare(Object.keys(top.drafts), [top.a])
        }
        // A quote alone, or a file alone, is a message being written too.
        function test_a_box_with_no_text_is_not_written_over_data() {
            return [
                { tag: "quote", put: c => { c.quoting = top.quote }, has: c => c.quoting && c.quoting.message_id === top.quote.message_id },
                { tag: "file", put: c => { c.pendingFiles = ["/tmp/mine.txt"] }, has: c => c.pendingFiles.join() === "/tmp/mine.txt" },
                { tag: "cloud file", put: c => { c.cloudAttachForTest().pending = [top.card] }, has: c => c.pendingCloud.length === 1 },
                { tag: "time", put: c => { c.composeForTest().scheduleAt = at }, has: c => c.composeForTest().scheduleAt === at }
            ]
        }
        function test_a_box_with_no_text_is_not_written_over(data) {
            for (const away of [false, true]) {
                const view = openWindow()
                write(view, "the window's")
                data.put(main)
                if (away) main.chatId = top.b
                closeWindow(view)
                main.chatId = top.a
                verify(data.has(main), "the main window's stays, away: " + away)
                compare(text(main), "")
                compare(top.drafts[top.own].text, "the window's")
                delete top.drafts[top.own]
                // It moves with the window, too, as a message does.
                const next = openWindow()
                verify(data.has(next), "moved")
                empty(main, "the main window's")
                closeWindow(next)
                verify(data.has(main), "and back")
                main.quoting = null; main.composeForTest().scheduleAt = 0; main.clearAttachments()
            }
        }

        // What the window can't take whole stays in the main window's box,
        // and the window opens empty.
        function test_what_cant_move_whole_stays_data() {
            return [
                { tag: "clip", put: c => { c.composeForTest().videoClip = { id: "0-clip", url: "", path: "", thumb: "", duration: 1, uploading: false, error: "" } }, has: c => !!c.composeForTest().videoClip },
                { tag: "Loop component", put: c => { c.composeForTest().loop = { key: "loop1", cardId: "1", url: "https://example.com/l", itemId: "i", driveId: "d", description: "", title: "", linking: false } }, has: c => !!c.composeForTest().loop }
            ]
        }
        function test_what_cant_move_whole_stays(data) {
            write(main, "stays here")
            main.pendingFiles = ["/tmp/one-box.pdf"]
            data.put(main)
            const view = openWindow()
            empty(view, "the window's box")
            compare(text(main), "stays here")
            compare(main.pendingFiles, ["/tmp/one-box.pdf"])
            verify(data.has(main))
            compare(top.drafts[top.own], undefined)
        }
        // A clip kept for the chat while another is shown stays with it.
        function test_a_clip_left_with_its_chat_stays() {
            write(main, "with a clip")
            main.composeForTest().videoClip = { id: "0-clip", url: "", path: "", thumb: "", duration: 1, uploading: false, error: "" }
            main.chatId = top.b
            const view = openWindow()
            empty(view, "the window's box")
            main.chatId = top.a
            compare(text(main), "with a clip")
            verify(main.composeForTest().videoClip)
        }
        // The drafts can't be written (the account signed out): nothing
        // moves, nothing is lost.
        function test_a_draft_that_cant_move_leaves_the_box_whole() {
            fill(main, "still here")
            chatBackend.mockReturns = Object.assign({}, top.store, { moveDraft: () => false })
            const view = openWindow()
            empty(view, "the window's box")
            holds(main, "still here", "the main window")
        }
        // A Loop component can't go into the main window's box as one: its
        // link does, after the text.
        function test_a_windows_loop_component_goes_back_as_its_link() {
            const view = openWindow()
            const box = view.composeForTest()
            box.setPlain("with a component")
            box.loop = { key: "loop1", cardId: "1", url: "https://example.com/l", itemId: "i", driveId: "d", description: "", title: "", linking: false }
            closeWindow(view)
            compare(text(main).split(/[\n\u2028\u2029]/), ["with a component", "https://example.com/l"])
        }
        // Another account signed in: the window lets go of its chat first
        // (ChatWindow), and nothing of it goes into the main window's box.
        function test_another_accounts_message_doesnt_come_back() {
            const view = openWindow()
            fill(view, "the account's before")
            top.drafts = {}
            view.draftChat = ""
            closeWindow(view)
            empty(main, "the main window's box")
            compare(top.drafts, {})
        }

        // A message that didn't go is back in the box it was sent from, and
        // in no other.
        function test_a_message_goes_back_to_the_box_it_came_from_data() {
            return [{ tag: "window", key: top.own }, { tag: "main window", key: top.a }]
        }
        function test_a_message_goes_back_to_the_box_it_came_from(data) {
            const view = openWindow()
            for (const shown of [top.a, top.b]) {
                chatBackend.currentChatId = shown
                top.taker = ""
                chatBackend.composeReturned(data.key, JSON.stringify({ text: "back", html: "<p>back</p>", media: [], files: ["/tmp/one-box.pdf"] }))
                const [took, other] = data.key === top.own ? [view, main] : [main, view]
                compare(top.taker, data.key)
                compare(text(took), "back")
                compare(took.pendingFiles, ["/tmp/one-box.pdf"])
                empty(other, "the other box")
                write(took, ""); took.clearAttachments()
            }
        }
        // Files of a message that didn't go while no box showed the chat go
        // into the window with its text.
        function test_files_given_back_meanwhile_move_too() {
            main.chatId = top.b
            top.drafts[top.a] = { text: "not sent", html: "<p>not sent</p>", media: [] }
            top.returned[top.a] = ["/tmp/given-back.pdf"]
            const view = openWindow()
            compare(text(view), "not sent")
            compare(view.pendingFiles, ["/tmp/given-back.pdf"])
            main.chatId = top.a
            empty(main, "the main window's box")
        }
        // A cloud file still being read as it moves is read again in its new
        // box; its first answer, for a box that hasn't got it, does nothing.
        function test_a_cloud_file_being_read_is_read_again() {
            main.attachCloud([{ web_url: "https://example.sharepoint.com/b.docx", name: "b.docx", kind: "docx", drive_id: "D", id: "I" }])
            const asked = () => filesBackend.mockCalls.filter(c => c[0] === "driveAction")
            compare(asked().length, 1)
            const view = openWindow()
            compare(main.pendingCloud.length, 0)
            compare(view.pendingCloud.map(c => [c.name, c.loading]), [["b.docx", true]])
            compare(asked().length, 2, "read for this box")
            compare(asked()[1].slice(2), asked()[0].slice(2), "the same file")
            const file = JSON.stringify({ file: { name: "b.docx", kind: "docx", object_url: "https://example.sharepoint.com/b.docx" }, thumbnail: "" })
            filesBackend.driveActionDone(asked()[0][1], file, "")
            compare([main.pendingCloud.length, view.pendingCloud[0].loading], [0, true])
            filesBackend.driveActionDone(asked()[1][1], file, "")
            compare([main.pendingCloud.length, view.pendingCloud[0].loading], [0, false])
        }
        // A pasted link's file still being read stays a pasted link's: it
        // goes with its link's own access, and the chat's people are checked
        // for it in the new box too.
        function test_a_pasted_link_being_read_stays_one() {
            const url = "https://example.sharepoint.com/c.docx"
            main.cloudAttachForTest().attachLink(url, top.a)
            const asked = () => filesBackend.mockCalls.filter(c => c[0] === "driveAction")
            const view = openWindow()
            compare(view.pendingCloud.map(c => [c.key, c.loading, c.linked]), [[url, true, true]])
            compare(asked().map(c => JSON.parse(c[3]).check_chat), [top.a, top.a])
            filesBackend.driveActionDone(asked()[1][1], JSON.stringify({ file: { name: "c.docx", kind: "docx", object_url: url }, thumbnail: "" }), "")
            compare(view.pendingCloud.map(c => [c.loading, c.link.scope, c.file.scope]), [[false, 3, "existingAccess"]])
        }

        // ---- Messages held since OST closed (TASK-1083) ----
        // They are the main window's: one goes into its chat's box when that
        // is empty, from the held file and under its own id. So the chat's
        // window never takes one, in the box, left in it or in it when OST
        // closed: its draft there and its item here would be two of it.
        function heldItem(id, words, files, more) {
            return Object.assign({ id: id, account: "8:orgid:me", chat: top.a, writtenMs: 1,
                                   message: { text: words, html: words ? "<p>" + words + "</p>" : "", media: [], importance: "", files: files, cloud: [], clip: null } }, more || {})
        }
        // The main window with `items` in the held file, read unless `later`.
        // `gone`: the files no longer on this device.
        function holding(items, gone, later) {
            chatBackend.mockReturns = Object.assign({}, top.store, { heldJson: JSON.stringify(items), missingFiles: JSON.stringify(gone || []), newHeldId: "77" })
            const store = createTemporaryObject(heldC, top)
            verify(store)
            backend.signedIn = true; backend.userMri = "8:orgid:me"
            if (!later) store.load([])
            main.heldStore = store
            return store
        }
        // The held `id` is in the main window's box, whole, and in no other;
        // Send sends it once, under its own id.
        function goesFromTheMainWindow(store, id, words, files, view) {
            tryCompare(main, "boxHeldId", id)
            compare([text(main), main.pendingFiles], [words, files])
            compare(store.item(id).message.files, files, "its files, as kept with it")
            compare(top.drafts[top.own], undefined, "no draft of it for the window")
            if (view) empty(view, "the window's box")
            chatBackend.mockCalls = []
            if (view) view.sendCompose()
            compare(sends().length, 0, "nothing to send in the window")
            main.sendCompose()
            const names = chatBackend.mockCalls.filter(c => /^send/.test(c[0]) && !/^send(Refusal|Typing)$/.test(c[0]))
            compare(names.length, 3, JSON.stringify(names))
            compare([names[0], names[2]], [["sendNextAs", top.a, id], ["sendNextAs", top.a, ""]])
            verify(/^sendFiles/.test(names[1][0]), names[1][0])
        }
        function test_a_held_message_stays_in_the_main_windows_box_data() {
            return [
                { tag: "as it was put there", typed: false, away: false },
                { tag: "typed in", typed: true, away: false },
                { tag: "another chat shown", typed: false, away: true },
                { tag: "typed in, another chat shown", typed: true, away: true }
            ]
        }
        function test_a_held_message_stays_in_the_main_windows_box(data) {
            const store = holding([heldItem("h1", "held one", ["/tmp/held.pdf"])])
            tryCompare(main, "boxHeldId", "h1")
            const words = data.typed ? "held one and more" : "held one"
            if (data.typed) write(main, words)
            if (data.away) main.chatId = top.b
            const view = openWindow()
            empty(view, "the window's box")
            // Closed and opened again: still.
            closeWindow(view)
            const again = openWindow()
            if (data.away) { empty(main, "the other chat's box"); main.chatId = top.a }
            goesFromTheMainWindow(store, "h1", words, ["/tmp/held.pdf"], again)
        }
        // In the box when OST closed: its text is the chat's draft, and the
        // window opens before the main window shows that chat.
        function test_one_in_the_box_when_ost_closed_stays_the_main_windows_data() {
            return [{ tag: "held file read", later: false }, { tag: "read after the window opened", later: true }]
        }
        function test_one_in_the_box_when_ost_closed_stays_the_main_windows(data) {
            main.chatId = top.b
            top.drafts[top.a] = { text: "held one and more", html: "<p>held one and more</p>", media: [] }
            const store = holding([heldItem("h1", "held one", ["/tmp/held.pdf"], { inBox: true, draftText: "held one and more" })], [], data.later)
            const view = openWindow()
            empty(view, "the window's box")
            if (data.later) store.load([])
            main.chatId = top.a
            goesFromTheMainWindow(store, "h1", "held one and more", ["/tmp/held.pdf"], view)
        }
        // The chat's own draft goes into the window, and the held message
        // that waited behind it comes into the main window's box. The window
        // closes: both are kept, each in its own.
        function test_one_that_waited_comes_as_the_draft_goes_to_the_window() {
            write(main, "my own draft")
            const store = holding([heldItem("h1", "held one", ["/tmp/held.pdf"])])
            wait(50)
            compare([text(main), main.boxHeldId], ["my own draft", ""])
            const view = openWindow()
            tryCompare(main, "boxHeldId", "h1")
            compare([text(main), text(view)], ["held one", "my own draft"])
            compare(view.pendingFiles, [], "nor its file")
            closeWindow(view)
            compare(top.drafts[top.own].text, "my own draft")
            compare([text(main), main.pendingFiles, main.boxHeldId], ["held one", ["/tmp/held.pdf"], "h1"])
            compare(store.item("h1").message.files, ["/tmp/held.pdf"])
            const again = openWindow()
            compare(text(again), "my own draft")
        }
        // The window's message goes back into a box no held message is in
        // yet: that one waits behind it, then comes.
        function test_the_windows_message_goes_back_ahead_of_one_that_waits_data() {
            return [{ tag: "text", words: "the window's", file: "" }, { tag: "file", words: "", file: "/tmp/one-box.pdf" }]
        }
        function test_the_windows_message_goes_back_ahead_of_one_that_waits(data) {
            main.chatId = top.b
            const store = holding([heldItem("h1", "held one", ["/tmp/held.pdf"])])
            const view = openWindow()
            const files = data.file ? [data.file] : []
            write(view, data.words); view.pendingFiles = files
            closeWindow(view)
            main.chatId = top.a
            wait(50)
            compare([text(main), main.pendingFiles, main.boxHeldId], [data.words, files, ""])
            verify(!store.item("h1").inBox)
            compare(store.item("h1").message.files, ["/tmp/held.pdf"])
            write(main, ""); main.clearAttachments()
            goesFromTheMainWindow(store, "h1", "held one", ["/tmp/held.pdf"], null)
        }
        // One whose files are all gone is in the box and shows nothing: the
        // window's message doesn't go in with it, to go under its id.
        function test_one_that_shows_nothing_keeps_its_box_data() {
            return [
                { tag: "text", words: "the window's", files: [], away: false },
                { tag: "file", words: "", files: ["/tmp/one-box.pdf"], away: false },
                { tag: "text, another chat shown", words: "the window's", files: [], away: true },
                { tag: "file, another chat shown", words: "", files: ["/tmp/one-box.pdf"], away: true }
            ]
        }
        function test_one_that_shows_nothing_keeps_its_box(data) {
            const store = holding([heldItem("h1", "", ["/tmp/gone.pdf"])], ["/tmp/gone.pdf"])
            tryVerify(() => !!store.item("h1").inBox)
            empty(main, "its file is gone")
            const view = openWindow()
            write(view, data.words); view.pendingFiles = data.files
            if (data.away) main.chatId = top.b
            closeWindow(view)
            main.chatId = top.a
            wait(50)
            empty(main, "the main window's box")
            compare(store.item("h1").message.files, ["/tmp/gone.pdf"], "what is held stays as it was")
            const again = openWindow()
            compare([text(again), again.pendingFiles], [data.words, data.files], "the window's, there again")
        }

        // The window says it closes while its chat is still loaded.
        function test_the_window_gives_its_message_back_before_its_chat_goes() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChatWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, null, { chatId: top.a, chatName: "One box" })
            verify(w)
            compare([w.conversation.ownDraft, w.conversation.draftChat], [true, top.own])
            const order = []
            w.leaving.connect(() => order.push(chatBackend.mockCalls.some(x => x[0] === "closeChatWindow")))
            w.show(); w.close()
            compare(order, [false])
            verify(chatBackend.mockCalls.some(x => x[0] === "closeChatWindow"))
        }
    }
}
