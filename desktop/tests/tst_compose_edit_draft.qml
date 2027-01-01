// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An edit that wasn't saved is kept as that message's edit draft
// (TASK-1012, desktop/src/edit_drafts.rs): Edit on that message opens with
// it, even over a newer version of the message, and only on that message;
// a cancel drops it. The fake backend (`chatBackend`, the name the box
// uses) keeps drafts by message id and records the drops. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800; height: 600
    // The box reads its backends through the Backends registry (TASK-0846):
    // its members are these stand-ins.
    Component.onCompleted: { Backends.chat = chatBackend; Backends.appHost = appHostBackend }

    Ost.Theme { id: theme }
    QtObject {
        id: chatBackend
        property var drafts: ({})
        property var asked: []
        property var dropped: []
        function editDraftJson(id) { asked = asked.concat([id]); return drafts[id] || "" }
        function dropEditDraft(id) { dropped = dropped.concat([id]) }
        function editorClose() {}
        function editorSetText() {}
        function channelAction() {}
        property string currentChatId: "19:chan@thread.tacv2"
    }
    QtObject {
        id: appHostBackend
        function loopHostRequest() {}
    }
    Ost.ComposeBox {
        id: box
        width: 600
        editing: true
    }
    Ost.ComposeBox {
        id: newBox
        width: 600
    }
    // A channel post's edit box (its subject and who may reply).
    Ost.ComposeBox {
        id: postBox
        width: 600
        editing: true
        post: true
    }
    // RichText in the tests is a stand-in that records calls: here it holds
    // the HTML it was given (importHtml) and gives it back (exportHtml), and
    // shows it in the box.
    function richOf(item) {
        for (const c of item.children) {
            if (c.mockCalls !== undefined && typeof c.exportHtml === "function") return c
            const r = richOf(c)
            if (r) return r
        }
        return null
    }
    // (Returns {held, calls()}: the HTML it holds, and its calls.)
    function fakeRich(b) {
        const r = richOf(b)
        const st = { held: "", calls: () => r.mockCalls }
        r.mockCalls = []
        r.mockReturns = { exportHtml: () => st.held, importHtml: (h, c) => { st.held = h; b.insertHtmlAt(0, h) } }
        return st
    }
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })
    // A time a day ahead of the run.
    readonly property real ahead: Date.now() + 24 * 3600 * 1000
    function message(id, text) { return { id: id, html: "<p>" + text + "</p>", text: text } }

    TestCase {
        name: "ComposeEditDraft"
        when: windowShown
        function init() {
            chatBackend.drafts = {}; chatBackend.asked = []; chatBackend.dropped = []
            box.clear(); box.quote = null; box.importance = ""; box.media = []; box.videoClip = null; box.editLocalFiles = []; box.scheduleAt = 0
            for (const b of [box, postBox]) fakeRich(b)
        }

        // TASK-1180: HTML put in the box as Qt reads it is followed by
        // RichText's "imported" over what was put in, so an edited table
        // gains no empty line (rich_text.rs has the shapes); text that was
        // there already isn't touched.
        function test_html_put_in_loses_the_line_qt_adds_after_a_table() {
            const rich = fakeRich(box)
            const table = "<p>a</p><table><tr><td><p>x</p></td></tr></table><p>b</p>"
            const imported = () => rich.calls().filter(c => c[0] === "apply" && c[3] === "imported")
            box.setMessage({ id: "1797900000030", edit_html: table, text: "a x b" })
            const n = box.plainText().length
            verify(n > 0)
            compare(imported(), [["apply", 0, n, "imported", ""]])
            box.insertHtmlAt(0, table)
            const grew = box.plainText().length - n
            verify(grew > 0)
            compare(imported()[1], ["apply", 0, grew, "imported", ""])
        }
        // The same for quoted lines, which Qt reads as plain indents
        // (TASK-1255).
        function test_html_put_in_keeps_its_quotes() {
            const rich = fakeRich(box)
            const quoted = "<p>a</p><blockquote><p>q</p></blockquote><p>b</p>"
            const imported = () => rich.calls().filter(c => c[0] === "apply" && c[3] === "imported")
            box.setMessage({ id: "1797900000030", edit_html: quoted, text: "a q b" })
            const n = box.plainText().length
            verify(n > 0)
            compare(imported(), [["apply", 0, n, "imported", ""]])
            box.insertHtmlAt(0, quoted)
            const grew = box.plainText().length - n
            verify(grew > 0)
            compare(imported()[1], ["apply", 0, grew, "imported", ""])
        }

        // What Done sends for an edit (Conversation.qml and the post views:
        // chatBackend.editMessageWith(id, formattedText(), quote, media,
        // editExtras())).
        function doneSends(b) {
            return { html: b.formattedText(), quote: b.quote ? JSON.stringify(b.quote) : "", media: JSON.stringify(b.mediaInUse()), extras: JSON.parse(b.editExtras()) }
        }

        // The principle: an edit that changes every field, failed, then
        // Edit again: a second Done sends what the first did, field by
        // field (all but what isn't restored: cloud files, a new Loop
        // component, other channels).
        function test_a_failed_edit_comes_back_so_done_sends_it_again_as_it_was() {
            const rich = fakeRich(postBox)
            const clipA = { id: "0-wus-d1-aaaaaaaaaaaaaaaa", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-aaaaaaaaaaaaaaaa" }
            const clipB = { id: "0-wus-d1-bbbbbbbbbbbbbbbb", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-bbbbbbbbbbbbbbbb", duration: 4000, width: 1280, height: 720, path: "/tmp/b.mp4", thumb: "/tmp/b.jpg" }
            const loopUrl = "https://example.sharepoint.com/:fl:/g/contentstorage/x/loop1"
            const m = {
                id: "1797900000020", html: "<p>as sent</p>", text: "as sent", importance: "urgent", subject: "Old subject",
                files: [{ object_url: "https://example.test/a.docx", name: "a.docx" }, { object_url: "https://example.test/b.docx", name: "b.docx" }],
                videos: [clipA],
                cards: [{ content_type: "application/vnd.microsoft.card.fluidEmbedCard", content: { componentUrl: loopUrl } }]
            }
            postBox.setMessage(m)
            // The person's edit: formatting (a code block, a quote, inline
            // code), the urgency taken off, the clip replaced, a file taken
            // off and one added, the Loop component discarded, a new
            // subject, replies limited.
            rich.held = "<pre data-lang=\"js\">let a = 1</pre><blockquote><p>quoted</p></blockquote><p>use <code>x</code></p>"
            postBox.quote = root.quote
            postBox.importance = ""
            postBox.removedClips = postBox.removedClips.concat([postBox.editClip.id]); postBox.editClip = null
            postBox.videoClip = clipB
            postBox.editFiles = postBox.editFiles.filter(f => f.key !== "https://example.test/a.docx")
            postBox.editLocalFiles = ["/home/me/plan.pdf"]
            postBox.discardEditLoop()
            postBox.subject = "New subject"
            postBox.replyPermission = "AuthorAndOwners"
            const first = doneSends(postBox)
            // It fails: the backend keeps it (edit_message_with's EditBack).
            chatBackend.drafts = { "1797900000020": JSON.stringify({ html: first.html, quote: first.quote, media: first.media, importance: first.extras.importance, extras: JSON.stringify(first.extras) }) }
            // Edit again: the box is laid out from the message (RichText
            // holds the message's text), then the draft goes over it.
            postBox.clear(); postBox.quote = null
            rich.held = "<p>as sent</p>"
            postBox.setMessage(m)
            const second = doneSends(postBox)
            compare(second.html, first.html)
            compare(second.quote, first.quote)
            compare(second.media, first.media)
            const skip = ["loop", "crossChannels"]
            const keys = Object.keys(first.extras).concat(Object.keys(second.extras)).filter((k, i, a) => a.indexOf(k) === i && skip.indexOf(k) < 0).sort()
            for (const k of keys) compare(JSON.stringify(second.extras[k]), JSON.stringify(first.extras[k]), k)
            // (The ones this edit changed, as sent the first time.)
            compare(first.extras.importance, "")
            compare(first.extras.removedClips, [clipA.id])
            compare(first.extras.clip.id, clipB.id)
            compare(first.extras.removedLoops, [loopUrl])
            compare(first.extras.removedFiles, ["https://example.test/a.docx"])
            compare(first.extras.files, "/home/me/plan.pdf")
            compare(first.extras.subject, "New subject")
            compare(first.extras.replyPermission, "AuthorAndOwners")
            // And the box shows what the person left: the new clip only (the
            // message's own one taken off), no Loop component.
            compare(postBox.editClip, null)
            compare(postBox.videoClip.path, clipB.path)
            compare(postBox.editLoop, null)
            // The text went back through RichText, as a kept chat draft's.
            verify(rich.calls().some(c => c[0] === "importHtml" && c[1] === first.html))
        }

        // The edit box gets a message with its headings, code and lines, not
        // the form it is shown in (TASK-1437); what RichText makes of them
        // is rich_text.rs's test.
        function test_an_edit_opens_with_its_headings_code_and_lines() {
            box.setMessage({ id: "1", edit_html: '<h2>Title</h2><p>set <code>x</code></p><hr><pre class="language-rust"><code>a</code></pre><p>end</p>' })
            const html = box.editorHtml()
            verify(/<h2[\s>]/.test(html), html)
            verify(html.indexOf("ost-inline-code") > 0 && html.indexOf("ost-code-rust") > 0, html)
            verify(/<hr[\s/>]/.test(html), html)
        }
        function test_a_message_without_a_draft_opens_as_it_is() {
            box.setMessage(root.message("1797900000010", "as sent"))
            compare(chatBackend.asked, ["1797900000010"])
            compare(box.plainText(), "as sent")
            compare(box.editDraftOf, "1797900000010")
        }
        function test_a_kept_edit_comes_back_whole_over_a_newer_version() {
            chatBackend.drafts = { "1797900000011": JSON.stringify({ html: "<p>my unsaved edit</p>", quote: JSON.stringify(root.quote), media: "[]", importance: "high", extras: JSON.stringify({ importance: "high", removedFiles: [], keptFiles: 0, files: "" }) }) }
            // (The message was edited elsewhere since: still the draft.)
            box.setMessage(root.message("1797900000011", "edited elsewhere"))
            compare(box.plainText(), "my unsaved edit")
            compare(box.quote, root.quote)
            compare(box.importance, "high")
            compare(box.media, [])
        }
        function test_a_kept_edit_brings_back_its_clip_files_and_removals() {
            const clip = { id: "0-wus-d1-0123456789abcdef", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d1-0123456789abcdef", duration: 4000, width: 1280, height: 720, path: "/tmp/clip.mp4", thumb: "/tmp/clip.jpg" }
            const extras = { importance: "", removedFiles: ["https://example.test/a.docx"], keptFiles: 1, files: "/home/me/plan.pdf\ncloud:{\"name\":\"x\"}", clip: { id: clip.id, url: clip.url }, clipBox: clip }
            chatBackend.drafts = { "1797900000017": JSON.stringify({ html: "<p>with a clip</p>", quote: "", media: "[]", importance: "", extras: JSON.stringify(extras) }) }
            const m = root.message("1797900000017", "before")
            m.files = [{ object_url: "https://example.test/a.docx", name: "a.docx" }, { object_url: "https://example.test/b.docx", name: "b.docx" }]
            box.setMessage(m)
            compare(box.plainText(), "with a clip")
            compare(box.videoClip.id, clip.id)
            compare(box.videoClip.path, "/tmp/clip.mp4")
            compare(box.editLocalFiles, ["/home/me/plan.pdf"])
            compare(box.editFiles.map(f => f.key), ["https://example.test/b.docx"])
        }
        function test_another_messages_draft_never_shows() {
            chatBackend.drafts = { "1797900000012": JSON.stringify({ html: "<p>for the other one</p>", quote: "", media: "[]", importance: "" }) }
            box.setMessage(root.message("1797900000013", "this one"))
            compare(box.plainText(), "this one")
        }
        function test_a_plain_edit_comes_back_as_its_text() {
            chatBackend.drafts = { "1797900000014": JSON.stringify({ html: "line one<br>line &lt;two&gt;", quote: "", media: "", importance: "" }) }
            box.quote = root.quote
            box.setMessage(root.message("1797900000014", "before"))
            // (A break is the box's line separator.)
            compare(box.plainText().replace(/\u2028/g, "\n"), "line one\nline <two>")
            compare(box.quote, root.quote)
        }
        function test_a_cancel_drops_the_draft() {
            chatBackend.drafts = { "1797900000015": JSON.stringify({ html: "<p>unsaved</p>", quote: "", media: "[]", importance: "" }) }
            box.setMessage(root.message("1797900000015", "before"))
            box.confirmDiscardForTest()
            compare(chatBackend.dropped, ["1797900000015"])
        }
        // A scheduled message's edit not saved (refused, throttled,
        // offline: TASK-1001), kept by its row's id: Edit on it opens with
        // the words and the time Done had, not the time it still has.
        function test_a_scheduled_messages_kept_edit_comes_back_with_its_time() {
            const row = { id: "scheduled:1797000000077", draft_id: "1797000000077", html: "<p>at two</p>", text: "at two", scheduled_at: 1797000000000 }
            chatBackend.drafts = { "scheduled:1797000000077": JSON.stringify({ html: "<p>at three</p>", quote: JSON.stringify(root.quote), media: "[]", importance: "", extras: JSON.stringify({ importance: "", removedFiles: [], files: "", scheduleAt: root.ahead }) }) }
            box.scheduleAt = row.scheduled_at
            box.setMessage(row)
            compare(chatBackend.asked, ["scheduled:1797000000077"])
            compare(box.plainText(), "at three")
            compare(box.quote, root.quote)
            compare(box.scheduleAt, root.ahead)
            box.confirmDiscardForTest()
            compare(chatBackend.dropped, ["scheduled:1797000000077"])
        }
        // A kept time that has passed since (the message is still
        // scheduled, later): the message's own time stays, so Done can't
        // send it at once.
        function test_a_kept_time_that_has_passed_keeps_the_messages_own() {
            const later = Date.now() + 3600 * 1000
            chatBackend.drafts = { "scheduled:1797000000080": JSON.stringify({ html: "<p>x</p>", quote: "", media: "[]", importance: "", extras: JSON.stringify({ importance: "", scheduleAt: Date.now() - 60000 }) }) }
            box.scheduleAt = later
            box.setMessage({ id: "scheduled:1797000000080", html: "<p>y</p>", text: "y", scheduled_at: later })
            compare(box.plainText(), "x", "the words still come back")
            compare(box.scheduleAt, later)
        }
        // (A kept edit with no time keeps the message's.)
        function test_a_kept_edit_without_a_time_keeps_the_boxs() {
            chatBackend.drafts = { "scheduled:1797000000079": JSON.stringify({ html: "<p>x</p>", quote: "", media: "[]", importance: "", extras: JSON.stringify({ importance: "" }) }) }
            box.scheduleAt = 1797000000000
            box.setMessage({ id: "scheduled:1797000000079", html: "<p>y</p>", text: "y", scheduled_at: 1797000000000 })
            compare(box.scheduleAt, 1797000000000)
        }
        function test_a_new_message_box_asks_for_no_edit_draft() {
            newBox.setMessage(root.message("1797900000016", "a draft's form"))
            compare(chatBackend.asked, [])
            compare(newBox.editDraftOf, "")
        }
    }
}
