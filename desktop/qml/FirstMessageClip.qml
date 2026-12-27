// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "html_text.mjs" as HtmlText

// A new chat's first message with a recorded clip (TASK-0953): it waits in
// its chat's compose box until the clip is stored, then goes from that box.
// Leave that chat meanwhile and the message is held for it, as its box held
// it when you left (clip, text, pictures, quote, delivery option and
// schedule; the box lets go of the clip). Each chat's is its own: several
// can wait at once, and each goes to its own chat whichever is stored first.
// Stored, exactly that message is sent into its chat by
// ChatBackend::send_with_clip_to; nothing is read from the draft. Its chat's
// draft (this message, saved when you left) is cleared then only if it's
// still that one: a draft that came from another device meanwhile stays,
// and isn't sent. Back in its chat before then, the held message is back in
// the box (ahead of a newer draft from another device) and goes from there.
// If the send is refused, as its box's Send would refuse it (a schedule in
// the past, too large), or the clip can't be stored, it stays held and is
// back in the box when you return. The chat you moved to is never sent to
// and its draft never touched. It's the account's that held it: signed out,
// or signed in as another account, it isn't stored or sent, and another
// account opening that chat doesn't get it. (Before, the clip was sent when
// stored from whichever chat's box was open: that chat's own unsent draft
// went with someone else's clip. Conversation.qml; tst_first_message_clip.qml.)
QtObject {
    id: root
    // chatBackend: videoClipUpload(chat, path, thumb), sendWithClipTo(chat,
    // clipJson, html, mediaJson, optionsJson), sendNextAs(chat, id), keepDraftOptions(chat,
    // optionsJson), draftJson(chat), setDraft(chat, text),
    // videoClipUploaded(path, json), chatLeft(chat)
    required property var chats
    // backend: clipRendered(json), renderClip(specJson),
    // removeRecorderFile(path), signedIn, userMri (the account a message is
    // held for)
    required property var renderer
    // The chat whose first message waits in its box for the clip ("" none).
    property string waitingIn: ""
    // Messages held for their chats while you're elsewhere, by chat id:
    // {send (a first message, sent once its clip is stored), clip, html,
    // media, quote, importance, scheduleAt, draft (its chat's draft as saved
    // when you left, draftJson's form), account (userMri), heldId (a first
    // message's id in the held file, which its message takes when it goes:
    // TASK-1083), inFile (held since OST closed: the held file names its
    // clip still)}.
    property var held: ({})

    // A first message with a clip waits in `chat`'s box.
    function started(chat) { root.waitingIn = chat || "" }
    // Nothing waits any more (the clip was removed from the box).
    function cancel() { root.waitingIn = "" }
    // The box's clip was stored in `chat`: true when it's the first
    // message's, to send from the box now.
    function storedIn(chat) {
        if (!root.waitingIn || root.waitingIn !== chat) return false
        root.waitingIn = ""
        return true
    }
    function heldFor(chat) { return root.held[chat] || null }
    // Messages for a chat whose box holds something else of yours (New
    // chat's form into an existing chat with a kept draft, TASK-1071): held
    // beside the box, each under a key of its own, so the box, its clip and
    // its draft are never touched, and sent once their clip is stored. One
    // that can't go (`back`: its clip wasn't stored, or its send was
    // refused) waits for its chat's box (`apartBack`, takeApart). {apart,
    // text, back, ...} as held's.
    readonly property string apartMark: ";apart="
    property int apartSeq: 0
    signal apartBack(string chat)
    function chatOfKey(key) { return String(key).split(root.apartMark)[0] }
    function apartKeys(chat) { return Object.keys(root.held).filter(k => root.held[k].apart && root.chatOfKey(k) === chat) }
    // `m` ({clip, text, html, media, importance}) held apart for `chat`.
    function holdApart(chat, m, clip, back) {
        root.apartSeq += 1
        const key = chat + root.apartMark + root.apartSeq
        root.hold(key, { send: !back, apart: true, back: back, clip: clip, text: m.text, html: m.html, richExport: true, media: m.media,
                         quote: null, importance: m.importance, scheduleAt: 0, account: String(root.renderer.userMri || "") })
        return key
    }
    function sendApart(chat, m) {
        const c = Object.assign({}, m.clip, { uploading: true, id: "", url: "", rendering: !!m.clip.spec && !m.clip.path })
        const key = root.holdApart(chat, m, c, false)
        if (c.rendering) root.renderer.renderClip(JSON.stringify(c.spec))
        else root.chats.videoClipUpload(root.storedFor(key), c.path, c.thumb)
    }
    // One for `chat`'s box, not sent by itself.
    function keepApart(chat, m) { root.holdApart(chat, m, m.clip, true) }
    // `chat`'s first message apart that couldn't go, for its box, or null.
    function takeApart(chat) {
        const key = root.apartKeys(chat).find(k => root.held[k].back)
        if (!key) return null
        const m = root.held[key]
        root.hold(key, null)
        if (String(root.renderer.userMri || "") !== m.account) { root.removeRecordings(m.clip); return null }
        return m
    }
    function isBack(key) {
        root.hold(key, Object.assign({}, root.heldFor(key), { back: true, send: false }))
        root.apartBack(root.chatOfKey(key))
    }
    // (OST quits before it went: its text ahead of its chat's draft, as in
    // its box, for the next start.)
    function intoDraft(key) {
        const m = root.held[key], chat = root.chatOfKey(key)
        if (!m.text.trim() || !root.signedInAs(m.account)) return
        const kept = root.chats.draftJson(chat)
        const d = kept ? JSON.parse(kept) : {}
        // (A draft from another device has its formatting and pictures in
        // editHtml and editMedia; a message that couldn't go is a whole
        // document of Qt's, of which the body goes in. As returned_draft
        // joins them, backend_chat.rs.)
        const roamed = !!d.editHtml
        const rich = roamed ? d.editHtml : String(d.html || "").replace(/^[\s\S]*?<body[^>]*>/i, "").replace(/<\/body>[\s\S]*$/i, "")
        const own = rich || (d.text ? "<p>" + HtmlText.escape(d.text).replace(/\n/g, "<br>") + "</p>" : "")
        root.chats.saveDraft(chat, [m.text, d.text].filter(t => !!t).join("\n"), m.html + own, JSON.stringify(m.media.concat((roamed ? d.editMedia : d.media) || [])))
    }
    // The account now: true when it's `account`, signed in.
    function signedInAs(account) { return !!root.renderer.signedIn && String(root.renderer.userMri || "") === account }
    function hold(chat, message) {
        const h = Object.assign({}, root.held)
        if (message) h[chat] = message
        else delete h[chat]
        root.held = h
    }
    // Leaving `chat` (its draft just saved) with `box` (a ComposeBox:
    // videoClip, formattedText(), mediaInUse(), importance, scheduleAt) and
    // its `quote`: true when its box's clip is held for it (the box lets go
    // of the clip). Any clip in the box stays its chat's, never the next
    // chat's box: one back there after its send was refused or its upload
    // failed, too. Only a first message waiting for its clip (`send`) goes
    // by itself once stored; any other is back in its box when you return.
    function leaving(chat, box, quote, heldId, inFile) {
        const clip = box.videoClip
        if (!chat || !clip) return false
        const send = root.waitingIn === chat
        // (Its quote, delivery option and schedule in its chat's draft too,
        // before the draft is noted: after a restart they come back with
        // its text, TASK-0978.)
        if (quote || box.importance || box.scheduleAt > 0)
            root.chats.keepDraftOptions(chat, JSON.stringify({ quote: quote || null, importance: box.importance || "", scheduleAt: box.scheduleAt > 0 ? box.scheduleAt : 0 }))
        root.hold(chat, {
            send: send,
            // (RichText's export, as the box sends it: TASK-1020.)
            clip: clip, html: box.formattedText(), richExport: true, media: box.mediaInUse(),
            quote: quote || null, importance: box.importance || "", scheduleAt: box.scheduleAt || 0,
            draft: root.chats.draftJson(chat) || "", account: String(root.renderer.userMri || ""),
            heldId: send ? (heldId || "") : "", inFile: !!inFile
        })
        if (send) root.waitingIn = ""
        return true
    }
    // Back in `chat`: its held message for the box (null for none), with
    // `draftKept` when its chat's draft is still the one saved when you left
    // (the box loaded this same message: put it in its place), else a newer
    // one from another device is in the box (put it ahead of that). A clip
    // still being stored waits to be sent from the box again (waitingIn).
    function arriving(chat) {
        const m = root.heldFor(chat)
        if (!m) return null
        root.hold(chat, null)
        // (Another account's: never in this one's box; its recordings go.)
        if (String(root.renderer.userMri || "") !== m.account) { root.removeRecordings(m.clip); return null }
        const c = m.clip
        if (m.send && !c.error && (c.uploading || c.rendering)) root.waitingIn = chat
        return Object.assign({}, m, { draftKept: (root.chats.draftJson(chat) || "") === m.draft })
    }
    // A held message back in its box (`m`, from arriving): whether the box
    // waits for its clip (ClipBoxes.clipWaitingFor), so the clip's render
    // or upload, no longer held, finishes in the box: while it's still
    // rendering or uploading, sent by itself or not, whichever box last
    // recorded.
    function boxWaits(m) { return !!m && !!m.clip && !m.clip.error && (!!m.clip.uploading || !!m.clip.rendering) }

    // A clip's own files (its recording, or an edited clip's parts; its
    // picture).
    function removeRecordings(c) {
        if (!c) return
        if (c.path) root.renderer.removeRecorderFile(c.path)
        if (c.spec && c.spec.segments) for (const sg of c.spec.segments) root.renderer.removeRecorderFile(sg.path)
        if (c.thumb) root.renderer.removeRecorderFile(c.thumb)
    }
    // `chat`'s held message gone, with its recordings (its chat left,
    // another account's, OST quitting).
    function drop(chat) {
        const m = root.heldFor(chat)
        if (!m) return
        root.hold(chat, null)
        root.removeRecordings(m.clip)
    }
    // OST quits (its box's text already saved as its draft): the held
    // clips' recordings go, except a first message's you pressed Send on
    // (its recording stays for the next start: TASK-0973; it's in the held
    // file, TASK-1083) and one the held file names since the last start;
    // their text stays in their chats' drafts.
    function discardAll() {
        for (const chat in root.held) if (root.held[chat].apart) root.intoDraft(chat)
        for (const chat in root.held) if (!root.held[chat].send && !root.held[chat].inFile) root.removeRecordings(root.held[chat].clip)
        root.held = ({})
        root.waitingIn = ""
    }
    // A clip recorded for `chat` finished after you'd moved to another
    // chat (a toast opens one over the recorder): it's that chat's, held
    // for its box there and stored for it, never in this chat's box
    // (in place of one held there already, as the box's would be).
    function holdRecorded(chat, clip) {
        if (!chat || !clip) return
        const c = Object.assign({}, clip, { uploading: true, id: "", url: "", rendering: !!clip.spec })
        const m = root.heldFor(chat)
        if (m) root.removeRecordings(m.clip)
        root.hold(chat, m ? Object.assign({}, m, { clip: c })
                          : { send: false, clipOnly: true, clip: c, account: String(root.renderer.userMri || "") })
        if (c.rendering) root.renderer.renderClip(JSON.stringify(c.spec))
        else root.chats.videoClipUpload(root.storedFor(chat), c.path, c.thumb)
    }
    // What a held clip is stored for: its chat, or for a thread's message
    // (held as "<channel>;messageid=<post>", as its draft) the channel, as
    // ClipBoxes stores a thread pane's (clipChat): its AMS read permission
    // is the conversation's, never the reply chain's.
    function storedFor(chat) { return root.chatOfKey(chat).split(";messageid=")[0] }

    function failed(chat, error) {
        const m = root.heldFor(chat)
        root.hold(chat, Object.assign({}, m, { clip: Object.assign({}, m.clip, { uploading: false, rendering: false, error: error }) }))
        if (m.apart) root.isBack(chat)
    }
    function sendHeld(chat, r) {
        const m = root.heldFor(chat)
        const c = Object.assign({}, m.clip, { uploading: false, id: r.id, url: r.url })
        const options = { quote: m.quote, importance: m.importance, scheduleAt: m.scheduleAt }
        // (Only as the account that held it; under its held id, so it's
        // held no more once the outbox has it: TASK-1083.)
        if (m.heldId) root.chats.sendNextAs(root.chatOfKey(chat), m.heldId)
        const sent = root.signedInAs(m.account) && root.chats.sendWithClipTo(root.chatOfKey(chat), JSON.stringify({ id: c.id, url: c.url, duration: c.duration, width: c.width, height: c.height, path: c.path || "", thumb: c.thumb || "" }), m.html, JSON.stringify(m.media), JSON.stringify(options))
        if (m.heldId) root.chats.sendNextAs(root.chatOfKey(chat), "")
        // (Refused: held, its clip stored, for its box.)
        if (!sent) { root.hold(chat, Object.assign({}, m, { clip: c })); if (m.apart) root.isBack(chat); return }
        root.hold(chat, null)
        // (This message's own draft goes; a newer one from elsewhere stays.
        // One held apart has none: its key is no chat's.)
        if ((root.chats.draftJson(chat) || "") === m.draft) root.chats.setDraft(chat, "")
    }
    // The chat whose held clip is `test(clip)`'s ("" none).
    function chatOf(test) {
        for (const chat in root.held)
            if (test(root.held[chat].clip)) return chat
        return ""
    }

    property Connections uploads: Connections {
        target: root.chats
        // (Left: what waited to go there goes with it, never elsewhere.)
        function onChatLeft(chat) {
            root.drop(chat)
            for (const k of root.apartKeys(chat)) root.drop(k)
            if (root.waitingIn === chat) root.waitingIn = ""
        }
        function onVideoClipUploaded(path, json) {
            const chat = root.chatOf(c => !c.rendering && c.path === path)
            if (!chat) return
            const r = JSON.parse(json)
            if (r.error) root.failed(chat, r.error)
            else if (root.heldFor(chat).send) root.sendHeld(chat, r)
            // (Not one to send by itself: stored, for its box.)
            else root.hold(chat, Object.assign({}, root.heldFor(chat), { clip: Object.assign({}, root.heldFor(chat).clip, { uploading: false, id: r.id, url: r.url }) }))
        }
    }
    property Connections renders: Connections {
        target: root.renderer
        function onClipRendered(json) {
            const r = JSON.parse(json)
            const first = c => c.spec && c.spec.segments && c.spec.segments.length ? String(c.spec.segments[0].path) : ""
            const chat = root.chatOf(c => c.rendering && (!r.source || first(c) === r.source))
            if (!chat) return
            const c = root.heldFor(chat).clip
            if (r.error) { root.failed(chat, r.error); return }
            // (Stored only by the account that held it.)
            if (!root.signedInAs(root.heldFor(chat).account)) { root.failed(chat, "signed out"); return }
            // (The parts' recordings are no longer needed.)
            for (const sg of c.spec.segments) root.renderer.removeRecorderFile(sg.path)
            root.hold(chat, Object.assign({}, root.heldFor(chat), { clip: Object.assign({}, c, { rendering: false, path: r.path, duration: r.duration }) }))
            // (Stored for its own chat.)
            root.chats.videoClipUpload(root.storedFor(chat), r.path, c.thumb)
        }
    }
}
