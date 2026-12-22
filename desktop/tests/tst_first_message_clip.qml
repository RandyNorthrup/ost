// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A new chat's first message with a clip (FirstMessageClip.qml, TASK-0953):
// sent only into the chat it was written in, with that chat's text; the
// chat you moved to is never sent to and its draft never touched; a clip
// that can't be stored stays with its chat. `conv` does what
// Conversation.qml does around it (drafts saved and loaded on a switch,
// the box sent when its clip is stored). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root

    QtObject {
        id: chats
        signal videoClipUploaded(string path, string json)
        property var drafts: ({})
        // [chat, clip id, html] sent with send_with_clip_to; uploads [chat, path]
        property var sentTo: []
        property var uploads: []
        // send_with_clip_to's answer: false as its box's Send refuses (a
        // schedule in the past, too large).
        property bool accepts: true
        function draftJson(chat) { return drafts[chat] ? JSON.stringify(drafts[chat]) : "" }
        function setDraft(chat, text) { const d = Object.assign({}, drafts); if (text) d[chat] = { text: text, html: "<p>" + text + "</p>", media: [] }; else delete d[chat]; drafts = d }
        // The pictures each send_with_clip_to carried.
        property var sentMedia: []
        function sendWithClipTo(chat, clip, html, media) { if (!accepts) return false; sentTo = sentTo.concat([[chat, JSON.parse(clip).id, html]]); sentMedia = sentMedia.concat([JSON.parse(media)]); return true }
        function videoClipUpload(chat, path, thumb) { uploads = uploads.concat([[chat, path]]) }
    }
    QtObject {
        id: renderer
        signal clipRendered(string json)
        property var removed: []
        function removeRecorderFile(path) { removed = removed.concat([path]) }
    }
    Ost.FirstMessageClip { id: first; chats: chats; renderer: renderer }

    // Conversation.qml's part.
    QtObject {
        id: conv
        property string chat: ""
        property string text: ""
        property var clip: null
        // The box's pictures ([{src}]).
        property var media: []
        property bool sendAfterClip: false
        // [chat, text, clip id] sent from the box (sendCompose: the open chat).
        property var sentFromBox: []
        function html() { return (conv.text ? "<p>" + conv.text + "</p>" : "") + conv.media.map(m => "<img src=\"" + m.src + "\" />").join("") }
        function adopt(chat, text, clip, media) { conv.chat = chat; conv.text = text; conv.media = media || []; conv.clip = clip; conv.sendAfterClip = true; first.started(chat, conv.html(), conv.media) }
        function switchTo(chat) {
            if (first.leaving(conv.chat, conv.clip, conv.html(), conv.media)) { conv.clip = null; conv.sendAfterClip = false }
            // saveDraft: a draft keeps its pictures with its text; with no
            // text there's none (ComposeBox.draftState).
            chats.setDraft(conv.chat, conv.text)
            if (conv.text) chats.drafts[conv.chat].media = conv.media
            conv.chat = chat
            const d = chats.drafts[chat]; conv.text = d ? d.text : ""; conv.media = d ? d.media : []
            const back = first.arriving(chat)
            if (back) { conv.clip = back; if (first.waitingIn === chat) conv.sendAfterClip = true }
        }
        // ClipBoxes: an upload's result goes to the box whose clip it is.
        property Connections boxUploads: Connections {
            target: chats
            function onVideoClipUploaded(path, json) {
                const r = JSON.parse(json)
                if (conv.clip && conv.clip.path === path && !r.error) conv.boxStored(r.id)
            }
        }
        // ClipBoxes: the box's clip stored.
        function boxStored(id) {
            conv.clip = Object.assign({}, conv.clip, { id: id, uploading: false })
            if (conv.sendAfterClip && first.storedIn(conv.chat)) { conv.sendAfterClip = false; conv.sentFromBox = conv.sentFromBox.concat([[conv.chat, conv.text, conv.clip.id]]); conv.text = ""; conv.clip = null }
        }
    }
    readonly property string t2: "19:new-test2@thread.v2"
    readonly property string t1: "19:me_t1@unq.gbl.spaces"
    function clip() { return { path: "/rec/clip1.mp4", thumb: "/rec/clip1.jpg", uploading: true, id: "", url: "" } }

    TestCase {
        name: "FirstMessageClip"
        function init() {
            chats.drafts = ({}); chats.sentTo = []; chats.sentMedia = []; chats.uploads = []; chats.accepts = true; renderer.removed = []
            first.waitingIn = ""; first.held = null; first.written = null
            conv.chat = ""; conv.text = ""; conv.media = []; conv.clip = null; conv.sendAfterClip = false; conv.sentFromBox = []
        }

        function test_stored_in_its_own_chat_goes_from_the_box() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.boxStored("clip-1")
            compare(conv.sentFromBox, [[root.t2, "hi test2", "clip-1"]])
            compare(chats.sentTo, [])
        }
        // The case that sent to the wrong person: test2's first message with
        // a clip, test1's chat opened (with test1's own unsent draft) before
        // the clip was stored.
        function test_stored_after_moving_on_goes_to_its_own_chat_only() {
            chats.setDraft(root.t1, "not yet for test1")
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(conv.sentFromBox, [])
            compare(chats.sentTo, [[root.t2, "clip-1", "<p>hi test2</p>"]])
            // test1's draft is untouched, test2's text went with its clip.
            compare(chats.drafts[root.t1].text, "not yet for test1")
            compare(conv.text, "not yet for test1")
            compare(chats.drafts[root.t2], undefined)
            compare(conv.clip, null)
        }
        function test_a_clip_that_cant_be_stored_stays_with_its_chat() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ error: "offline" }))
            compare(chats.sentTo, [])
            compare(conv.clip, null)
            conv.switchTo(root.t2)
            compare(conv.text, "hi test2")
            compare(conv.clip.error, "offline")
            // Nothing sends it by itself: it's there to send again or remove.
            compare(conv.sendAfterClip, false)
            compare(conv.sentFromBox, [])
        }
        // Its send refused (its saved schedule has passed meanwhile): its
        // draft stays as it was, and the stored clip is back in its box with
        // it, to send from there; nothing sends it by itself.
        function test_a_refused_send_leaves_its_draft_and_clip_to_its_chat() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            chats.accepts = false
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(chats.sentTo, [])
            compare(chats.drafts[root.t2].text, "hi test2")
            compare(conv.text, "")
            conv.switchTo(root.t2)
            compare(conv.text, "hi test2")
            compare(conv.clip.id, "clip-1")
            compare(conv.clip.uploading, false)
            compare(conv.sendAfterClip, false)
            compare(first.waitingIn, "")
            compare(conv.sentFromBox, [])
        }
        // Text written in its chat after the clip was held (back there,
        // more typed, left again before it was stored) is never lost: the
        // clip goes with the draft as it is when the clip is stored, the
        // newer text included, and only then is that draft cleared.
        function test_text_written_since_goes_with_the_clip() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            conv.switchTo(root.t2)
            conv.text = "hi test2, and one more thing"
            conv.switchTo(root.t1)
            compare(chats.drafts[root.t2].text, "hi test2, and one more thing")
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(chats.sentTo, [[root.t2, "clip-1", "<p>hi test2, and one more thing</p>"]])
            compare(chats.drafts[root.t2], undefined)
            compare(conv.sentFromBox, [])
        }
        // Text removed in its chat after the clip was held (back there, the
        // text deleted, left again before it was stored) stays removed: the
        // clip goes alone, not with the first message as adopted.
        function test_text_removed_since_stays_removed() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            conv.switchTo(root.t2)
            conv.text = ""
            conv.switchTo(root.t1)
            compare(chats.drafts[root.t2], undefined)
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(chats.sentTo, [[root.t2, "clip-1", ""]])
            compare(chats.sentMedia, [[]])
        }
        // The same with a picture: one removed there stays removed.
        function test_a_picture_removed_since_stays_removed() {
            const pic = { src: "file:///tmp/first-pic.png", kind: "pasted" }
            conv.adopt(root.t2, "", root.clip(), [pic])
            conv.switchTo(root.t1)
            conv.switchTo(root.t2)
            conv.media = []
            conv.switchTo(root.t1)
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(chats.sentTo, [[root.t2, "clip-1", ""]])
            compare(chats.sentMedia, [[]])
        }
        // Left with only its picture (no text, so no draft): it goes.
        function test_a_picture_kept_goes_with_the_clip() {
            const pic = { src: "file:///tmp/first-pic.png", kind: "pasted" }
            conv.adopt(root.t2, "", root.clip(), [pic])
            conv.switchTo(root.t1)
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(chats.sentTo, [[root.t2, "clip-1", "<img src=\"file:///tmp/first-pic.png\" />"]])
            compare(chats.sentMedia, [[pic]])
        }
        function test_back_before_it_is_stored_it_goes_from_its_box() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            conv.switchTo(root.t2)
            compare(conv.clip.path, "/rec/clip1.mp4")
            conv.boxStored("clip-1")
            compare(conv.sentFromBox, [[root.t2, "hi test2", "clip-1"]])
            compare(chats.sentTo, [])
        }
        // An edited clip, made into one file after you've moved on: stored
        // for its own chat.
        function test_a_rendered_clip_is_stored_for_its_own_chat() {
            conv.adopt(root.t2, "hi test2", { spec: { segments: [{ path: "/rec/a.webm" }] }, thumb: "/rec/a.jpg", rendering: true, uploading: true, id: "", url: "" })
            conv.switchTo(root.t1)
            renderer.clipRendered(JSON.stringify({ source: "/rec/a.webm", path: "/rec/a.mp4", duration: 3000 }))
            compare(chats.uploads, [[root.t2, "/rec/a.mp4"]])
            compare(renderer.removed, ["/rec/a.webm"])
            chats.videoClipUploaded("/rec/a.mp4", JSON.stringify({ id: "clip-2", url: "https://ams/clip-2" }))
            compare(chats.sentTo, [[root.t2, "clip-2", "<p>hi test2</p>"]])
        }
        // Another box's clip (yours, recorded in test1) is not the first message's.
        function test_another_chats_clip_is_left_alone() {
            conv.adopt(root.t2, "hi test2", root.clip())
            conv.switchTo(root.t1)
            chats.videoClipUploaded("/rec/other.mp4", JSON.stringify({ id: "clip-9", url: "https://ams/clip-9" }))
            compare(chats.sentTo, [])
            conv.clip = { path: "/rec/mine.mp4", uploading: true, id: "" }
            chats.videoClipUploaded("/rec/mine.mp4", JSON.stringify({ id: "clip-8", url: "https://ams/clip-8" }))
            compare(conv.sentFromBox, [])
        }
        function test_a_removed_clip_waits_for_nothing() {
            conv.adopt(root.t2, "hi test2", root.clip())
            first.cancel()
            conv.switchTo(root.t1)
            compare(first.held, null)
            chats.videoClipUploaded("/rec/clip1.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            compare(chats.sentTo, [])
        }
    }
}
