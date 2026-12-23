// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A message that couldn't go, back in its box (Conversation.returnToBox,
// the backend's composeReturned): it's read through RichText's importer, so
// a second Send sends the very message again, field by field: its HTML
// (code blocks, quotes and inline code are the importer's to rebuild;
// backend_net_tests.rs and rich_text.rs check the real one), pictures,
// quote, a delivery option set back to normal, and no schedule. What the
// box held since stays after it, through the importer too. The fake
// RichText (the mocks) remembers what it imported and exports it again;
// the fake backend records every call. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800; height: 600

    Ost.Theme { id: theme }
    QtObject {
        id: chatBackend
        property var calls: []
        function rec(name, args) { calls = calls.concat([[name].concat(Array.from(args))]) }
        function sendRefusal() { return "" }
        function editorClose() {}
        function editorSetText() {}
        function setDraft() { rec("setDraft", arguments) }
        function setNextUrlPreview() { rec("setNextUrlPreview", arguments) }
        function setNextAppCard() { rec("setNextAppCard", arguments) }
        function setNextLoop() { rec("setNextLoop", arguments) }
        function setNextImportance() { rec("setNextImportance", arguments) }
        function setNextSchedule() { rec("setNextSchedule", arguments) }
        function sendThreadReply() { rec("sendThreadReply", arguments) }
        function sendThreadFilesHtml() { rec("sendThreadFilesHtml", arguments) }
        function sendThreadClip() { rec("sendThreadClip", arguments) }
    }
    Ost.ComposeBox {
        id: box
        width: 600
    }
    readonly property string channel: "19:0123456789abcdef0123456789abcdef@thread.tacv2"
    readonly property var picture: ({ src: "file:///tmp/ost-returned-p.png", kind: "pasted" })
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })
    // RichText's export of the box at the first Send.
    readonly property string sent: "<p>run <code>ls -l</code> first</p><blockquote><p>the quoted words</p></blockquote>"
        + "<p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"codeBlockEditor-1\">&nbsp;</p>"
        + "<pre class=\"language-rust\" itemid=\"codeBlockEditor-1\"><code>let a = 1;</code></pre>"
        + "<p><img src=\"file:///tmp/ost-returned-p.png\"></p>"

    TestCase {
        name: "ComposeBoxReturned"
        when: windowShown
        // What the fake RichText holds (as its export).
        property string doc: ""
        function init() {
            chatBackend.calls = []
            const r = box.richForTest()
            r.mockCalls = []
            // (The importer rebuilds the document; here the box's text gets
            // the HTML so it isn't empty and its pictures are in use.)
            r.mockReturns = {
                importHtml: (h) => { doc = h; box.setHtml(h) },
                exportHtml: () => doc,
            }
            doc = ""
            box.clear(); box.videoClip = null; box.quote = null; box.importance = ""; box.scheduleAt = 0
            r.mockCalls = []
        }
        function imports() { return box.richForTest().mockCalls.filter(c => c[0] === "importHtml").map(c => c[1]) }
        function returned() {
            // rich_back's form: Important was set back to normal.
            return { text: "run ls -l first", html: root.sent, media: [root.picture], quote: root.quote, scheduleAt: 0, importance: "" }
        }

        function test_a_second_send_sends_the_same_field_by_field() {
            const d = returned()
            box.setDraftState(d)
            // (Conversation.restoreSendOptions: the quote; "" sets nothing.)
            box.quote = d.quote
            // Read by the importer, as it was exported.
            compare(imports(), [root.sent])
            compare(box.media, [root.picture])
            compare(box.videoClip, null)
            compare(box.importance, "")
            compare(box.sendAsReply(root.channel, "1797900000000", [], false), true)
            const s = chatBackend.calls.find(c => c[0] === "sendThreadReply")
            verify(!!s, JSON.stringify(chatBackend.calls))
            compare(s[1], root.channel)
            compare(s[2], "1797900000000")
            compare(s[3], root.sent)
            compare(s[4], JSON.stringify([root.picture]))
            compare(s[5], JSON.stringify(root.quote))
            // Normal again, no schedule, no clip.
            compare(chatBackend.calls.find(c => c[0] === "setNextImportance"), ["setNextImportance", ""])
            compare(chatBackend.calls.find(c => c[0] === "setNextSchedule"), ["setNextSchedule", ""])
            verify(!chatBackend.calls.some(c => c[0] === "sendThreadClip"))
        }
        // Typed since: the message first, then what's there now, both
        // through the importer (Conversation.returnToBox).
        function test_what_was_typed_since_stays_after_it() {
            box.richForTest().mockReturns.importHtml("<p>typed <code>since</code></p>")
            box.richForTest().mockCalls = []
            box.prependHtml(root.sent)
            compare(imports(), [root.sent + "<p>typed <code>since</code></p>"])
        }
    }
}
