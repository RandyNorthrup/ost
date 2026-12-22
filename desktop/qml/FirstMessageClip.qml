// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A new chat's first message with a recorded clip (TASK-0953): it waits in
// its chat's compose box until the clip is stored, then goes from that box.
// Leave that chat meanwhile and the clip is held for it (the box lets go):
// stored, it's sent into that chat with that chat's text (its saved draft,
// which it then clears) and the quote, delivery option and schedule saved
// with it, by ChatBackend::send_with_clip_to. If that send refuses it, as
// its box's Send would (a schedule in the past, too large), the draft stays
// as it was and the stored clip goes back in its box with it when you're
// back, to send from there. It can't be stored: it stays with that chat and
// goes back in its box, with its text, when you're back. The chat you moved to is never sent to and its draft
// never touched. (Before, the clip was sent when stored from whichever
// chat's box was open: that chat's own unsent draft went with someone
// else's clip. Conversation.qml; desktop/tests/tst_first_message_clip.qml.)
QtObject {
    id: root
    // chatBackend: videoClipUpload(chat, path, thumb), sendWithClipTo(chat,
    // clipJson, html, mediaJson), draftJson(chat), setDraft(chat, text),
    // videoClipUploaded(path, json)
    required property var chats
    // backend: clipRendered(json), removeRecorderFile(path)
    required property var renderer
    // The chat whose first message waits in its box for the clip ("" none).
    property string waitingIn: ""
    // The first message as its box last held it ({html, media}): as
    // adopted, then as it was each time you left its chat. Sent if its
    // chat has no draft to send instead (text and pictures removed there
    // stay removed: empty, the clip goes alone).
    property var written: null
    // A clip held for its chat while you're in another: {chat, clip}.
    property var held: null

    // A first message with a clip waits in `chat`'s box.
    function started(chat, html, media) {
        root.waitingIn = chat || ""
        root.written = { html: html || "", media: media || [] }
    }
    // Nothing waits any more (the clip was removed from the box).
    function cancel() { root.waitingIn = "" }
    // The box's clip was stored in `chat`: true when it's the first
    // message's, to send from the box now.
    function storedIn(chat) {
        if (!root.waitingIn || root.waitingIn !== chat) return false
        root.waitingIn = ""
        return true
    }
    // Leaving `chat` with `clip` in its box, which holds `html` and `media`
    // now: true when it's held for that chat (the box lets go of it).
    function leaving(chat, clip, html, media) {
        if (!root.waitingIn || root.waitingIn !== chat || !clip) return false
        root.written = { html: html || "", media: media || [] }
        root.held = { chat: chat, clip: clip }
        root.waitingIn = ""
        return true
    }
    // Back in `chat`: its held clip, for the box (null for none). One still
    // being stored waits to be sent from the box again (waitingIn); one that
    // couldn't be stored is there to send again or remove; one stored but
    // not sent is there to send.
    function arriving(chat) {
        if (!root.held || root.held.chat !== chat) return null
        const clip = root.held.clip
        root.held = null
        if (!clip.error && (clip.uploading || clip.rendering)) root.waitingIn = chat
        return clip
    }

    function failed(error) {
        root.held = { chat: root.held.chat, clip: Object.assign({}, root.held.clip, { uploading: false, rendering: false, error: error }) }
    }
    function sendHeld(r) {
        const h = root.held
        root.held = null
        const c = Object.assign({}, h.clip, { uploading: false, id: r.id, url: r.url })
        let d = null
        try { d = JSON.parse(root.chats.draftJson(h.chat) || "null") } catch (e) { d = null }
        const html = d ? (d.html || "") : root.written.html
        const media = d ? (d.media || []) : root.written.media
        const sent = root.chats.sendWithClipTo(h.chat, JSON.stringify({ id: c.id, url: c.url, duration: c.duration, width: c.width, height: c.height }), html, JSON.stringify(media))
        // (Its text went with it.)
        if (sent) root.chats.setDraft(h.chat, "")
        // (Refused: its draft untouched, the stored clip held for its box.)
        else root.held = { chat: h.chat, clip: c }
    }

    property Connections uploads: Connections {
        target: root.chats
        function onVideoClipUploaded(path, json) {
            if (!root.held || root.held.clip.path !== path) return
            const r = JSON.parse(json)
            if (r.error) root.failed(r.error)
            else root.sendHeld(r)
        }
    }
    property Connections renders: Connections {
        target: root.renderer
        function onClipRendered(json) {
            if (!root.held || !root.held.clip.rendering) return
            const r = JSON.parse(json)
            const c = root.held.clip
            const first = c.spec && c.spec.segments && c.spec.segments.length ? String(c.spec.segments[0].path) : ""
            if (r.source && first !== r.source) return
            if (r.error) { root.failed(r.error); return }
            // (The parts' recordings are no longer needed.)
            for (const sg of c.spec.segments) root.renderer.removeRecorderFile(sg.path)
            root.held = { chat: root.held.chat, clip: Object.assign({}, c, { rendering: false, path: r.path, duration: r.duration }) }
            // (Stored for its own chat.)
            root.chats.videoClipUpload(root.held.chat, r.path, c.thumb)
        }
    }
}
