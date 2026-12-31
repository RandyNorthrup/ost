// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What a restart brings back of a message whose Send didn't finish
// (TASK-1083; tst_held_messages has the rest): a first message that waited in
// its chat's box for its clip is one message again, with its files, cloud
// files, quote, delivery option and schedule; "Reshare older file instead"
// is still chosen; a cloud file that wasn't finished is taken up again.
// Offscreen (tools/ci/qml-tests.sh).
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

    Component {
        id: heldComponent
        Ost.HeldMessages { chats: chatBackend; account: backend }
    }

    TestCase {
        name: "HeldMessagesComeBack"
        when: windowShown

        // The held file as `items`, and the chat's draft `draft` (draftJson's
        // form, "" none).
        function restart(items, draft) {
            chatBackend.mockCalls = []
            chatBackend.mockReturns = ({ heldJson: JSON.stringify(items), draftJson: () => draft || "", shownQuote: (c, q) => q, missingFiles: "[]", newHeldId: "77" })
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

        function file() { return JSON.parse(chatBackend.mockCalls.filter(c => c[0] === "setHeld").pop()[1]) }

        // (RichText's importer in a box, as far as these need it.)
        function readsHtml(conv) {
            const box = conv.composeForTest()
            box.richForTest().mockReturns = ({ importHtml: h => { box.insertHtmlAt(0, h) } })
        }

        // The chats' drafts with their options, as the backend keeps them.
        function optionDrafts(kept) {
            const drafts = kept || {}
            const options = {}
            const set = (c, o) => { options[c] = o; if (drafts[c]) drafts[c] = JSON.stringify(Object.assign(JSON.parse(drafts[c]), o)) }
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, {
                draftJson: c => drafts[c] || "",
                setDraftOptions: (c, o) => set(c, JSON.parse(o)), keepDraftOptions: (c, o) => { set(c, JSON.parse(o)); return "" },
                saveDraft: (c, t, h, m) => { if (t.trim()) drafts[c] = JSON.stringify(Object.assign({ text: t, html: h, media: JSON.parse(m || "[]") }, options[c] || {})); else delete drafts[c] }
            })
            return drafts
        }
        // Main's heldLiveSave: once what's going on is done.
        function keepsLive(conv, held) { conv.heldLiveChanged.connect(() => Qt.callLater(() => { if (held && conv) held.setLive(conv.heldLiveItems()) })) }
        readonly property var aCloudFile: ({ key: "https://x/One.docx", name: "One.docx", kind: "docx", file: { name: "One.docx", object_url: "https://x/One.docx", role: "write", link_description: "People with existing access can use the link" } })

        // A new chat's first message waits for its clip as OST closes: it's
        // one message again after the restart, with everything the box had
        // of it, and one Send sends it. (Its text came back as the chat's
        // draft, and the whole of it was held behind that: Send sent the
        // text without the clip, and then the same text came again with it.)
        function test_a_first_message_waiting_for_its_clip_comes_back_whole_data() {
            return [
                { tag: "its chat open", text: "the first" },
                { tag: "its chat left", text: "the first", left: true },
                { tag: "typed right before the quit", text: "the first!", typed: true },
                { tag: "a crash before its draft was saved", text: "the first", crash: true },
                { tag: "without a text", text: "", none: true },
                { tag: "another device's draft there by then", text: "the first", phone: true },
            ]
        }
        function test_a_first_message_waiting_for_its_clip_comes_back_whole(d) {
            const held = restart([], "")
            let drafts = optionDrafts()
            const conv = conversation(held)
            keepsLive(conv, held)
            conv.adoptAndSend(Object.assign({ heldId: "n1" }, top.m(d.none ? "" : "the first"),
                { importance: "high", files: ["/home/u/a.pdf"], cloud: [aCloudFile], clip: { path: "/rec/a.mp4", spec: null, thumb: "" } }))
            verify(conv.sendAfterClipForTest())
            tryVerify(() => chatBackend.mockCalls.some(c => c[0] === "setHeld"))
            if (!d.crash) {
                conv.quoting = { message_id: "5", sender_mri: "8:orgid:a", sender_name: "Ann", preview: "Lunch?" }
                conv.composeForTest().scheduleAt = 4102444800000
                tryVerify(() => d.none ? (file()[0].message.quote || {}).message_id === "5" : !!drafts[top.chat] && !!JSON.parse(drafts[top.chat]).scheduleAt)
            }
            if (d.typed) conv.composeForTest().insertText("!")
            if (d.left) { conv.chatId = "19:elsewhere@thread.v2"; tryVerify(() => !conv.composeForTest().videoClip); wait(50) }
            if (d.crash) compare(drafts[top.chat], undefined, "not a crash before the draft")
            else {
                // (The quit, as onAboutToQuit does it.)
                held.quitting = true
                conv.saveDraft(conv.draftChat)
                conv.discardClips()
            }
            const kept = file()
            compare(kept.map(i => [i.id, i.chat]), [["n1", top.chat]])
            conv.destroy()
            // The next start.
            if (d.phone) drafts[top.chat] = JSON.stringify({ text: "from my phone" })
            const next = restart(kept, "")
            optionDrafts(drafts)
            const after = conversation(next)
            readsHtml(after)
            const box = after.composeForTest()
            if (d.phone) {
                tryVerify(() => text(after) === "from my phone")
                wait(600)
                compare([text(after), after.boxHeldId, !!box.videoClip, after.pendingFiles.length, next.count(top.chat)], ["from my phone", "", false, 0, 1], "not whole behind it")
                const m = next.item("n1").message
                compare([m.text, m.clip.path, m.files, m.cloud.map(c => c.key), m.importance, m.quote.message_id], ["the first", "/rec/a.mp4", ["/home/u/a.pdf"], [aCloudFile.key], "high", "5"])
                return
            }
            tryCompare(after, "boxHeldId", "n1")
            wait(600)
            compare([text(after), after.boxHeldId, next.count(top.chat)], [d.text, "n1", 1], "not one message")
            compare(box.videoClip.path, "/rec/a.mp4")
            compare([after.pendingFiles, after.pendingCloud.map(c => c.key)], [["/home/u/a.pdf"], [aCloudFile.key]])
            compare([box.importance, (after.quoting || {}).message_id || "", box.scheduleAt > 0], d.crash ? ["high", "", false] : ["high", "5", true])
            compare(sends().length, 0, "sent by itself")
            // One Send, with its clip, and nothing of it comes again.
            box.scheduleAt = 0
            chatBackend.videoClipUploaded("/rec/a.mp4", JSON.stringify({ id: "o1", url: "https://x/o1" }))
            compare(box.videoClip.id, "o1")
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendWithClip: true })
            after.sendCompose()
            compare(sends().map(c => c[0]), ["sendWithClip"])
            compare(next.item("n1"), null, "still held")
            wait(600)
            compare([text(after), after.boxHeldId, !!box.videoClip], ["", "", false], "there again")
        }

        // Teams free: a held message's file for which you chose "Reshare
        // older file instead" goes as that older file after a restart too,
        // never as this device's.
        function test_the_older_file_still_goes_after_a_restart_data() {
            return [{ tag: "in its box" }, { tag: "going up", sent: true }, { tag: "not there at first", gone: true }, { tag: "a first message waiting for its clip", first: true },
                    { tag: "a first message, its chat left", first: true, left: true }]
        }
        function test_the_older_file_still_goes_after_a_restart(d) {
            const files = ["/home/u/a.pdf", "/home/u/b.pdf"]
            const it = top.item("h1", "two files")
            it.message.files = files
            const held = restart(d.first ? [] : [it], "")
            const drafts = optionDrafts()
            chatBackend.currentChatId = top.chat
            const conv = conversation(held)
            keepsLive(conv, held)
            if (d.first) conv.adoptAndSend(Object.assign({ heldId: "h1" }, it.message, { clip: { path: "/rec/a.mp4", spec: null, thumb: "" } }))
            else tryCompare(conv, "boxHeldId", "h1")
            if (d.first) tryVerify(() => chatBackend.mockCalls.some(c => c[0] === "setHeld"))
            conv.fileConflicts = ({ "/home/u/a.pdf": { copy: "a 1.pdf", older: { id: "old1", name: "a.pdf" } } })
            conv.nextConflict()
            compare(conv.conflictPath, "/home/u/a.pdf")
            conv.reshareForTest()
            const lines = ["reshare:" + JSON.stringify({ id: "old1", path: "/home/u/a.pdf" }), "/home/u/b.pdf"]
            compare(conv.fileLines().split("\n"), lines)
            if (d.sent) { conv.sendCompose(); compare(sends().length, 1); verify(file()[0].posting) }
            if (d.left) { conv.chatId = "19:elsewhere@thread.v2"; tryVerify(() => !conv.composeForTest().videoClip); wait(50) }
            tryVerify(() => Object.keys(file()[0].message.reshared || {}).length === 1, 2000, "not kept")
            let kept = file()
            conv.destroy()
            if (d.gone) {
                // (Its drive isn't there at this start; you change something.)
                const between = restart(kept, "")
                optionDrafts(drafts)
                chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { missingFiles: JSON.stringify(["/home/u/a.pdf"]) })
                const c = conversation(between)
                tryCompare(c, "boxHeldId", "h1")
                compare(c.pendingFiles, ["/home/u/b.pdf"])
                c.pendingFiles = ["/home/u/b.pdf", "/home/u/c.pdf"]
                kept = file()
                c.destroy()
            }
            const next = restart(kept, "")
            optionDrafts(drafts)
            const after = conversation(next)
            tryCompare(after, "boxHeldId", "h1")
            compare(after.fileLines().split("\n"), d.gone ? ["/home/u/b.pdf", "/home/u/c.pdf", lines[0]] : lines, "this device's goes")
        }

        // A cloud file of a held message still being read, or whose link
        // settings were being changed, as OST closed: the first is read
        // again, the second has the link it had, and says so. Send isn't
        // refused for good. The same when it waited behind another message
        // meanwhile (its answer came while it was in no box).
        function test_a_cloud_file_not_finished_is_taken_up_again_data() { return [{ tag: "after a restart" }, { tag: "it waited behind another", behind: true }] }
        function test_a_cloud_file_not_finished_is_taken_up_again(d) {
            const picked = { web_url: "https://x/Two.docx", name: "Two.docx", kind: "docx", drive_id: "d2", id: "i2" }
            const it = top.item("h1", "two cloud files")
            it.message.cloud = [aCloudFile]
            const held = restart([it], "")
            const drafts = optionDrafts()
            let conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            conv.cloudAttachForTest().attach([picked])
            conv.cloudAttachForTest().applyLink(aCloudFile.key, 1, true, "", "")
            compare(file()[0].message.cloud.map(c => [!!c.loading, !!c.linking]), [[false, true], [true, false]])
            const box = () => conv.composeForTest()
            compare(box().preSendCheck(), "Uploading... Please wait.")
            let store = held
            filesBackend.mockCalls = []
            if (d.behind) {
                conv.heldAside()
                compare([conv.boxHeldId, conv.pendingCloud.length], ["", 0])
                delete drafts[top.chat]
                filesBackend.mockCalls = []
                conv.saveDraft(top.chat)
            } else {
                const kept = file()
                conv.destroy()
                store = restart(kept, "")
                optionDrafts(drafts)
                conv = conversation(store)
            }
            tryCompare(conv, "boxHeldId", "h1")
            const asked = filesBackend.mockCalls.filter(c => c[0] === "driveAction")
            compare(asked.map(c => [c[1].split(":").pop(), JSON.parse(c[2])]), [["attach_prepare", picked]], "not read again, or a link made unasked")
            const cards = () => conv.pendingCloud
            compare(cards().map(c => [c.name, !!c.loading, !!c.linking]), [["One.docx", false, false], ["Two.docx", true, false]])
            compare(cards()[0].file, aCloudFile.file)
            compare(conv.cloudAttachForTest().choiceFrom(cards()[0]).scope, 3, "a link it hasn't")
            verify(box().bannerText.indexOf("Couldn't update the link settings") === 0, box().bannerText)
            filesBackend.driveActionDone(asked[0][1], JSON.stringify({ file: { name: "Two.docx", kind: "docx", object_url: picked.web_url }, thumbnail: "" }), "")
            compare(cards().map(c => [!!c.file, !!c.loading]), [[true, false], [true, false]])
            compare(box().preSendCheck(), "")
            compare(store.item("h1").message.cloud.map(c => [!!c.file, !!c.loading, !!c.linking]), [[true, false, false], [true, false, false]], "not kept")
        }

        // One read while you were in another chat is held as read.
        function test_a_cloud_file_read_while_you_were_away_is_held_as_read() {
            const it = top.item("h1", "a cloud file")
            it.message.cloud = [aCloudFile]
            const held = restart([it], "")
            optionDrafts()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            filesBackend.mockCalls = []
            conv.cloudAttachForTest().attach([{ web_url: "https://x/Two.docx", name: "Two.docx", kind: "docx" }])
            const op = filesBackend.mockCalls.filter(c => c[0] === "driveAction")[0][1]
            conv.chatId = "19:elsewhere@thread.v2"
            wait(50)
            filesBackend.driveActionDone(op, JSON.stringify({ file: { name: "Two.docx", kind: "docx", object_url: "https://x/Two.docx" }, thumbnail: "" }), "")
            conv.chatId = top.chat
            tryCompare(conv, "boxHeldId", "h1")
            compare(file()[0].message.cloud.map(c => [c.name, !!c.file, !!c.loading]), [["One.docx", true, false], ["Two.docx", true, false]])
        }

        // A pasted link's card goes with its message's text, after a restart
        // too: never with the next message (a clip's keeps the box's files).
        function test_a_pasted_links_card_goes_with_its_message() {
            const it = top.item("h1", "see https://x/One.docx")
            it.message.cloud = [Object.assign({ linked: true }, aCloudFile), Object.assign({}, aCloudFile, { key: "https://x/Two.docx", name: "Two.docx" })]
            it.message.clip = { path: "", id: "o1", url: "https://x/o1" }
            const held = restart([it], "")
            optionDrafts()
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            tryVerify(() => !!conv.composeForTest().videoClip)
            compare(conv.pendingCloud.map(c => c.name), ["One.docx", "Two.docx"])
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendWithClip: true })
            conv.sendCompose()
            compare(sends().map(c => c[0]), ["sendWithClip"])
            compare(conv.pendingCloud.map(c => c.name), ["Two.docx"])
        }

        // The quoted message's name as the chat's meeting shows it now.
        function test_its_quote_is_shown_as_the_chat_allows_now() {
            const it = top.item("h1", "yes")
            it.message.quote = { message_id: "5", sender_mri: "8:orgid:a", sender_name: "Ann", preview: "Lunch?" }
            const held = restart([it], "")
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { shownQuote: (c, q) => c === top.chat ? JSON.stringify(Object.assign(JSON.parse(q), { sender_name: "Somebody" })) : "" })
            const conv = conversation(held)
            tryCompare(conv, "boxHeldId", "h1")
            compare(conv.quoting.sender_name, "Somebody")
        }
    }
}
