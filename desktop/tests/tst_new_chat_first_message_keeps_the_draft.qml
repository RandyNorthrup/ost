// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// New chat's first message into a 1:1 that already has a kept draft (text, a
// quote, a scheduled time, files): it goes at once with only what the form
// set, and the draft stays as it was, in the box and in the store
// (Conversation.adoptAndSend, TASK-1071). One that can't go is in the box
// ahead of the draft; one with a clip waits beside the box. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true; userMri: "8:orgid:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What it still reads from Main.qml's context: the chat list's rows.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string chat: "19:one_two@unq.gbl.spaces"
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:two", sender_name: "Two", preview: "what was said" })
    readonly property real later: 4102444800000
    readonly property var kept: ({ text: "kept words", html: "", media: [], quote: top.quote, importance: "urgent", scheduleAt: top.later })
    // The form's message (NewChat.message()); the mock's rich-text import is
    // a stand-in, so its HTML is given only where it's sent as it is.
    function m(text, more) { return Object.assign({ text: text, html: "", media: [], preview: "", importance: "", files: [], cloud: [], clip: null }, more || {}) }

    TestCase {
        name: "NewChatFirstMessageKeepsTheDraft"
        when: windowShown

        SignalSpy { id: sends; signalName: "send" }
        SignalSpy { id: went; signalName: "composeSent" }

        property var conv: null
        // The chat with `draft` kept, open as New chat opens it.
        function open(draft, refusal) {
            const r = { draftJson: draft ? JSON.stringify(draft) : "", sendRefusal: refusal || "", keepDraftOptions: true, sendWithClipTo: true, shownQuote: JSON.stringify(top.quote) }
            chatBackend.mockReturns = r
            chatBackend.chatMembersJson = JSON.stringify([{ mri: "8:orgid:two", name: "Two" }, { mri: "8:orgid:me", name: "Me", me: true }])
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: "", messages: [] })
            verify(conv)
            sends.target = conv; went.target = conv
            sends.clear(); went.clear()
            conv.chatId = top.chat; conv.chatName = "Two"
            chatBackend.mockCalls = []
            return conv.composeForTest()
        }
        function calls(name) { return chatBackend.mockCalls.filter(c => c[0] === name) }
        // What the box set for the message that went, its value at the send:
        // the last one before `send`'s call (clearNext's come after it).
        function setBefore(name, at) {
            const list = chatBackend.mockCalls.slice(0, at)
            const c = list.reverse().find(x => x[0] === name)
            return c ? c[1] : undefined
        }
        function boxIsTheDrafts(box, why) {
            compare(box.plainText(), "kept words", why + ": its text")
            compare(conv.quoting ? conv.quoting.message_id : "", top.quote.message_id, why + ": its quote")
            compare(box.scheduleAt, top.later, why + ": its time")
            compare(box.importance, "urgent", why + ": its delivery option")
        }
        // The draft was never written, whatever is saved from here on.
        function draftUntouched(why) {
            conv.saveDraft(top.chat)
            compare(calls("saveDraft"), [], why + ": the kept draft is never written over")
            compare(calls("setDraft"), [], why + ": nor cleared")
        }

        function test_plain_text_goes_alone_and_the_draft_stays() {
            const box = open(top.kept)
            boxIsTheDrafts(box, "opened")
            conv.adoptAndSend(top.m("hello"))
            compare(sends.count, 1, "it goes at once")
            compare(sends.signalArguments[0][0], "hello", "the form's text alone")
            const set = calls("setNextSchedule").map(c => c[1]), quotes = calls("setReplyQuoteFromBox").map(c => c[1]), how = calls("setNextImportance").map(c => c[1])
            compare(set.filter(x => x !== ""), [], "no time of the draft's")
            compare(quotes.filter(x => x !== ""), [], "no quote of the draft's")
            compare(how.filter(x => x !== ""), [], "no delivery option of the draft's")
            compare(calls("setNextKeepsDraft").map(c => c[1]), [true, false], "sent as not the draft, and only this one")
            boxIsTheDrafts(box, "after it went")
            draftUntouched("text")
            compare(went.count, 1, "the form closes")
        }

        function test_formatting_and_pictures_go_the_same_way() {
            const box = open(top.kept)
            conv.adoptAndSend(top.m("bold", { html: "<p><b>bold</b></p>", preview: "fetch", importance: "important" }))
            compare(calls("sendRich").map(c => c[1]), ["<p><b>bold</b></p>"])
            const at = chatBackend.mockCalls.findIndex(c => c[0] === "sendRich")
            compare(setBefore("setReplyQuoteFromBox", at), "")
            compare(setBefore("setNextSchedule", at), "")
            compare(setBefore("setNextImportance", at), "important", "its own delivery option")
            compare(setBefore("setNextUrlPreview", at), "fetch", "its link's preview")
            compare(setBefore("setNextKeepsDraft", at), true)
            const pic = [{ src: "file:///tmp/a.png", kind: "picture" }]
            conv.adoptAndSend(top.m("look", { html: "<p>look<img src=\"file:///tmp/a.png\"></p>", media: pic }))
            compare(calls("sendRichMedia").length, 1)
            compare(calls("sendRichMedia")[0][2], JSON.stringify(pic))
            boxIsTheDrafts(box, "after both")
            draftUntouched("rich")
        }

        // The form asks for its link's preview without knowing the chat;
        // whether the page is loaded is the chat's to say, for the form's
        // message as for the box's: Optional connected experiences and the
        // messaging policy both turn it off.
        function test_no_preview_where_theyre_off_data() {
            return [
                { tag: "both allow it", settings: "", blocked: false, want: "fetch" },
                { tag: "connected experiences off", settings: JSON.stringify({ props: { controllerConnectedServicesEnabled: "false" } }), blocked: false, want: "" },
                { tag: "the policy forbids it", settings: "", blocked: true, want: "" }
            ]
        }
        function test_no_preview_where_theyre_off(row) {
            settingsBackend.settingsJson = row.settings; settingsBackend.urlPreviewsBlocked = row.blocked
            open(top.kept)
            conv.adoptAndSend(top.m("see", { html: "<p><a href=\"https://example.org/a\">see</a></p>", preview: "fetch" }))
            const at = chatBackend.mockCalls.findIndex(c => c[0] === "sendRich")
            verify(at >= 0, "it goes either way")
            compare(setBefore("setNextUrlPreview", at), row.want)
            compare(conv.composeState().previewsAllowed, row.want !== "", "the box's own message is told the same")
        }
        function cleanup() { settingsBackend.settingsJson = ""; settingsBackend.urlPreviewsBlocked = false }

        function test_files_go_without_the_drafts_files() {
            const box = open(top.kept)
            conv.pendingFiles = ["/tmp/kept.png"]
            conv.adoptAndSend(top.m("two", { files: ["/tmp/two.png"] }))
            const sent = calls("sendFiles").concat(calls("sendFilesHtml"))
            compare(sent.length, 1)
            compare(String(sent[0][1]), "/tmp/two.png", "the form's file alone")
            compare(conv.pendingFiles, ["/tmp/kept.png"], "the draft's file stays")
            boxIsTheDrafts(box, "after the files")
            draftUntouched("files")
        }

        function test_refused_its_in_the_box_ahead_of_the_draft() {
            const box = open(top.kept, "Too large")
            conv.adoptAndSend(top.m("hello", { files: ["/tmp/two.png"] }))
            compare(sends.count + calls("sendFiles").length + calls("sendFilesHtml").length, 0, "nothing goes")
            compare(went.count, 0)
            compare(conv.pendingFiles, ["/tmp/two.png"], "its file is in the box")
            compare(box.scheduleAt, top.later, "the draft's time stays")
            compare(conv.quoting.message_id, top.quote.message_id, "and its quote")
            compare(box.bannerText, "Too large")
        }

        function test_with_a_clip_it_waits_beside_the_box() {
            const box = open(top.kept)
            const clip = { path: "/tmp/clip.mp4", thumb: "/tmp/clip.jpg", duration: 2000, width: 640, height: 360 }
            conv.adoptAndSend(top.m("see this", { html: "<p>see this</p>", clip: clip }))
            compare(calls("videoClipUpload").map(c => [c[1], c[2]]), [[top.chat, "/tmp/clip.mp4"]], "its clip is stored at once")
            compare(box.videoClip, null, "not in the draft's box")
            boxIsTheDrafts(box, "while it waits")
            // Leaving and coming back doesn't put it in the box either.
            conv.chatId = "19:other@unq.gbl.spaces"; conv.chatId = top.chat
            compare(box.videoClip, null, "nor when you come back")
            boxIsTheDrafts(box, "back in the chat")
            compare(calls("sendWithClipTo").length, 0)
            chatBackend.videoClipUploaded("/tmp/clip.mp4", JSON.stringify({ id: "0-clip", url: "https://x/0-clip" }))
            const sent = calls("sendWithClipTo")
            compare(sent.length, 1, "it goes once stored")
            compare(sent[0][1], top.chat)
            compare(sent[0][3], "<p>see this</p>")
            compare(JSON.parse(sent[0][5]), { quote: null, importance: "", scheduleAt: 0 }, "nothing of the draft's")
            boxIsTheDrafts(box, "after it went")
            draftUntouched("clip")
        }

        function test_a_clip_that_isnt_stored_is_back_in_the_box() {
            const box = open(top.kept)
            conv.adoptAndSend(top.m("see this", { html: "<p>see this</p>", clip: { path: "/tmp/clip.mp4", thumb: "" } }))
            chatBackend.videoClipUploaded("/tmp/clip.mp4", JSON.stringify({ error: "offline" }))
            compare(calls("sendWithClipTo").length, 0)
            verify(box.videoClip, "its clip is in the box")
            compare(box.videoClip.error, "offline")
            compare(box.scheduleAt, top.later, "with the draft's time")
        }

        // Its clip isn't stored while another chat is open: it's in its
        // chat's box when you open that chat.
        function test_one_that_failed_elsewhere_is_in_its_box_when_you_return() {
            const box = open(top.kept)
            conv.adoptAndSend(top.m("see this", { html: "<p>see this</p>", clip: { path: "/tmp/clip.mp4", thumb: "" } }))
            conv.chatId = "19:other@unq.gbl.spaces"
            chatBackend.videoClipUploaded("/tmp/clip.mp4", JSON.stringify({ error: "offline" }))
            compare(box.videoClip, null, "in another chat's box")
            conv.chatId = top.chat
            verify(box.videoClip, "its clip is in its chat's box")
            compare(box.videoClip.error, "offline")
        }

        // It failed while its chat's box had a clip of its own, so it still
        // waits for that box: another chat's box never gets it.
        function test_one_that_failed_never_comes_into_another_chats_box() {
            const box = open(top.kept)
            box.videoClip = { path: "/tmp/own.mp4", id: "own", url: "https://x/own", thumb: "", duration: 3 }
            conv.adoptAndSend(top.m("see this", { html: "<p>see this</p>", clip: { path: "/tmp/clip.mp4", thumb: "" } }))
            chatBackend.videoClipUploaded("/tmp/clip.mp4", JSON.stringify({ error: "offline" }))
            compare(box.videoClip.path, "/tmp/own.mp4")
            conv.chatId = "19:other@unq.gbl.spaces"
            compare(box.videoClip ? box.videoClip.path : "", "", "the first chat's clip is in another chat's box")
            wait(300)
            compare(box.videoClip ? box.videoClip.path : "", "")
        }

        // It waited for the box's own clip to go: once that is sent, or
        // taken out, it's in the box, after what the box held has gone and
        // ahead of what it still holds.
        function test_one_that_failed_is_in_the_box_once_your_clip_is_gone_data() {
            return [{ tag: "sent", text: "see this" }, { tag: "taken out", text: "see this\nkept words" }]
        }
        function test_one_that_failed_is_in_the_box_once_your_clip_is_gone(row) {
            const box = open(top.kept)
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendWithClip: true })
            // (Its HTML is read back into the box here, as RichText does.)
            box.richForTest().mockReturns = ({ exportHtml: () => "<p>" + box.plainText() + "</p>", importHtml: h => box.setHtml(h) })
            box.videoClip = { path: "/tmp/own.mp4", id: "own", url: "https://x/own", thumb: "", duration: 3 }
            conv.adoptAndSend(top.m("see this", { html: "<p>see this</p>", clip: { path: "/tmp/clip.mp4", thumb: "" } }))
            chatBackend.videoClipUploaded("/tmp/clip.mp4", JSON.stringify({ error: "offline" }))
            wait(50)
            compare(box.videoClip.path, "/tmp/own.mp4", "your clip stays")
            compare(box.plainText(), "kept words", "and your text")
            if (row.tag === "sent") conv.sendForTest()
            else box.clipRemoved()
            tryVerify(() => !!box.videoClip && box.videoClip.path === "/tmp/clip.mp4", 2000, "its clip is in the box")
            compare(box.videoClip.error, "offline")
            compare(box.plainText().replace(/\u2029/g, "\n"), row.text)
            compare(calls("sendWithClip").length, row.tag === "sent" ? 1 : 0, "it doesn't go by itself")
            compare(calls("sendWithClipTo").length, 0)
        }

        // A chat with nothing kept: as before, its clip waits in the box.
        function test_with_nothing_kept_the_clip_waits_in_the_box() {
            const box = open(null)
            conv.adoptAndSend(top.m("see this", { clip: { path: "/tmp/clip.mp4", thumb: "" } }))
            verify(box.videoClip && box.videoClip.uploading, "in the box, being stored")
            compare(box.plainText(), "see this")
            compare(conv.sendAfterClipForTest(), true)
        }
    }
}
