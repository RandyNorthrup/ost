// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Messages you pressed Send on that hadn't gone when OST closed (TASK-1083):
// a New chat form's first messages waiting for their chat or its box, and a
// first message waiting for its clip. What waits now (`live`, Main gathers
// it from its queues) is kept in the account's held file on every change,
// not only at quit, so a crash keeps it too (ChatBackend held_json /
// set_held). After a restart those come back here as `restored`: never sent
// by themselves. One for a chat goes into that chat's box when its box is
// empty and the chat has no draft of its own, and goes only when you press
// Send (Conversation.qml), then the next. One for a chat not made yet is
// shown in the New chat form with its people and topic (`givenBack`): once
// at start, then each time you open New chat; it stays in the file until
// its message goes (handed to this run's queue under its own id, `setLive`)
// or you delete it there (`remove`). No chat is made by itself.
//
// An item: {id (a client message id, which its message takes when it goes:
// the outbox then has it, and it's never held again), account (userMri),
// writtenMs (when it was first kept), chat ("" for a chat not made yet),
// people, topic, message (a NewChat.message() object: text, html, media,
// importance, files, cloud, clip, heldId, heldBy; a clip's held message also
// richExport, quote, scheduleAt; from a box also reshared: which files' older
// one goes instead), inBox (in its chat's box now, or waiting there for its
// clip: its text is that chat's draft as you type, `draftText`), posting
// (sent from the box, its files or pictures still going up: goesUp)}.
QtObject {
    id: root
    // chatBackend: currentChatId, heldJson(), setHeld(json), newHeldId(),
    // heldFilesSent(id), heldFilesBack(id, place)
    required property var chats
    // backend: signedIn, userMri
    required property var account
    // What waits in this run, as items (Main's heldLive()).
    property var live: []
    // Held after a restart, in the order written.
    property var restored: []
    // The account the file was read for ("" none): nothing is written
    // before (it would write over the file with this run's queues only),
    // and nothing of it is shown or written under another account.
    property string loadedFor: ""
    readonly property bool loaded: root.loadedFor !== "" && root.loadedFor === root.mine()
    // When each item was first kept (by id): a save doesn't move it.
    property var firstKept: Object.create(null)

    // The ids put in their box in this run: back in their chat, the box has
    // their files and clip as you left them (Conversation.putHeldInBox).
    property var placed: Object.create(null)
    // What a box couldn't show of an item, by its id ({files, cloud, clip}:
    // a file not there now, files in a chat that doesn't take them): it
    // stays the item's when the box's own change (keepHeldAttachments).
    property var unshown: Object.create(null)
    // The ids the file had when it was read, each with its local files:
    // held since OST closed. (One of this run's is among `restored` only
    // while its files go up, or shown as not sent in the New chat form.)
    property var sinceStart: Object.create(null)

    // A new item's id.
    function newId() { return String(root.chats.newHeldId() || "") }
    // `json` (a first message, NewChat.message(), or a JSON list of them; ""
    // for none) with its id and the account that wrote it on each: it waits,
    // goes and is held under that id, and for that account only.
    function withIds(json) {
        let m = null
        try { m = JSON.parse(json || "null") } catch (e) { m = null }
        if (!m) return json || ""
        const one = x => Object.assign({}, x, { heldId: x.heldId || root.newId(), heldBy: x.heldBy || root.mine() })
        return JSON.stringify(Array.isArray(m) ? m.map(one) : one(m))
    }
    // First messages by chat (`queues`, Main's) without another account's:
    // they're not this one's to send.
    function ownQueues(queues) {
        const out = {}
        for (const chat in queues) {
            const q = queues[chat].filter(m => !m.heldBy || m.heldBy === root.mine())
            if (q.length) out[chat] = q
        }
        return out
    }
    function mine() { return String(root.account.userMri || "") }

    // Signed in (or another account in this window): this account's held
    // messages, read once. Another account's items (none should be there:
    // the file goes with the state files) are left out, and so is one that
    // waits in this run (`waiting`, as `live`): signed in again after the
    // sign-in expired, the file has it, and it goes by itself still.
    function load(waiting) {
        if (!root.account.signedIn || !root.mine()) return
        if (root.loadedFor === root.mine()) return
        if (root.loadedFor) root.forget()
        if (waiting) root.live = waiting
        const ids = root.live.map(i => i.id)
        let all = []
        try { all = JSON.parse(root.chats.heldJson() || "[]") } catch (e) { all = [] }
        // (One whose files were being posted when OST closed: held, in its
        // box, never sent by itself.)
        root.restored = all.filter(i => i && i.id && ids.indexOf(i.id) < 0 && (!i.account || i.account === root.mine()))
            .map(i => i.posting ? Object.assign({}, i, { posting: false, inBox: true }) : i)
        const kept = Object.create(null)
        const since = Object.create(null)
        for (const i of root.restored) { kept[i.id] = i.writtenMs || Date.now(); since[i.id] = (i.message || {}).files || [] }
        root.firstKept = kept
        root.sinceStart = since
        root.loadedFor = root.mine()
        // (Sent before the read finished: written now, with what's held.)
        if (root.live.length) root.save()
        // Once at start: the first for a chat not made yet, in its form.
        root.giveBackNext()
    }
    // Signed out, or another account: nothing is kept in memory (the file
    // went with the account's state files) and nothing is written until the
    // next read.
    function forget() {
        root.loadedFor = ""
        root.restored = []
        root.live = []
        root.firstKept = Object.create(null)
        root.placed = Object.create(null)
        root.unshown = Object.create(null)
        root.sinceStart = Object.create(null)
    }
    function stamped(i) {
        if (!root.firstKept[i.id]) root.firstKept[i.id] = i.writtenMs || Date.now()
        return Object.assign({}, i, { writtenMs: root.firstKept[i.id] })
    }
    function save() {
        if (!root.loaded) return
        const me = root.mine()
        // (One id once: a held one handed back to the form while this run's
        // copy is still listed is written once.)
        const seen = Object.create(null)
        const items = root.restored.concat(root.live).filter(i => (!i.account || i.account === me) && !seen[i.id] && (seen[i.id] = true))
        root.chats.setHeld(JSON.stringify(items.map(i => root.stamped(i))))
    }
    // This run's waiting messages changed (Main). A held one handed to this
    // run's queue (its message under its own id) is let go in the same
    // write. Not while OST quits: the quit lets go of the clips' held
    // messages (FirstMessageClip.discardAll) that the file keeps for the
    // next start.
    function setLive(items) {
        if (root.quitting) return
        root.live = items || []
        const ids = root.live.map(i => i.id)
        if (root.restored.some(i => ids.indexOf(i.id) >= 0))
            root.restored = root.restored.filter(i => ids.indexOf(i.id) < 0)
        root.save()
    }
    // One of this run's (`i`, as in `live`) was saved as its chat's draft:
    // written at once, also while OST quits, so the file names the draft
    // that is its own. False when it isn't among them (yet).
    function liveSaved(i) {
        if (!root.live.some(x => x.id === i.id)) return false
        root.live = root.live.map(x => x.id === i.id ? i : x)
        root.save()
        return true
    }
    property bool quitting: false
    property Connections quit: Connections {
        target: Qt.application
        function onAboutToQuit() { root.quitting = true }
    }

    // `chat`'s held messages, in order (this account's only).
    function forChat(chat) { return chat && root.loaded ? root.restored.filter(i => i.chat === chat) : [] }
    // (Without those on their way: the line over the box says "wasn't sent".)
    function count(chat) { return root.forChat(chat).filter(i => !i.posting).length }
    function item(id) { return root.loaded ? (root.restored.find(i => i.id === id) || null) : null }
    function update(id, change) {
        if (!root.item(id)) return
        root.restored = root.restored.map(i => i.id === id ? Object.assign({}, i, change) : i)
        root.save()
    }
    // Sent from `chat`'s box as `message`, its files or pictures still
    // going up: held, as it went, until they're posted or the outbox has it
    // (`files`, below). Also one that waited in this run only (its chat is
    // made now, so it's no longer among `live`), and one written for a chat
    // not made yet that went into a chat you had.
    function goesUp(id, chat, message) {
        if (!id || !root.loaded) return
        const old = root.item(id)
        const now = Object.assign({ id: id, account: root.mine() }, old || {}, { chat: chat, message: message, inBox: false, posting: true })
        delete now.draftText
        delete root.unshown[id]
        root.restored = old ? root.restored.map(i => i.id === id ? now : i) : root.restored.concat([now])
        root.save()
    }
    // Its message went (the outbox has it under its id, or its files were
    // posted), or you took it out of the box or deleted it.
    function remove(id) {
        if (!root.item(id)) return
        root.restored = root.restored.filter(i => i.id !== id)
        root.save()
    }

    // An item for a chat not made yet, shown in the New chat form (at start,
    // and when you open an empty New chat: `offerTo`): it stays held until
    // its message goes or you delete it. Its message carries its id
    // (heldId), which its chat's first message then goes under. `held`: it
    // wasn't sent before OST closed (else Teams refused it, or it failed).
    signal givenBack(var people, string topic, string message, bool held)
    function giveBackNext() {
        const i = root.loaded ? root.restored.find(x => !x.chat) : null
        if (!i) return false
        const m = Object.assign({}, i.message || {}, { heldId: i.id, heldBy: root.mine() })
        root.givenBack(i.people || [], i.topic || "", JSON.stringify(m), !i.refused)
        return true
    }
    // New chat opened (`form`, NewChat): a held one only into an empty form.
    function offerTo(form) {
        return !!form && form.isEmpty() && root.giveBackNext()
    }
    // A New chat form's messages given back as not sent (`message`: one
    // NewChat.message() or a JSON list; refused by Teams or failed): held,
    // whatever came before, in one write, each under its id (one sent for
    // the first time gets one now: Send was pressed and it didn't go).
    // The same JSON with their ids, for the form.
    function holdGivenBack(people, topic, message) {
        const kept = root.withIds(message)
        const m = kept ? JSON.parse(kept) : []
        const list = (Array.isArray(m) ? m : [m]).filter(x => x.heldBy === root.mine())
        if (root.loaded && list.length) {
            const ids = list.map(x => x.heldId)
            const items = list.map(x => ({ id: x.heldId, account: x.heldBy, chat: "", people: people || [], topic: topic || "", refused: true, message: x }))
            root.restored = root.restored.filter(i => ids.indexOf(i.id) < 0).concat(items)
            root.save()
        }
        return kept
    }

    // A held message's files were posted: let go. They couldn't be: back in
    // the open chat's box (`place` "box": Conversation takes it up there),
    // or in its chat's kept draft or a chat window's box: that draft's now,
    // as any message that didn't go, and so is one of this run's in the
    // box. Nowhere (""): held as before.
    property Connections files: Connections {
        target: root.chats
        function onHeldFilesSent(id) { root.remove(id) }
        function onHeldFilesBack(id, place) {
            const i = root.item(id)
            if (!i) return
            if (!place) root.update(id, { posting: false, inBox: false })
            else if (place === "box" && i.chat === root.chats.currentChatId && root.sinceStart[id]) root.update(id, { posting: false, inBox: true })
            else root.remove(id)
        }
    }
}
