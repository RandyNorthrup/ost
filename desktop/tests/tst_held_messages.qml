// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Messages you pressed Send on that hadn't gone when OST closed (TASK-1083
// #2, #4-#6): kept in the account's held file (HeldMessages.qml, ChatBackend
// held_json / set_held), and after a restart held: never sent by themselves.
// A chat's go into its box one at a time when the box is empty, and go only
// at Send, under their own id; a chat's own draft is never touched; one in
// the box when OST closed comes back once, with your last typing; one for a
// chat not made yet goes back to the New chat form. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend {
        id: backend
        signedIn: true
        userMri: "8:orgid:me"
        mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What it still reads from Main.qml's context.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string chat: "19:held@thread.v2"
    function m(text) { return { text: text, html: "", media: [], importance: "", files: [], cloud: [], clip: null } }
    function item(id, text, extra) { return Object.assign({ id: id, account: "8:orgid:me", chat: top.chat, writtenMs: 1, message: top.m(text) }, extra || {}) }
    // One waiting in this run (Main's heldLive: no writtenMs of its own).
    function liveItem(id, text) { const i = top.item(id, text); delete i.writtenMs; return i }

    Component {
        id: heldComponent
        Ost.HeldMessages { chats: chatBackend; account: backend }
    }

    TestCase {
        name: "HeldMessages"
        when: windowShown

        // The held file as `items`, and the chat's draft `draft` (draftJson's
        // form, "" none).
        function restart(items, draft) {
            chatBackend.mockCalls = []
            chatBackend.mockReturns = ({ heldJson: JSON.stringify(items), draftJson: () => draft || "", missingFiles: "[]", newHeldId: "77" })
            const held = createTemporaryObject(heldComponent, top)
            verify(held)
            held.load()
            return held
        }
        function conversation(held) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: top.chat, chatName: "Held", isGroup: true, messages: [], heldStore: held })
            verify(conv)
            // (Plain text goes by its signal, as Main.qml has it.)
            conv.send.connect(text => chatBackend.sendMessage(text))
            waitForRendering(conv)
            return conv
        }
        function sends() {
            return chatBackend.mockCalls.filter(c => /^send(Message|Rich|RichMedia|Files|FilesHtml|WithClip|WithClipTo|Compose)/.test(c[0]))
        }
        function text(conv) { return conv.plainText().replace(/\uFFFC/g, "").trim() }

        // #6: a restart with a held message for the open chat and an empty
        // box: it's in the box, and nothing goes until Send.
        function test_after_a_restart_nothing_goes_without_send() {
            const held = restart([top.item("h1", "held one"), top.item("h2", "held two")], "")
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(text(conv), "held one")
            compare(conv.waitingLineForTest().text, "A message wasn't sent before OST closed")
            compare(conv.waitingLineForTest().visible, true)
            wait(1500)
            compare(sends().length, 0, "nothing sent without Send")
            compare(conv.boxHeldId, "h1", "one at a time")
            verify(held.item("h1").inBox, "marked as in the box")
            // Send: under its own id (the outbox has it, so it's never held
            // again), then the next comes when the box is empty.
            chatBackend.mockCalls = []
            conv.sendCompose()
            const names = chatBackend.mockCalls.map(c => c[0])
            const set = names.indexOf("sendNextAs")
            verify(set >= 0, JSON.stringify(names))
            compare(chatBackend.mockCalls[set].slice(1), [top.chat, "h1"])
            // (It went, and was let go, between the id set and cleared.)
            const went = names.indexOf("setHeld")
            verify(went > set && went < names.lastIndexOf("sendNextAs"), JSON.stringify(names))
            const cleared = chatBackend.mockCalls.filter(c => c[0] === "sendNextAs" && c[2] === "")
            compare(cleared.length, 1, "cleared right after")
            compare(held.item("h1"), null, "let go once the outbox has it")
            tryCompare(conv, "boxHeldId", "h2")
            compare(text(conv), "held two")
        }

        // A chat with its own draft: the draft stays, untouched; the held
        // message waits behind it.
        function test_a_chats_own_draft_is_untouched_and_the_held_waits() {
            const held = restart([top.item("h1", "held one")], JSON.stringify({ text: "my own draft" }))
            const conv = conversation(held)
            tryVerify(() => text(conv) === "my own draft")
            wait(1000)
            compare(text(conv), "my own draft")
            compare(conv.boxHeldId, "")
            compare(held.item("h1").inBox, undefined, "not put in the box")
            compare(chatBackend.mockCalls.filter(c => c[0] === "saveDraft" || c[0] === "setDraft").length, 0, "the draft isn't written")
            compare(conv.waitingLineForTest().visible, true, "the line says one is held")
            compare(sends().length, 0)
            // The box emptied while the chat's draft is still kept (not
            // written yet): the held one still waits; the draft is the chat's.
            conv.composeForTest().clear()
            wait(600)
            compare(conv.boxHeldId, "", "put in over the chat's kept draft")
        }

        // In the box when OST closed (a crash): back once, its text from the
        // chat's draft (your last typing), its files from the item.
        function test_one_in_the_box_at_a_crash_comes_back_once_with_the_last_typing() {
            const it = top.item("h1", "held one", { inBox: true, draftText: "held one and more" })
            it.message.files = ["/home/u/report.pdf"]
            const held = restart([it, top.item("h2", "held two")], JSON.stringify({ text: "held one and more" }))
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(text(conv), "held one and more", "once, with the last typing")
            compare(conv.pendingFiles, ["/home/u/report.pdf"])
            wait(800)
            compare(text(conv), "held one and more", "not added again")
            compare(sends().length, 0)
        }

        // In the box when OST closed, but the chat's draft now isn't the one
        // saved with it: (a) left in the box, then another device's draft
        // roamed in; (b) a crash right after it went into the box (no draft
        // of its own), then another device's draft. The draft is shown and
        // stays the chat's; the held one waits behind it, unsent, and Send
        // there doesn't let it go.
        function test_another_devices_draft_isnt_taken_as_the_held_ones() {
            for (const own of ["held one", undefined]) {
                const extra = own === undefined ? { inBox: true } : { inBox: true, draftText: own }
                const held = restart([top.item("h1", "held one", extra)], JSON.stringify({ text: "from my phone" }))
                const conv = conversation(held)
                tryVerify(() => text(conv) === "from my phone")
                wait(400)
                compare(conv.boxHeldId, "", "the draft taken as the held message's")
                verify(!held.item("h1").inBox)
                compare(held.count(top.chat), 1)
                conv.sendCompose()
                verify(held.item("h1") !== null, "sending the draft let the held one go")
                conv.destroy()
            }
        }

        // Your own draft goes (sent, or emptied): the held one comes into
        // the box without a chat change.
        function test_after_your_own_draft_goes_the_held_one_comes() {
            const held = restart([top.item("h1", "held one")], JSON.stringify({ text: "mine" }))
            const conv = conversation(held)
            tryVerify(() => text(conv) === "mine")
            conv.composeForTest().clear()
            // (Looked at as the box empties: the draft is still kept then.)
            wait(50)
            compare(conv.boxHeldId, "")
            // (The backend's kept draft goes at the save, 400 ms later.)
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { draftJson: "" })
            tryCompare(conv, "boxHeldId", "h1", 3000)
            compare(text(conv), "held one")
        }

        // Files go without the outbox: held (never put in a box again)
        // until they're posted. Not posted, the message is back in the open
        // chat's box (`box`): the held one's, under its id again. In its
        // chat's kept draft (another chat was open), it's that draft's: let
        // go, never back a second time. Nowhere (another sign-in since): it
        // comes back held.
        function test_files_are_held_until_posted_data() {
            return [
                { tag: "posted", place: null, held: false, again: false },
                { tag: "back in the box", place: "box", held: true, again: true },
                { tag: "in the chat's draft", place: "draft", held: false, again: false },
                { tag: "nowhere", place: "", held: true, again: false },
            ]
        }
        function test_files_are_held_until_posted(d) {
            const it = top.item("h1", "with a file")
            it.message.files = ["/home/u/report.pdf"]
            const held = restart([it], "")
            chatBackend.currentChatId = top.chat
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            // (Saved as the chat's draft while it's in the box, as typing is.)
            tryVerify(() => held.item("h1").draftText === "with a file")
            chatBackend.mockCalls = []
            conv.sendCompose()
            const sent = chatBackend.mockCalls.filter(c => /^sendFiles/.test(c[0]))
            compare(sent.length, 1, JSON.stringify(chatBackend.mockCalls.map(c => c[0])))
            compare(conv.boxHeldId, "")
            verify(held.item("h1").posting, "let go before its file was posted")
            wait(300)
            compare(conv.boxHeldId, "", "put in the box again while its file goes")
            if (d.place === null) chatBackend.heldFilesSent("h1")
            else {
                // (The box took it: it's in the box, as onComposeReturned puts it.)
                if (d.place === "box") conv.returnToBox({ text: "with a file", html: "", media: [] })
                chatBackend.heldFilesBack("h1", d.place)
            }
            if (!d.held) {
                compare(held.item("h1"), null, "still held")
                wait(300)
                compare(conv.boxHeldId, "")
                return
            }
            verify(!held.item("h1").posting)
            tryCompare(conv, "boxHeldId", "h1")
            compare(text(conv), "with a file", "once")
            chatBackend.mockCalls = []
            conv.sendCompose()
            compare(chatBackend.mockCalls.filter(c => c[0] === "sendNextAs" && c[2] === "h1").length, 1, "under its id again")
        }
        // A pasted picture goes up before its message: until the outbox has
        // the message, the held one is its only copy on disk, so it's kept
        // until then, and OST closed meanwhile, it comes back held.
        function test_one_with_a_picture_is_held_until_its_safe() {
            const src = "file:///tmp/ost-test-held.png"
            const held = restart([top.item("h1", "see this"), top.item("h2", "no picture")], "")
            chatBackend.currentChatId = top.chat
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            const box = conv.composeForTest()
            box.insertMedia({ kind: "pasted", src: src, path: src, title: "image", width: 8, height: 8 })
            box.richForTest().mockReturns = ({ exportHtml: "see this <img src=\"" + src + "\">" })
            chatBackend.mockCalls = []
            conv.sendCompose()
            compare(sends().length, 1, JSON.stringify(chatBackend.mockCalls.map(c => c[0])))
            verify(held.item("h1"), "let go before its picture was up")
            verify(held.item("h1").posting)
            const file = JSON.parse(chatBackend.mockCalls.filter(c => c[0] === "setHeld").pop()[1])
            compare(file.map(i => i.id), ["h1", "h2"], "in the file still")
            // (The next one's turn meanwhile, and one without pictures is
            // the outbox's at once.)
            tryCompare(conv, "boxHeldId", "h2")
            conv.sendCompose()
            compare(held.item("h2"), null)
            chatBackend.heldFilesSent("h1")
            compare(held.item("h1"), null, "still held")
            // OST closed while the picture went up.
            const again = restart(file, "")
            verify(!again.item("h1").posting)
            compare(again.count(top.chat), 2)
        }

        // What the held file has now.
        function file() { return JSON.parse(chatBackend.mockCalls.filter(c => c[0] === "setHeld").pop()[1]) }

        // RichText's importer and export in a box, as far as these need them.
        function realHtml(conv, html) {
            const box = conv.composeForTest()
            box.richForTest().mockReturns = ({ exportHtml: html, importHtml: h => { box.insertHtmlAt(0, h) } })
        }
        // (Its importer alone.)
        function readsHtml(conv) {
            const box = conv.composeForTest()
            box.richForTest().mockReturns = ({ importHtml: h => { box.insertHtmlAt(0, h) } })
        }

        // A new chat's first message whose chat was just made: it waits no
        // longer, and its file or picture is still going up. It's held
        // until that's done (it was let go at once, and OST closed then
        // lost it), whether it waited in this run only or was held since
        // the last start and sent again from the New chat form. No line
        // says meanwhile that it wasn't sent. Not gone after all, one of
        // this run's is its box's, as any message; the other is held on.
        function test_a_first_message_is_held_while_its_files_go_up_data() {
            const out = []
            for (const since of [false, true]) for (const kind of ["file", "picture"]) for (const end of ["posted", "box"])
                out.push({ tag: (since ? "held since the last start, " : "this run's, ") + kind + ", " + end, since: since, kind: kind, end: end })
            return out
        }
        function test_a_first_message_is_held_while_its_files_go_up(d) {
            const src = "file:///tmp/ost-test-held.png"
            const html = "the first" + (d.kind === "picture" ? " <img src=\"" + src + "\" width=\"8\" height=\"8\">" : "")
            const first = Object.assign(top.m("the first"), { html: html, heldId: "n1", heldBy: "8:orgid:me" })
            if (d.kind === "file") first.files = ["/home/u/report.pdf"]
            else first.media = [{ kind: "pasted", src: src, path: src, title: "image", width: 8, height: 8 }]
            const formless = { id: "n1", account: "8:orgid:me", chat: "", people: [{ id: "8:orgid:a", name: "A" }], topic: "", message: first }
            const held = restart(d.since ? [formless] : [], "")
            chatBackend.currentChatId = top.chat
            const conv = conversation(held)
            // Send in the form: it waits for its chat (Main's heldLive).
            held.setLive([formless])
            compare(held.restored.length, 0)
            compare(file().map(i => i.id), ["n1"])
            // Its chat is made: it goes from the box, and waits no longer.
            realHtml(conv, html)
            conv.adoptAndSend(first)
            held.setLive([])
            compare(sends().length, 1, JSON.stringify(chatBackend.mockCalls.map(c => c[0])))
            const kept = file()
            compare(kept.map(i => [i.id, i.chat, i.posting]), [["n1", top.chat, true]], "let go while its " + d.kind + " goes up")
            compare(kept[0].message.files, first.files)
            compare(kept[0].message.media.map(m => m.path), first.media.map(m => m.path))
            compare(conv.waitingLineForTest().visible, false, "said as not sent while it goes")
            wait(300)
            compare(conv.boxHeldId, "", "in the box again while it goes")
            // OST closed now: it's in its chat's box, to send.
            const next = restart(kept, "")
            const after = conversation(null)
            realHtml(after, html)
            after.heldStore = next
            tryCompare(after, "boxHeldId", "n1")
            compare(text(after), "the first")
            compare(after.pendingFiles, first.files)
            compare(after.composeForTest().mediaInUse().map(m => m.path), first.media.map(m => m.path))
            after.destroy()
            if (d.end === "posted") {
                chatBackend.heldFilesSent("n1")
                compare(held.item("n1"), null, "still held")
                return
            }
            conv.returnToBox({ text: "the first", html: "", media: [] })
            chatBackend.heldFilesBack("n1", "box")
            compare(held.item("n1") !== null, d.since)
            compare(conv.boxHeldId, d.since ? "n1" : "")
            compare(conv.waitingLineForTest().visible, d.since)
        }

        // What you change in the box is what's held: after a restart a file
        // or a clip you took out stays out and one you added is there. A
        // file that wasn't there when it came into the box isn't lost by
        // that.
        function test_what_you_took_out_stays_out_after_a_restart() {
            const it = top.item("h1", "two files")
            it.message.files = ["/home/u/a.pdf", "/media/usb/gone.pdf", "/home/u/b.pdf"]
            it.message.cloud = [{ key: "k1", name: "One.docx" }, { key: "k2", name: "Two.docx" }]
            it.message.clip = { id: "o1", url: "https://x/o1", path: "/rec/held.mp4", thumb: "" }
            const held = restart([it], "")
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { missingFiles: JSON.stringify(["/media/usb/gone.pdf"]) })
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.pendingFiles, ["/home/u/a.pdf", "/home/u/b.pdf"])
            conv.pendingFiles = ["/home/u/b.pdf", "/home/u/c.pdf"]
            compare(file()[0].message.files, ["/home/u/b.pdf", "/home/u/c.pdf", "/media/usb/gone.pdf"], "its files as they were")
            conv.cloudAttachForTest().pending = conv.pendingCloud.filter(c => c.key !== "k1")
            compare(file()[0].message.cloud.map(c => c.key), ["k2"], "its cloud files as they were")
            conv.composeForTest().videoClip = null
            compare(file()[0].message.clip, null, "its clip as it was")
            const kept = file()
            // Its chat left: the box is emptied, the held one isn't.
            conv.chatId = "19:elsewhere@thread.v2"
            wait(100)
            compare(held.item("h1").message.files.length, 3)
            const again = restart(kept, "")
            const after = conversation(again)
            tryCompare(after, "boxHeldId", "h1")
            compare(after.pendingFiles, ["/home/u/b.pdf", "/home/u/c.pdf", "/media/usb/gone.pdf"])
            compare(after.pendingCloud.map(c => c.key), ["k2"])
            compare(after.composeForTest().videoClip, null, "the clip is back")
            compare(sends().length, 0)
        }

        // Changed in the box, then sent with its file: held as it went, not
        // as it once was, and without the file that wasn't there.
        function test_one_going_up_is_held_as_it_went() {
            const it = top.item("h1", "old text")
            it.message.files = ["/home/u/report.pdf", "/media/usb/gone.pdf"]
            const held = restart([it], "")
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { missingFiles: JSON.stringify(["/media/usb/gone.pdf"]) })
            chatBackend.currentChatId = top.chat
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.composeForTest().setDraftState({ text: "new text", html: "", media: [] })
            conv.sendCompose()
            const kept = file()
            compare([kept[0].posting, kept[0].message.text, kept[0].draftText], [true, "new text", undefined])
            compare(kept[0].message.files, ["/home/u/report.pdf"])
            // Not gone after all, and its file taken out then.
            conv.returnToBox({ text: "new text", html: "", media: [] })
            conv.pendingFiles = ["/home/u/report.pdf"]
            chatBackend.heldFilesBack("h1", "box")
            tryCompare(conv, "boxHeldId", "h1")
            conv.pendingFiles = []
            compare(file()[0].message.files, [], "the file that wasn't sent is in it again")
            const after = conversation(restart(kept, ""))
            tryCompare(after, "boxHeldId", "h1")
            compare(text(after), "new text")
        }

        // Its text deleted in the box, its file kept: no text after a
        // restart either.
        function test_a_text_you_deleted_stays_deleted_after_a_restart() {
            const it = top.item("h1", "not this")
            it.message.files = ["/home/u/a.pdf"]
            const held = restart([it], "")
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            tryVerify(() => held.item("h1").draftText === "not this")
            conv.composeForTest().clear()
            tryVerify(() => held.item("h1").draftText === "")
            compare(conv.pendingFiles, ["/home/u/a.pdf"])
            const again = restart(file(), "")
            const after = conversation(again)
            tryCompare(after, "boxHeldId", "h1")
            compare(text(after), "", "the deleted text is back")
            compare(after.pendingFiles, ["/home/u/a.pdf"])
        }

        // The backend's drafts, as far as these need them.
        function realDrafts(kept) {
            const drafts = kept || {}
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, {
                draftJson: c => drafts[c] || "",
                saveDraft: (c, t, h, m) => { if (t.trim()) drafts[c] = JSON.stringify({ text: t, html: h, media: JSON.parse(m || "[]") }); else delete drafts[c] }
            })
            return drafts
        }

        // An edited clip is rendered, and its parts deleted, while its
        // message waits: held with the rendered file from then on, wherever
        // the clip is. OST closed before it was up lost it.
        function test_a_rendered_clip_is_held_as_rendered_data() {
            return [
                { tag: "a first message, its chat open", first: true, leave: false },
                { tag: "a first message, its chat left", first: true, leave: true },
                { tag: "held since the last start, its chat open", first: false, leave: false },
                { tag: "held since the last start, its chat left", first: false, leave: true },
            ]
        }
        function test_a_rendered_clip_is_held_as_rendered(d) {
            const it = top.item("h1", "with a clip")
            it.message.clip = { spec: { segments: [{ path: "/rec/part.mp4" }] }, path: "", thumb: "" }
            const held = restart(d.first ? [] : [it], "")
            realDrafts()
            const conv = conversation(held)
            // (Main's heldLiveSave.)
            conv.heldLiveChanged.connect(() => held.setLive(conv.heldLiveItems()))
            if (d.first) conv.adoptAndSend(Object.assign({ heldId: "h1" }, it.message))
            else tryCompare(conv, "boxHeldId", "h1")
            compare(file()[0].id, "h1")
            compare(file()[0].message.clip.path, "")
            if (d.leave) {
                conv.chatId = "19:elsewhere@thread.v2"
                tryVerify(() => !conv.composeForTest().videoClip)
            }
            backend.clipRendered(JSON.stringify({ source: "/rec/part.mp4", path: "/rec/whole.mp4", duration: 3 }))
            compare(file().map(i => [i.id, i.message.clip.path]), [["h1", "/rec/whole.mp4"]])
            compare(sends().length, 0)
        }

        // A first message waiting in its box for its clip is held with what
        // you change in it meanwhile.
        function test_a_waiting_first_message_is_held_with_its_quote_and_time() {
            const held = restart([], "")
            realDrafts()
            const conv = conversation(held)
            conv.heldLiveChanged.connect(() => held.setLive(conv.heldLiveItems()))
            conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("first"), { clip: { path: "/rec/a.mp4", spec: null, thumb: "" } }))
            conv.quoting = { message_id: "5", sender_mri: "8:orgid:a", sender_name: "Ann", preview: "Lunch?" }
            conv.composeForTest().scheduleAt = 4102444800000
            tryVerify(() => (file()[0].message.quote || {}).message_id === "5")
            compare(file()[0].message.scheduleAt, 4102444800000)
        }

        // Another device's draft comes while a held message with files,
        // cloud files and a clip is in the box, or was left in it: that
        // draft is shown without them, and the held one waits with them.
        function test_another_devices_draft_doesnt_take_whats_attached_data() {
            return [{ tag: "its chat open", leave: false }, { tag: "its chat left", leave: true }]
        }
        function test_another_devices_draft_doesnt_take_whats_attached(d) {
            const it = top.item("h1", "held one")
            it.message.files = ["/home/u/a.pdf"]
            it.message.cloud = [{ key: "k1", name: "One.docx" }]
            it.message.clip = { id: "o1", url: "https://x/o1", path: "/rec/held.mp4", thumb: "" }
            const held = restart([it], "")
            const drafts = realDrafts()
            const conv = conversation(held)
            const attached = () => [conv.pendingFiles, conv.pendingCloud.map(c => c.key), (conv.composeForTest().videoClip || {}).path || ""]
            tryCompare(conv, "boxHeldId", "h1")
            compare(attached(), [["/home/u/a.pdf"], ["k1"], "/rec/held.mp4"])
            backend.mockCalls = []
            if (d.leave) {
                conv.chatId = "19:elsewhere@thread.v2"
                wait(100)
                drafts[top.chat] = JSON.stringify({ text: "from my phone" })
                conv.chatId = top.chat
            } else {
                drafts[top.chat] = JSON.stringify({ text: "from my phone" })
                chatBackend.draftArrived(top.chat)
            }
            tryVerify(() => held.item("h1").inBox === false)
            compare(text(conv), "from my phone")
            compare(attached(), [[], [], ""], "the draft has the held one's")
            compare(conv.boxHeldId, "")
            wait(600)
            const m = held.item("h1").message
            compare([m.text, m.files, m.cloud.map(c => c.key), m.clip.path], ["held one", ["/home/u/a.pdf"], ["k1"], "/rec/held.mp4"])
            compare(backend.mockCalls.filter(c => c[0] === "removeRecorderFile").length, 0, "its recording is deleted")
            // That draft gone, the held one comes, whole.
            conv.composeForTest().clear()
            tryCompare(conv, "boxHeldId", "h1", 3000)
            compare(text(conv), "held one")
            compare(attached(), [["/home/u/a.pdf"], ["k1"], "/rec/held.mp4"])
            compare(sends().length, 0)
        }

        // What you wrote in a held message in the box, and its delivery
        // option, are its own: another device's draft comes beside them (on
        // the banner), and only taking that one puts the held one behind it,
        // with all of it. (It was in the box as the chat's draft and held
        // behind it too, to be sent twice.)
        function test_what_you_wrote_in_it_waits_with_it() {
            const held = restart([top.item("h1", "held one")], "")
            const drafts = realDrafts()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            tryVerify(() => held.item("h1").draftText === "held one")
            const theirs = { id: "9", text: "from my phone", time: 1 }
            const comes = d => { drafts[top.chat] = JSON.stringify(d); chatBackend.draftArrived(top.chat) }
            comes({ text: "held one", conflict: theirs })
            compare(conv.boxHeldId, "h1", "behind its own draft")
            compare(conv.composeForTest().draftConflict, true)
            conv.composeForTest().setDraftState({ text: "held one and more", html: "", media: [] })
            conv.composeForTest().importance = "urgent"
            tryVerify(() => held.item("h1").draftText === "held one and more")
            comes({ text: "held one and more", conflict: theirs })
            compare(conv.boxHeldId, "h1")
            compare(text(conv), "held one and more")
            // "Use this version".
            comes({ text: "from my phone" })
            compare(text(conv), "from my phone")
            compare(conv.boxHeldId, "")
            const m = file()[0].message
            compare([file()[0].inBox, m.text, m.importance], [false, "held one and more", "urgent"])
            conv.composeForTest().clear()
            tryCompare(conv, "boxHeldId", "h1", 3000)
            compare(text(conv), "held one and more")
            compare(conv.composeForTest().importance, "urgent")
            // Taken off again: not back after a restart.
            conv.composeForTest().importance = ""
            tryVerify(() => file()[0].message.importance === "")
            compare(sends().length, 0)
        }

        // Send pressed, waiting for its clip: another device's draft
        // changes nothing in it.
        function test_a_draft_doesnt_replace_one_waiting_for_its_clip() {
            const held = restart([], "")
            const drafts = realDrafts()
            const conv = conversation(held)
            conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("first"), { clip: { path: "/rec/a.mp4", spec: null, thumb: "" } }))
            verify(conv.sendAfterClipForTest())
            tryVerify(() => !!drafts[top.chat])
            drafts[top.chat] = JSON.stringify({ text: "from my phone" })
            chatBackend.draftArrived(top.chat)
            compare(text(conv), "first", "another text goes with its clip")
            verify(conv.sendAfterClipForTest())
        }

        // A message comes into the box a held one is in: New chat's, sent to
        // somebody you have a chat with (that chat is open behind the form),
        // or one that couldn't go. It goes, or is there, alone; the held
        // one, with what you wrote in it, comes back whole after it. (It came
        // back without what you wrote, or was put together with the other.)
        function test_a_message_into_its_box_leaves_the_held_one_whole_data() {
            return [{ tag: "sent from New chat", how: "sent" }, { tag: "back, it couldn't go", how: "back" },
                    { tag: "from New chat, refused", how: "refused" }, { tag: "from New chat, refused, the chat just opened", how: "refused", opened: true },
                    { tag: "from New chat, its clip not stored", how: "clip" }, { tag: "from New chat, its clip not stored, the chat closed", how: "clip", closed: true }]
        }
        function test_a_message_into_its_box_leaves_the_held_one_whole(d) {
            const it = top.item("h1", "held one")
            it.message.files = ["/home/u/a.pdf"]
            const held = restart([it], "")
            realDrafts()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.composeForTest().setDraftState({ text: "held one and more", html: "", media: [] })
            readsHtml(conv)
            const calls = n => chatBackend.mockCalls.filter(c => c[0] === n).map(c => c.slice(1))
            const n1 = Object.assign({ heldId: "n1" }, top.m("the other"), { files: ["/home/u/b.pdf"] })
            if (d.opened) {
                conv.chatId = "19:elsewhere@thread.v2"
                wait(100)
                conv.chatId = top.chat
            }
            if (d.how === "refused") {
                chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendRefusal: "Too large" })
                verify(conv.adoptAndSend(n1))
                chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendRefusal: "" })
            } else if (d.how === "clip") {
                verify(conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("the other"), { clip: { path: "/rec/a.mp4", spec: null, thumb: "" } })))
                compare([text(conv), conv.boxHeldId], ["held one and more", "h1"], "not beside the box")
                if (d.closed) { conv.chatId = "19:elsewhere@thread.v2"; wait(100) }
                chatBackend.videoClipUploaded("/rec/a.mp4", JSON.stringify({ error: "offline" }))
                if (d.closed) conv.chatId = top.chat
                compare(conv.composeForTest().videoClip.path, "/rec/a.mp4")
            }
            if (d.how === "refused" || d.how === "clip") {
                compare(text(conv), "the other")
                compare(conv.pendingFiles, d.how === "clip" ? [] : ["/home/u/b.pdf"])
                compare(held.item("h1").message.files, ["/home/u/a.pdf"])
                compare(sends().length, 0)
                // (Sent from the box, it goes under its own id.)
                compare(conv.boxHeldId, "n1")
                conv.clearFiles()
                conv.composeForTest().videoClip = null
                conv.composeForTest().clear()
            } else if (d.how === "back") {
                chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { takeReturned: true })
                chatBackend.composeReturned(top.chat, JSON.stringify({ text: "the other", qtHtml: true, html: "<p>the other</p>", media: [], files: ["/home/u/b.pdf"] }))
                compare(text(conv), "the other")
                compare(conv.pendingFiles, ["/home/u/b.pdf"])
                compare(sends().length, 0)
                conv.clearFiles()
                conv.composeForTest().clear()
            } else {
                const went = []
                conv.send.connect(t => went.push([t, conv.pendingFiles.length]))
                verify(conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("the other"))))
                compare(went.map(w => w[0]), ["the other"])
                compare(sends(), [["sendMessage", "the other"]], "the held one's file went")
                compare(calls("sendNextAs"), [[top.chat, "n1"], [top.chat, ""]], "not under its id")
                compare([text(conv), conv.boxHeldId], ["held one and more", "h1"], "the held one left its box")
            }
            verify(held.item("h1") !== null, "let go")
            tryCompare(conv, "boxHeldId", "h1", 3000)
            compare(text(conv), "held one and more")
            compare(conv.pendingFiles, ["/home/u/a.pdf"])
        }

        // One from New chat with a clip and files, the clip's message going
        // without them: they're in the box for the next message, never
        // among the held one's.
        function test_a_first_messages_files_arent_the_held_ones() {
            const it = top.item("h1", "held one")
            it.message.files = ["/home/u/a.pdf"]
            const held = restart([it], "")
            realDrafts()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("the other"), { files: ["/home/u/b.pdf"], clip: { path: "/rec/a.mp4", spec: null, thumb: "" } }))
            compare(conv.pendingFiles, ["/home/u/b.pdf"])
            compare(held.item("h1").message.files, ["/home/u/a.pdf"])
            compare(conv.boxHeldId, "")
        }

        // New chat's first message to somebody whose chat holds a draft of
        // yours (it goes beside the box, TASK-1071), and OST quits before it
        // went: after the restart it's there once, held, and the draft is as
        // you left it. (TASK-1071 alone put it into the draft at the quit:
        // with the held file it would have been there twice.)
        function test_a_first_message_and_the_chats_draft_are_each_there_once_data() {
            return [
                { tag: "its file going up", files: ["/home/u/a.pdf"], clip: null },
                { tag: "its clip being stored", files: [], clip: { path: "/rec/a.mp4", spec: null, thumb: "/rec/a.jpg" } },
                { tag: "its clip being rendered", files: [], clip: { path: "", spec: { segments: [{ path: "/rec/part.mp4" }] }, thumb: "" } },
                { tag: "its clip not stored, its chat closed", files: [], clip: { path: "/rec/a.mp4", spec: null, thumb: "" }, closed: true },
            ]
        }
        function test_a_first_message_and_the_chats_draft_are_each_there_once(d) {
            const held = restart([], "")
            const mine = JSON.stringify({ text: "my own" })
            const drafts = realDrafts({ [top.chat]: mine })
            const conv = conversation(held)
            conv.heldLiveChanged.connect(() => held.setLive(conv.heldLiveItems()))
            tryVerify(() => text(conv) === "my own")
            conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("the first"), { files: d.files, clip: d.clip }))
            compare(text(conv), "my own")
            if (d.closed) {
                conv.chatId = "19:elsewhere@thread.v2"
                wait(100)
                chatBackend.videoClipUploaded("/rec/a.mp4", JSON.stringify({ error: "offline" }))
            }
            const kept = file()
            compare(kept.map(i => [i.id, i.chat]), [["n1", top.chat]])
            // (The quit, as onAboutToQuit does it.)
            backend.mockCalls = []
            held.quitting = true
            conv.saveDraft(conv.draftChat)
            conv.discardClips()
            compare(backend.mockCalls.filter(c => c[0] === "removeRecorderFile"), [], "its recording goes")
            compare(JSON.parse(drafts[top.chat]).text, "my own", "in the draft too")
            compare(file(), kept)
            conv.destroy()
            // The next start.
            const next = restart(kept, "")
            realDrafts(drafts)
            const after = conversation(next)
            readsHtml(after)
            tryVerify(() => text(after) === "my own")
            wait(300)
            compare(text(after), "my own")
            compare([after.boxHeldId, next.count(top.chat), after.waitingLineForTest().visible], ["", 1, true])
            after.composeForTest().clear()
            tryCompare(after, "boxHeldId", "n1", 3000)
            compare(text(after), "the first")
            compare(after.pendingFiles, d.files)
            compare(!!after.composeForTest().videoClip, !!d.clip)
            compare(sends().length, 0)
        }

        // A draft an earlier version wrote, with a first message that hadn't
        // gone in it: a draft as any, nothing is held for it.
        function test_a_draft_from_before_stays_a_draft() {
            const held = restart([], "")
            const drafts = realDrafts({ [top.chat]: JSON.stringify({ text: "the first\nmy own" }) })
            const conv = conversation(held)
            tryVerify(() => text(conv).indexOf("my own") > 0)
            wait(300)
            compare(text(conv).split("the first").length, 2)
            compare([conv.boxHeldId, held.restored.length, conv.waitingLineForTest().visible], ["", 0, false])
            conv.saveDraft(top.chat)
            verify(drafts[top.chat].indexOf("the first") >= 0)
        }

        // One that waits beside the box for its clip: the line says so (no
        // box shows it). It goes under its own id and is let go, but with a
        // picture only once that is up.
        function test_one_beside_the_box_is_let_go_once_it_went_data() { return [{ tag: "text", media: [] }, { tag: "with a picture", media: [{ kind: "pasted", src: "file:///tmp/ost-test-held.png", path: "/tmp/ost-test-held.png" }] }] }
        function test_one_beside_the_box_is_let_go_once_it_went(d) {
            const held = restart([], "")
            realDrafts({ [top.chat]: JSON.stringify({ text: "my own" }) })
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendWithClipTo: true })
            const conv = conversation(held)
            conv.heldLiveChanged.connect(() => held.setLive(conv.heldLiveItems()))
            tryVerify(() => text(conv) === "my own")
            compare(conv.waitingLineForTest().visible, false)
            conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("the first"), { html: "<p>the first</p>", media: d.media, clip: { path: "/rec/a.mp4", spec: null, thumb: "" } }))
            compare([conv.waitingLineForTest().visible, conv.waitingLineForTest().text], [true, "A message is waiting to be sent"])
            chatBackend.mockCalls = []
            chatBackend.videoClipUploaded("/rec/a.mp4", JSON.stringify({ id: "v1", url: "https://x/v1" }))
            compare(sends().map(c => [c[0], c[1]]), [["sendWithClipTo", top.chat]])
            compare(chatBackend.mockCalls.filter(c => c[0] === "sendNextAs").map(c => c.slice(1)), [[top.chat, "n1"], [top.chat, ""]])
            compare(file().map(i => [i.id, i.chat, i.posting, (i.message.clip || {}).id]), d.media.length ? [["n1", top.chat, true, "v1"]] : [])
            compare(conv.waitingLineForTest().visible, false)
            chatBackend.heldFilesSent("n1")
            compare(file(), [])
            compare(text(conv), "my own")
        }

        // New chat's clip couldn't be stored while the box holds a clip of
        // your own: its message stays beside the box, and the line says so.
        // Yours gone, it's in the box, and the line goes.
        function test_one_that_couldnt_go_shows_until_the_box_has_it_data() { return [{ tag: "yours taken out", out: true, text: "the firstmy own" }, { tag: "yours sent", out: false, text: "the first" }] }
        function test_one_that_couldnt_go_shows_until_the_box_has_it(d) {
            const held = restart([], "")
            realDrafts()
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendWithClip: true })
            const conv = conversation(held)
            conv.heldLiveChanged.connect(() => held.setLive(conv.heldLiveItems()))
            readsHtml(conv)
            const box = conv.composeForTest(), line = () => [conv.waitingLineForTest().visible, conv.waitingLineForTest().text]
            box.setDraftState({ text: "my own", html: "", media: [] })
            box.videoClip = { path: "/rec/own.mp4", id: "v0", url: "https://x/v0", spec: null, thumb: "", uploading: false }
            verify(conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("the first"), { clip: { path: "/rec/a.mp4", spec: null, thumb: "" } })))
            compare(line(), [true, "A message is waiting to be sent"])
            chatBackend.videoClipUploaded("/rec/a.mp4", JSON.stringify({ error: "offline" }))
            wait(50)
            compare([text(conv), box.videoClip.path], ["my own", "/rec/own.mp4"])
            compare(line(), [true, "A message is waiting to be sent"], "nothing shows it")
            compare(file().map(i => i.id), ["n1"])
            if (d.out) box.clipRemoved()
            else conv.sendCompose()
            tryVerify(() => !!box.videoClip && box.videoClip.path === "/rec/a.mp4", 2000, "not in the box")
            // (The stand-in's editor has no paragraphs.)
            compare([text(conv), conv.boxHeldId], [d.text, "n1"])
            compare(sends().map(c => [c[0], JSON.parse(c[1]).path]), d.out ? [] : [["sendWithClip", "/rec/own.mp4"]])
            compare(line()[0], false, "the line stays")
            compare(conv.sendAfterClipForTest(), false)
        }

        // A second one from New chat while the first waits in the box for
        // its clip: not over it (Main keeps it for the next turn).
        function test_a_second_first_message_waits_for_the_ones_clip() {
            const conv = conversation(restart([], ""))
            verify(conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m("first"), { clip: { path: "/rec/a.mp4", spec: null, thumb: "" } })))
            verify(!conv.adoptAndSend(Object.assign({ heldId: "n2" }, top.m("second"))))
            compare(text(conv), "first")
            compare(conv.boxHeldId, "n1")
            compare(sends().length, 0)
        }

        // Left in its chat's box with a file; meanwhile another device's
        // draft came, and the files of a message that didn't go wait for
        // the box: those are in it, the held one's aren't.
        function test_files_that_came_back_arent_taken_for_the_held_ones() {
            const it = top.item("h1", "held one")
            it.message.files = ["/home/u/a.pdf"]
            const held = restart([it], "")
            const drafts = realDrafts()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.chatId = "19:elsewhere@thread.v2"
            wait(100)
            drafts[top.chat] = JSON.stringify({ text: "from my phone" })
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { takeReturnedFiles: c => c === top.chat ? JSON.stringify(["/home/u/back.pdf"]) : "" })
            conv.chatId = top.chat
            tryVerify(() => held.item("h1").inBox === false)
            compare(conv.pendingFiles, ["/home/u/back.pdf"])
            compare(held.item("h1").message.files, ["/home/u/a.pdf"])
        }

        // A file gone since the restore, or whose path leads to another
        // file now (the backend's check, asked again at Send): out of the
        // box and named, nothing sent, and still the held message's. The
        // next Send goes without it.
        function test_a_file_gone_since_isnt_sent_data() {
            return [{ tag: "of two", files: ["/home/u/a.pdf", "/home/u/b.pdf"], left: ["/home/u/a.pdf"] }, { tag: "the only one", files: ["/home/u/b.pdf"], left: [] }]
        }
        function test_a_file_gone_since_isnt_sent(d) {
            const it = top.item("h1", d.left.length ? "with files" : "")
            it.message.files = d.files
            const held = restart([it], "")
            let gone = []
            const asked = []
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { missingFiles: (id, p) => { asked.push(id); return JSON.stringify(JSON.parse(p).filter(f => gone.indexOf(f) >= 0)) } })
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.pendingFiles, d.files)
            gone = ["/home/u/b.pdf"]
            conv.sendCompose()
            compare(sends().length, 0, "sent")
            compare(conv.pendingFiles, d.left)
            compare(conv.composeForTest().bannerText, "No longer on this device: b.pdf")
            compare(asked, ["h1", "h1"])
            wait(600)
            compare(held.item("h1").message.files.slice().sort(), d.files, "the held message lost it")
            if (!d.left.length) return
            conv.sendCompose()
            compare(sends().length, 1)
            verify(JSON.stringify(sends()[0]).indexOf("b.pdf") < 0, JSON.stringify(sends()[0]))
        }

        // In a chat with somebody outside your org no file or clip can go
        // (adoptAndSend). A held message comes back with all of it, and
        // Send refuses until you take that out: its text never goes alone,
        // with the rest let go unseen (Codex on #1175).
        function cleanup() { chatStore.byId = ({}) }
        function outside(yes) { const o = {}; o[top.chat] = { external: yes }; chatStore.byId = o }
        function clipUploads() { return chatBackend.mockCalls.filter(c => c[0] === "videoClipUpload").map(c => c[1]) }
        function test_what_cant_go_to_its_chat_is_shown_and_refused_data() {
            return [
                { tag: "a file", files: ["/home/u/a.pdf"], cloud: [], clip: null },
                { tag: "a cloud file", files: [], cloud: [{ key: "k1", name: "One.docx", file: { id: "f1", name: "One.docx" } }], clip: null },
                { tag: "a clip not stored yet", files: [], cloud: [], clip: { path: "/rec/held.mp4", thumb: "/rec/held.jpg" } },
                { tag: "an edited clip not rendered yet", files: [], cloud: [], clip: { path: "", thumb: "", spec: { segments: [{ path: "/rec/part.mp4" }] } } },
                { tag: "a stored clip", files: [], cloud: [], clip: { id: "o1", url: "https://x/o1", path: "/rec/held.mp4", thumb: "/rec/held.jpg" } }
            ]
        }
        function test_what_cant_go_to_its_chat_is_shown_and_refused(d) {
            outside(true)
            const it = top.item("h1", "read this")
            it.message.files = d.files; it.message.cloud = d.cloud; it.message.clip = d.clip
            const held = restart([it], "")
            backend.mockCalls = []
            const conv = conversation(held)
            const box = conv.composeForTest()
            tryCompare(conv, "boxHeldId", "h1")
            compare(box.filesAllowed, false)
            compare(conv.pendingFiles, d.files)
            compare(box.cloudFiles.length, d.cloud.length)
            compare(!!box.videoClip, !!d.clip)
            if (d.clip) compare(box.videoClip.path, d.clip.path)
            conv.sendCompose()
            compare(sends().length, 0, "went without it")
            compare(box.bannerText, "Some people in this group are outside your org. Some Teams features aren't available in this chat.")
            verify(held.item("h1"), "let go")
            compare(held.item("h1").message.files, d.files)
            compare(held.item("h1").message.cloud.length, d.cloud.length)
            compare(!!held.item("h1").message.clip, !!d.clip)
            compare(clipUploads(), [])
            compare(backend.mockCalls.filter(c => c[0] === "renderClip").length, 0)
            // Taken out by you, the text goes.
            conv.clearAttachments(); box.videoClip = null
            conv.sendCompose()
            compare(sends(), [["sendMessage", "read this"]])
            compare(held.item("h1"), null)
        }
        // A chat you made yourself on a personal account counts as one
        // where files can't go until its row says so: nothing is lost by
        // then, and a clip goes up as soon as it can, once.
        function test_what_waits_goes_once_files_can_go_there_data() { return [{ tag: "open", away: false }, { tag: "you were in another chat", away: true }] }
        function test_what_waits_goes_once_files_can_go_there(d) {
            outside(true)
            const it = top.item("h1", "with a clip")
            it.message.clip = { path: "/rec/held.mp4", thumb: "/rec/held.jpg" }
            const held = restart([it], "")
            const drafts = {}
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, {
                draftJson: c => drafts[c] || "",
                saveDraft: (c, t, h, m) => { if (t.trim()) drafts[c] = JSON.stringify({ text: t, html: h, media: JSON.parse(m || "[]") }); else delete drafts[c] }
            })
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(clipUploads(), [])
            if (d.away) {
                // (Files can go in the other chat: not this one's clip.)
                conv.chatId = "19:elsewhere@thread.v2"
                compare(conv.composeForTest().filesAllowed, true)
                wait(50)
                compare(clipUploads(), [], "into the other chat")
            }
            outside(false)
            if (d.away) conv.chatId = top.chat
            tryCompare(conv, "boxHeldId", "h1")
            tryVerify(() => clipUploads().length > 0)
            wait(50)
            compare(clipUploads(), [top.chat])
            compare(conv.composeForTest().videoClip.uploading, true)
            compare(conv.composeForTest().videoClip.path, "/rec/held.mp4")
            compare(sends().length, 0)
            compare(held.item("h1").message.clip.path, "/rec/held.mp4")
        }

        // The same, found right before its upload: the message is back in
        // its box without that file, which stays the held message's.
        function test_a_file_that_didnt_come_back_stays_with_it() {
            const it = top.item("h1", "with files")
            it.message.files = ["/home/u/a.pdf", "/home/u/b.pdf"]
            const held = restart([it], "")
            chatBackend.currentChatId = top.chat
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.sendCompose()
            verify(held.item("h1").posting)
            conv.returnToBox({ text: "with files", html: "", media: [] })
            conv.pendingFiles = ["/home/u/a.pdf"]
            chatBackend.heldFilesBack("h1", "box")
            tryCompare(conv, "boxHeldId", "h1")
            conv.pendingFiles = ["/home/u/a.pdf", "/home/u/c.pdf"]
            compare(held.item("h1").message.files, ["/home/u/a.pdf", "/home/u/c.pdf", "/home/u/b.pdf"])
        }

        // The same, given back to a chat's own window (its box took it, the
        // main window is on another chat): that box's now.
        function test_files_back_in_a_chats_own_window_are_let_go() {
            const held = restart([top.item("h1", "one", { posting: false })], "")
            held.update("h1", { posting: true })
            chatBackend.currentChatId = "19:elsewhere@thread.v2"
            chatBackend.heldFilesBack("h1", "box")
            compare(held.item("h1"), null)
        }

        // Another chat and back, with the held one in the box: it's as you
        // left it. A file you removed stays removed, and its text is there
        // once.
        function test_back_in_the_chat_the_box_is_as_you_left_it() {
            const it = top.item("h1", "two files")
            it.message.files = ["/home/u/a.pdf", "/home/u/b.pdf"]
            const held = restart([it], "")
            const drafts = {}
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, {
                draftJson: c => drafts[c] || "",
                saveDraft: (c, t, h, m) => { if (t.trim()) drafts[c] = JSON.stringify({ text: t, html: h, media: JSON.parse(m || "[]") }); else delete drafts[c] }
            })
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.pendingFiles, ["/home/u/a.pdf", "/home/u/b.pdf"])
            conv.pendingFiles = ["/home/u/a.pdf"]
            conv.chatId = "19:elsewhere@thread.v2"
            tryVerify(() => text(conv) === "")
            wait(100)
            conv.chatId = top.chat
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.pendingFiles, ["/home/u/a.pdf"], "a removed file is back")
            compare(text(conv), "two files")
            // Sent from the chat's own window while you're elsewhere (its
            // draft is gone): let go here, not shown as unsent again.
            conv.pendingFiles = []
            conv.chatId = "19:elsewhere@thread.v2"
            delete drafts[top.chat]
            wait(100)
            conv.chatId = top.chat
            tryVerify(() => held.item("h1") === null)
            compare(text(conv), "")
        }

        // Read while you type in its chat (nothing saved as a draft yet):
        // what you typed isn't replaced.
        function test_what_you_just_typed_isnt_replaced() {
            const held = restart([], "")
            const conv = conversation(held)
            conv.composeForTest().setDraftState({ text: "typing", html: "", media: [] })
            held.restored = [top.item("h1", "held one", { inBox: true, draftText: "held one" })]
            wait(200)
            compare(text(conv), "typing")
            compare(conv.boxHeldId, "")
        }

        // An edited clip that wasn't rendered yet when OST closed: rendered
        // first, as New chat's message does, not uploaded from no file.
        function test_an_edited_clip_not_rendered_yet_is_rendered() {
            const it = top.item("h1", "with a clip")
            it.message.clip = { spec: { src: "/c/recordings/r.mp4", in: 1 }, path: "", thumb: "" }
            const held = restart([it], "")
            backend.mockCalls = []
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(backend.mockCalls.filter(c => c[0] === "renderClip").map(c => JSON.parse(c[1])), [it.message.clip.spec])
            compare(chatBackend.mockCalls.filter(c => c[0] === "videoClipUpload").length, 0, "uploaded from no file")
            compare(sends().length, 0)
        }

        // OST quits while a held message's clip is in its box, or its chat
        // was left with it there: its recording and picture stay, as the
        // held file names them; a clip of this run's own box goes.
        function test_quitting_keeps_a_held_messages_clip_data() {
            return [{ tag: "in its box", leave: false }, { tag: "its chat left", leave: true }]
        }
        function test_quitting_keeps_a_held_messages_clip(d) {
            const it = top.item("h1", "with a clip")
            it.message.clip = { id: "o1", url: "https://x/o1", path: "/rec/held.mp4", thumb: "/rec/held.jpg" }
            const held = restart([it], "")
            const conv = conversation(null)
            // (A clip recorded in this same box before, and sent.)
            conv.clipRecorderForTest().finished({ path: "/rec/own.mp4", spec: null, thumb: "/rec/own.jpg" })
            compare(conv.composeForTest().videoClip.path, "/rec/own.mp4")
            conv.composeForTest().videoClip = null
            conv.heldStore = held
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.composeForTest().videoClip.path, "/rec/held.mp4")
            if (d.leave) {
                conv.chatId = "19:elsewhere@thread.v2"
                tryVerify(() => !conv.composeForTest().videoClip)
                conv.clipRecorderForTest().finished({ path: "/rec/own2.mp4", spec: null, thumb: "/rec/own2.jpg" })
            }
            backend.mockCalls = []
            conv.discardClips()
            compare(backend.mockCalls.filter(c => c[0] === "removeRecorderFile").map(c => c[1]), d.leave ? ["/rec/own2.mp4", "/rec/own2.jpg"] : [])
            verify(held.item("h1"), "still held")
            compare(held.item("h1").message.clip.path, "/rec/held.mp4", "its clip gone with the box's")
        }

        // Signed in again in the same run (the sign-in had expired) while a
        // message still waits: the file has it, but it isn't held too (it
        // would be there to send twice).
        function test_one_still_waiting_isnt_held_too_after_a_new_sign_in() {
            chatBackend.mockCalls = []
            const w = top.liveItem("w1", "waiting")
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([top.item("h1", "held")]) })
            const held = createTemporaryObject(heldComponent, top)
            held.load([w])
            compare(held.restored.map(i => i.id), ["h1"])
            held.forget()
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([top.item("h1", "held"), w]) })
            held.load([w])
            compare(held.restored.map(i => i.id), ["h1"], "held though it still waits")
            const saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["h1", "w1"])
        }

        // Each message that waits has a client message id of its own and
        // the account that wrote it, from when it's asked for; another
        // account's is neither written into this one's file nor sent.
        function test_what_waits_has_its_id_and_its_account() {
            chatBackend.mockCalls = []
            let n = 100
            chatBackend.mockReturns = ({ heldJson: "[]", newHeldId: () => String(++n) })
            const held = createTemporaryObject(heldComponent, top)
            held.load()
            const one = JSON.parse(held.withIds(JSON.stringify(top.m("a"))))
            compare([one.text, one.heldId, one.heldBy], ["a", "101", "8:orgid:me"])
            const two = JSON.parse(held.withIds(JSON.stringify([one, top.m("b")])))
            compare(two.map(m => [m.text, m.heldId]), [["a", "101"], ["b", "102"]], "one that has its id keeps it")
            compare(held.withIds(""), "", "no message stays none")
            const first = createTemporaryObject(firstComponent, top, { heldStore: held })
            first.request("8:orgid:a", [], "Plans", JSON.stringify(top.m("c")), null)
            first.request("8:orgid:a", [], "Plans", JSON.stringify(top.m("d")), null)
            compare(first.waiting.concat(first.held).map(r => JSON.parse(r.message).heldId), ["103", "104"], "the message waiting for its chat")
            // Under B: A's isn't B's to send, nor in B's file.
            backend.userMri = "8:orgid:b"
            const b = Object.assign(top.m("b's"), { heldId: "201", heldBy: "8:orgid:b" })
            compare(held.ownQueues({ "19:x": two.concat([b]), "19:y": [one] }), { "19:x": [b] })
            held.load([])
            held.setLive([{ id: "101", account: "8:orgid:me", chat: "19:x", message: one }, { id: "201", account: "8:orgid:b", chat: "19:x", message: b }])
            const saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["201"], "A's message in B's file")
            backend.userMri = "8:orgid:me"
        }

        // Taken out of the box by you: let go, and the next comes.
        function test_cleared_out_of_the_box_its_let_go() {
            const held = restart([top.item("h1", "held one"), top.item("h2", "held two")], "")
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.composeForTest().clear()
            tryCompare(conv, "boxHeldId", "h2")
            compare(held.item("h1"), null)
            compare(sends().length, 0)
        }

        // A chat not made yet: shown in the New chat form, with its people
        // and topic; nothing sent, no chat made. It stays in the file while
        // the form shows it (left, quit, crash: still there, back at the
        // next start) until its message goes (handed to this run's queue
        // under its own id) or it's deleted there.
        function test_a_chat_not_made_yet_stays_held_until_sent_or_deleted() {
            chatBackend.mockCalls = []
            const formless = (id, text) => ({ id: id, account: "8:orgid:me", chat: "", people: [{ id: "8:orgid:a", name: "A" }], topic: "Plans", message: top.m(text) })
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([formless("n1", "first"), formless("n2", "second")]), newHeldId: "77" })
            const held = createTemporaryObject(heldComponent, top)
            const spy = createTemporaryObject(spyComponent, top, { target: held, signalName: "givenBack" })
            held.load()
            compare(spy.count, 1, "once at start")
            compare(spy.signalArguments[0][0][0].id, "8:orgid:a")
            compare(spy.signalArguments[0][1], "Plans")
            const shown = JSON.parse(spy.signalArguments[0][2])
            compare(shown.text, "first")
            compare(shown.heldId, "n1", "its message goes under its id")
            compare(held.restored.map(i => i.id), ["n1", "n2"], "still held while the form shows it")
            compare(chatBackend.mockCalls.filter(c => c[0] === "setHeld").length, 0, "the file isn't written for showing it")
            compare(chatBackend.mockCalls.filter(c => /^(newChat|createGroupChat|startExternalChat|send)/.test(c[0])).length, 0)
            // Opened again (New chat): the same one, still held.
            verify(held.giveBackNext())
            compare(JSON.parse(spy.signalArguments[1][2]).heldId, "n1")
            // Sent: its message in this run's queue under its id; let go in
            // the same write.
            held.setLive([{ id: "n1", account: "8:orgid:me", chat: "", people: [], topic: "Plans", message: Object.assign(top.m("first"), { heldId: "n1" }) }])
            compare(held.restored.map(i => i.id), ["n2"])
            let saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["n2", "n1"], "one write: held n2, waiting n1")
            // Deleted in the form: gone.
            held.remove("n2")
            saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["n1"])
        }

        // What the form shows as not sent is held, whatever came before: a
        // held one sent again (Retry) and refused again, a first message
        // refused (or failed, offline) for the first time in this run. Each
        // is there after a restart, saying "Failed to send." as before; one
        // deleted there is gone.
        function test_what_the_form_shows_as_not_sent_is_held() {
            chatBackend.mockCalls = []
            const formless = { id: "n1", account: "8:orgid:me", chat: "", people: [{ id: "8:orgid:a", name: "A" }], topic: "Plans", message: top.m("first") }
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([formless]), newHeldId: "88" })
            const held = createTemporaryObject(heldComponent, top)
            held.load()
            // Retry: in this run's queue under its id, the held copy let go.
            held.setLive([{ id: "n1", account: "8:orgid:me", chat: "", people: [], topic: "Plans", message: Object.assign(top.m("first"), { heldId: "n1" }) }])
            compare(held.restored.length, 0)
            // Refused again: back to the form, held, at once, while the
            // queue's copy is still listed (Main's live timer hasn't run):
            // written once. Then the timer's setLive without it: still held.
            const again = JSON.parse(held.holdGivenBack([{ id: "8:orgid:a", name: "A" }], "Plans", JSON.stringify(Object.assign(top.m("first"), { heldId: "n1" }))))
            compare(again.heldId, "n1")
            let saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["n1"])
            held.setLive([])
            verify(held.item("n1") !== null, "let go by the queue's late update")
            saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["n1"])
            // A first message that failed for the first time: an id now.
            const fresh = JSON.parse(held.holdGivenBack([{ id: "8:orgid:b", name: "B" }], "", JSON.stringify(top.m("offline"))))
            compare(fresh.heldId, "88")
            saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            const file = saves[saves.length - 1][1]
            compare(JSON.parse(file).map(i => i.id), ["n1", "88"])
            // The restart: both there, shown as Teams' refusal ("Failed to
            // send."), not as "before OST closed".
            chatBackend.mockReturns = ({ heldJson: file, newHeldId: "89" })
            const next = createTemporaryObject(heldComponent, top)
            const spy = createTemporaryObject(spyComponent, top, { target: next, signalName: "givenBack" })
            next.load()
            compare(next.restored.map(i => i.id), ["n1", "88"])
            compare(spy.count, 1)
            compare(spy.signalArguments[0][3], false, "said as held before OST closed after Teams refused it")
            // Deleted in the form: gone.
            next.remove("n1")
            saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["88"])
        }

        // New chat opened with something in it (a link, "chat with", people
        // or text): a held one isn't put over it; an empty form gets it.
        function test_a_held_one_goes_only_into_an_empty_form() {
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([{ id: "n1", account: "8:orgid:me", chat: "", people: [{ id: "8:orgid:a", name: "A" }], topic: "", message: top.m("first") }]) })
            const held = createTemporaryObject(heldComponent, top)
            held.load()
            const spy = createTemporaryObject(spyComponent, top, { target: held, signalName: "givenBack" })
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/NewChat.qml"))
            const f = createTemporaryObject(c, top, { width: 900, height: 700 })
            f.picked = [{ id: "8:orgid:z", name: "Z" }]
            verify(!held.offerTo(f))
            compare(spy.count, 0, "put over the form's people")
            f.picked = []
            f.setMessage("typed")
            verify(!held.offerTo(f))
            compare(spy.count, 0, "put over what was typed")
            f.reset()
            // A tag picked, its people on their way.
            f.askPeople("tag-members", "t1", "19:c@thread.tacv2", "tag1")
            verify(!held.offerTo(f))
            compare(spy.count, 0, "put over a tag's people on their way")
            f.reset()
            verify(held.offerTo(f))
            compare(spy.count, 1)
            compare(spy.signalArguments[0][3], true)
        }

        // The form says what happened: never "Failed to send." for a held
        // message; Delete there lets it go.
        function test_the_form_says_it_wasnt_sent_before_ost_closed() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/NewChat.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const f = createTemporaryObject(c, top, { width: 900, height: 700 })
            verify(f)
            const deleted = createTemporaryObject(spyComponent, top, { target: f, signalName: "heldDeleted" })
            f.showRefused([{ id: "8:orgid:a", name: "A" }], "Plans", JSON.stringify(Object.assign(top.m("first"), { heldId: "n1" })), true)
            verify(f.refused.held)
            let texts = []
            const walk = (o) => { if (o.text !== undefined && typeof o.text === "string" && o.visible !== false) texts.push(o.text); for (const ch of (o.children || [])) walk(ch); if (o.contentItem) for (const ch of (o.contentItem.children || [])) walk(ch) }
            walk(f)
            verify(texts.indexOf("This message wasn't sent before OST closed.") >= 0, JSON.stringify(texts.filter(t => t.length < 60)))
            verify(texts.indexOf("Failed to send.") < 0)
            f.deleteRefused(0)
            compare(deleted.count, 1)
            compare(deleted.signalArguments[0][0], "n1")
            compare(f.refused, null)
        }

        // Another account signs in in the same window (an expired sign-in,
        // then B): A's held messages aren't shown in B's boxes nor written
        // into B's file; B's are read.
        function test_another_account_in_the_window_gets_its_own() {
            chatBackend.mockCalls = []
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([top.item("h1", "A's")]), draftJson: "", missingFiles: "[]" })
            const held = createTemporaryObject(heldComponent, top)
            held.load()
            compare(held.count(top.chat), 1)
            backend.userMri = "8:orgid:b"
            compare(held.count(top.chat), 0, "A's held message under B")
            held.setLive([])
            compare(chatBackend.mockCalls.filter(c => c[0] === "setHeld").length, 0, "A's written under B")
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([top.item("b1", "B's", { account: "8:orgid:b" })]) })
            held.load()
            compare(held.restored.map(i => i.id), ["b1"])
            held.setLive([])
            const saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(JSON.parse(saves[saves.length - 1][1]).map(i => i.id), ["b1"])
            backend.userMri = "8:orgid:me"
        }

        // The chat's own draft comes after the held message went into the
        // box (another device's): the draft is shown, never written over,
        // and the held one waits behind it.
        function test_a_draft_arriving_later_isnt_lost() {
            const held = restart([top.item("h1", "held one")], "")
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(chatBackend.mockCalls.filter(c => c[0] === "saveDraft").length, 0, "the held text isn't written as the chat's draft")
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { draftJson: JSON.stringify({ text: "from my phone" }) })
            chatBackend.draftArrived(top.chat)
            tryVerify(() => text(conv) === "from my phone")
            compare(conv.boxHeldId, "")
            verify(!held.item("h1").inBox, "waits behind the draft")
            wait(600)
            compare(text(conv), "from my phone")
            compare(held.count(top.chat), 1)
            compare(sends().length, 0)
        }

        // Only files, all gone (a drive not mounted yet at start): named,
        // and the item stays held; it never made it into the box.
        function test_one_whose_files_are_all_gone_stays_held() {
            const it = top.item("h1", "")
            it.message.files = ["/media/usb/report.pdf"]
            chatBackend.mockCalls = []
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([it]), draftJson: "", missingFiles: JSON.stringify(["/media/usb/report.pdf"]) })
            const held = createTemporaryObject(heldComponent, top)
            held.load()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.composeForTest().bannerText, "No longer on this device: report.pdf")
            wait(800)
            verify(held.item("h1") !== null, "let go though it never made it into the box")
        }

        // The file: nothing written before it's read (it would lose what was
        // held), then what waits now with what's held; another account's
        // isn't taken; nothing written while OST quits.
        function test_the_file_keeps_what_waits_and_whats_held() {
            chatBackend.mockCalls = []
            chatBackend.mockReturns = ({ heldJson: JSON.stringify([top.item("h1", "held"), top.item("x1", "theirs", { account: "8:orgid:other" })]) })
            const held = createTemporaryObject(heldComponent, top)
            held.setLive([top.liveItem("w1", "waiting")])
            compare(chatBackend.mockCalls.filter(c => c[0] === "setHeld").length, 0, "not before it's read")
            held.load()
            compare(held.restored.map(i => i.id), ["h1"], "another account's isn't taken")
            // (Sent before the read finished: written with the read.)
            let saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            compare(saves.length, 1, "this run's waiting one not written at the read")
            const first = JSON.parse(saves[0][1])
            compare(first.map(i => i.id), ["h1", "w1"])
            // When it was first kept stays as it was through the saves.
            wait(20)
            held.setLive([top.liveItem("w1", "waiting")])
            saves = chatBackend.mockCalls.filter(c => c[0] === "setHeld")
            const last = JSON.parse(saves[saves.length - 1][1])
            compare(last.map(i => i.id), ["h1", "w1"])
            compare(last[1].writtenMs, first[1].writtenMs, "writtenMs moved at a save")
            held.quitting = true
            held.setLive([])
            compare(chatBackend.mockCalls.filter(c => c[0] === "setHeld").length, saves.length, "kept as it was through the quit")
        }
    }
    Component { id: spyComponent; SignalSpy {} }
    Component { id: firstComponent; Ost.NewChatFirstMessages { chats: chatBackend } }
}
