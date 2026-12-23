// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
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
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })
    function message(id, text) { return { id: id, html: "<p>" + text + "</p>", text: text } }

    TestCase {
        name: "ComposeEditDraft"
        when: windowShown
        function init() {
            chatBackend.drafts = {}; chatBackend.asked = []; chatBackend.dropped = []
            box.clear(); box.quote = null; box.importance = ""; box.media = []; box.videoClip = null; box.editLocalFiles = []
        }

        function test_a_message_without_a_draft_opens_as_it_is() {
            box.setMessage(root.message("1797900000010", "as sent"))
            compare(chatBackend.asked, ["1797900000010"])
            compare(box.plainText(), "as sent")
            compare(box.editDraftOf, "1797900000010")
        }
        function test_a_kept_edit_comes_back_whole_over_a_newer_version() {
            chatBackend.drafts = { "1797900000011": JSON.stringify({ html: "<p>my unsaved edit</p>", quote: JSON.stringify(root.quote), media: "[]", importance: "high" }) }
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
        function test_a_new_message_box_asks_for_no_edit_draft() {
            newBox.setMessage(root.message("1797900000016", "a draft's form"))
            compare(chatBackend.asked, [])
            compare(newBox.editDraftOf, "")
        }
    }
}
