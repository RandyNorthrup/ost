// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A message from New chat to somebody you have a chat with goes beside that
// chat's compose box (Conversation.adoptAndSend, TASK-1071). What you were
// writing there stays yours (TASK-1341): it's in the box as it was, a file
// or a clip still going up too, and it's the chat's draft still, and nothing
// of it goes with New chat's message. Before, that went through the box:
// what you were writing was gone, and its quote and time went along.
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

    readonly property string chat: "19:known@thread.v2"
    function m(text) { return { text: text, html: "", media: [], importance: "", files: [], cloud: [], clip: null } }

    TestCase {
        name: "NewChatKeepsYourDraft"
        when: windowShown

        readonly property var quote: ({ message_id: "5", sender_mri: "8:orgid:a", sender_name: "Ann", preview: "Lunch?" })
        // The chats' drafts, as the backend keeps them.
        property var drafts: ({})
        property var sent: []

        function conversation(returns) {
            drafts = {}
            sent = []
            chatBackend.mockCalls = []
            chatBackend.mockReturns = Object.assign({
                draftJson: c => drafts[c] || "",
                saveDraft: (c, t, h, m) => { if (t.trim()) drafts[c] = JSON.stringify({ text: t, html: h, media: JSON.parse(m || "[]") }); else delete drafts[c] },
                sendWithClipTo: true
            }, returns || {})
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: top.chat, chatName: "Known", isGroup: true, messages: [] })
            verify(conv)
            waitForRendering(conv)
            conv.send.connect(t => sent.push(["text", t]))
            const box = conv.composeForTest()
            // (As RichText does: a fragment of what the box holds, and one
            // in the place of what it holds.)
            box.richForTest().mockReturns = ({ importHtml: h => { box.setHtml(h) }, exportHtml: () => box.editorHtml().replace(/^[^]*<body[^>]*>/, "").replace(/<\/body>[^]*$/, "").replace(/<!--(Start|End)Fragment-->/g, "").trim() })
            return conv
        }
        function text(conv) { return conv.plainText().replace(/\uFFFC/g, "").trim() }
        function calls(name) { return chatBackend.mockCalls.filter(c => c[0] === name).map(c => c.slice(1)) }
        // What went, each message's text or files.
        function went() { return sent.concat(chatBackend.mockCalls.filter(c => /^send(Rich|RichMedia|Files|FilesHtml|WithClip|WithClipTo)$/.test(c[0]))) }
        // What you're writing, one thing after the other.
        function write(conv, w) {
            const box = conv.composeForTest()
            box.setDraftState({ text: w.text || "", html: w.html || "", media: w.media || [] })
            if (w.quote) conv.quoting = quote
            if (w.importance) box.importance = w.importance
            if (w.scheduleAt) box.scheduleAt = w.scheduleAt
            if (w.files) conv.pendingFiles = w.files
            if (w.cloud) conv.cloudAttachForTest().pending = [{ key: "k1", name: "plan.docx", file: { name: "plan.docx" } }]
            if (w.clip) box.videoClip = { path: "/rec/mine.mp4", id: "c1", url: "https://example.com/c1", thumb: "", duration: 3 }
        }
        function holds(conv) {
            const box = conv.composeForTest()
            return { text: text(conv), quote: conv.quoting ? conv.quoting.message_id : "", importance: box.importance, scheduleAt: box.scheduleAt, files: conv.pendingFiles.join(","),
                     cloud: conv.cloudAttachForTest().pending.map(c => c.key).join(","), clip: box.videoClip ? box.videoClip.path : "" }
        }
        function same(w) {
            return JSON.stringify({ text: w.text || "", quote: w.quote ? "5" : "", importance: w.importance || "", scheduleAt: w.scheduleAt || 0, files: (w.files || []).join(","), cloud: w.cloud ? "k1" : "", clip: w.clip ? "/rec/mine.mp4" : "" })
        }

        function test_what_you_were_writing_is_there_after_it_went_data() {
            return [
                { tag: "text", w: { text: "my own" } },
                { tag: "formatting", w: { text: "my own", html: "<p>my <b>own</b></p>" }, has: "font-weight" },
                { tag: "a picture", w: { text: "my own", html: "<p>my own<img src=\"file:///tmp/mine.png\" width=\"20\" height=\"20\"></p>", media: [{ src: "file:///tmp/mine.png", kind: "picture" }] }, has: "/tmp/mine.png" },
                { tag: "a reply", w: { text: "my own", quote: true } },
                { tag: "marked urgent", w: { text: "my own", importance: "urgent" } },
                { tag: "for later", w: { text: "my own", scheduleAt: 4102444800000 } },
                { tag: "a quote alone", w: { quote: true } },
                { tag: "files", w: { text: "my own", files: ["/home/u/mine.pdf"], cloud: true } },
                { tag: "a file alone", w: { files: ["/home/u/mine.pdf"] } },
                { tag: "a clip", w: { text: "my own", clip: true } },
                { tag: "nothing", w: {} },
            ]
        }
        function test_what_you_were_writing_is_there_after_it_went(d) {
            const conv = conversation()
            write(conv, d.w)
            // (All that Send would take from the box, formatting and pictures too.)
            const all = JSON.stringify(conv.composeState())
            if (d.has) verify(all.indexOf(d.has) >= 0, all)
            compare(conv.composeState().media.length, (d.w.media || []).length)
            conv.adoptAndSend(top.m("the other"))
            compare(JSON.stringify(conv.composeState()), all)
            compare(JSON.stringify(went()), JSON.stringify([["text", "the other"]]), "not alone")
            compare(calls("setReplyQuoteFromBox")[0][0], "", "your quote went with it")
            compare(calls("setNextImportance")[0][0], "", "your delivery option went with it")
            compare(calls("setNextSchedule")[0][0], "", "it went at your time")
            compare(JSON.stringify(holds(conv)), same(d.w))
            // (Its draft too, once it's saved again.)
            wait(1200)
            const kept = top.chat in drafts ? JSON.parse(drafts[top.chat]) : { text: "", html: "", media: [] }
            compare(kept.text.replace(/\uFFFC/g, ""), d.w.text || "")
            compare(JSON.stringify(kept.media), JSON.stringify(d.w.media || []))
            if (d.has) verify(kept.html.indexOf(d.has) >= 0, kept.html)
            compare(JSON.stringify(conv.composeState()), all)
            compare(JSON.stringify(holds(conv)), same(d.w))
        }

        // A file or a clip of yours that is still going up goes on doing so,
        // and is only yours once it's there: nothing is sent by itself.
        function test_yours_still_going_up_stays_yours_data() { return [{ tag: "a file" }, { tag: "a clip" }] }
        function test_yours_still_going_up_stays_yours(d) {
            const conv = conversation()
            const box = conv.composeForTest()
            const file = d.tag === "a file"
            write(conv, file ? { text: "my own", files: ["/home/u/mine.pdf"] } : { text: "my own" })
            if (file) chatBackend.attachUploadsJson = JSON.stringify({ [top.chat + "\n/home/u/mine.pdf"]: { progress: 30, done: false, error: "" } })
            else box.videoClip = { path: "/rec/mine.mp4", uploading: true, id: "", url: "", thumb: "", duration: 3 }
            conv.adoptAndSend(top.m("the other"))
            compare(text(conv), "my own")
            compare(conv.pendingFiles, file ? ["/home/u/mine.pdf"] : [])
            compare(went(), [["text", "the other"]])
            compare(calls("cancelAttachUpload"), [])
            if (file) {
                compare(conv.composeUploads["/home/u/mine.pdf"].progress, 30)
                chatBackend.attachUploadsJson = JSON.stringify({ [top.chat + "\n/home/u/mine.pdf"]: { progress: 100, done: true, error: "" } })
                verify(conv.composeUploads["/home/u/mine.pdf"].done)
            } else {
                verify(box.videoClip && box.videoClip.uploading, "your clip is gone")
                chatBackend.videoClipUploaded("/rec/mine.mp4", JSON.stringify({ id: "v9", url: "https://example.com/v9" }))
                compare(box.videoClip.id, "v9")
            }
            compare(went(), [["text", "the other"]], "yours went by itself")
            compare(text(conv), "my own")
            compare(conv.pendingFiles, file ? ["/home/u/mine.pdf"] : [])
        }
        function cleanup() { chatBackend.attachUploadsJson = "" }

        // New chat's own files, delivery option and text go; yours don't.
        function test_its_own_files_go_and_yours_stay() {
            const conv = conversation()
            write(conv, { text: "my own", files: ["/home/u/mine.pdf"], importance: "urgent" })
            conv.adoptAndSend(Object.assign(top.m("the other"), { files: ["/home/u/theirs.pdf"], importance: "high" }))
            compare(JSON.stringify(holds(conv)), same({ text: "my own", files: ["/home/u/mine.pdf"], importance: "urgent" }))
            compare(went().map(c => [c[0], c[1], c[2]]), [["sendFiles", "/home/u/theirs.pdf", "the other"]])
            compare(calls("setNextImportance")[0][0], "high")
        }

        // New chat's message waits for its clip: beside what you're writing,
        // not in its place, also over another chat and back. It goes by
        // itself once the clip is there.
        function test_one_with_a_clip_waits_beside_it_data() { return [{ tag: "its chat open", away: "" }, { tag: "its chat left", away: "left" }, { tag: "left and back", away: "back" }] }
        function test_one_with_a_clip_waits_beside_it(d) {
            const conv = conversation()
            const w = { text: "my own", quote: true, files: ["/home/u/mine.pdf"] }
            write(conv, w)
            conv.adoptAndSend(Object.assign(top.m("the other"), { html: "<p>the other</p>", clip: { path: "/rec/theirs.mp4", spec: null, thumb: "", duration: 2 }, heldId: "n1" }))
            compare(calls("videoClipUpload"), [[top.chat, "/rec/theirs.mp4", ""]])
            compare(JSON.stringify(holds(conv)), same(w))
            if (d.away) { conv.chatId = "19:elsewhere@thread.v2"; wait(100) }
            if (d.away === "back") { conv.chatId = top.chat; wait(100); compare(text(conv), "my own", "mixed on the way back") }
            compare(went(), [])
            chatBackend.videoClipUploaded("/rec/theirs.mp4", JSON.stringify({ id: "v1", url: "https://example.com/v1" }))
            compare(went().length, 1)
            const s = went()[0]
            compare([s[0], s[1], JSON.parse(s[2]).id], ["sendWithClipTo", top.chat, "v1"])
            verify(s[3].indexOf("the other") >= 0 && JSON.stringify(s).indexOf("my own") < 0 && JSON.stringify(s).indexOf("Lunch?") < 0, JSON.stringify(s))
            if (d.away === "left") { conv.chatId = top.chat; wait(100) }
            compare(text(conv), "my own")
            compare(conv.pendingFiles, ["/home/u/mine.pdf"])
            tryVerify(() => top.chat in drafts)
            compare(JSON.parse(drafts[top.chat]).text, "my own")
        }

        // It can't go (refused at Send, its clip not stored): nothing is
        // sent, and neither text is lost. It's put before yours, as any
        // message that comes back is.
        function test_one_that_cant_go_loses_neither_data() { return [{ tag: "refused", clip: false }, { tag: "its clip isn't stored", clip: true }] }
        function test_one_that_cant_go_loses_neither(d) {
            const conv = conversation({ sendRefusal: d.clip ? "" : "This message is too large." })
            write(conv, { text: "my own", files: ["/home/u/mine.pdf"] })
            const p = Object.assign(top.m("the other"), { files: d.clip ? [] : ["/home/u/theirs.pdf"], clip: d.clip ? { path: "/rec/theirs.mp4", spec: null, thumb: "" } : null })
            conv.adoptAndSend(p)
            if (d.clip) chatBackend.videoClipUploaded("/rec/theirs.mp4", JSON.stringify({ error: "no" }))
            compare(went(), [])
            const t = text(conv)
            verify(t.indexOf("the other") >= 0 && t.indexOf("my own") > t.indexOf("the other"), t)
            compare(conv.pendingFiles.slice().sort(), d.clip ? ["/home/u/mine.pdf"] : ["/home/u/mine.pdf", "/home/u/theirs.pdf"])
            compare(conv.composeForTest().videoClip ? conv.composeForTest().videoClip.path : "", d.clip ? "/rec/theirs.mp4" : "")
        }
    }
}
