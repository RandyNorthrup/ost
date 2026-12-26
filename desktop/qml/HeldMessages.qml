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
// importance, files, cloud, clip, heldId; a clip's held message also
// richExport, quote, scheduleAt), inBox (in its chat's box now: its text is
// that chat's draft as you type)}.
QtObject {
    id: root
    // chatBackend: heldJson(), setHeld(json), newHeldId(), heldFilesSent(id)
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
    property var firstKept: ({})

    // A new item's id.
    function newId() { return String(root.chats.newHeldId() || "") }
    function mine() { return String(root.account.userMri || "") }

    // Signed in (or another account in this window): this account's held
    // messages, read once. Another account's items (none should be there:
    // the file goes with the state files) are left out.
    function load() {
        if (!root.account.signedIn || !root.mine()) return
        if (root.loadedFor === root.mine()) return
        if (root.loadedFor) root.forget()
        let all = []
        try { all = JSON.parse(root.chats.heldJson() || "[]") } catch (e) { all = [] }
        // (One whose files were being posted when OST closed: held, in its
        // box, never sent by itself.)
        root.restored = all.filter(i => i && i.id && (!i.account || i.account === root.mine()))
            .map(i => i.posting ? Object.assign({}, i, { posting: false, inBox: true }) : i)
        const kept = {}
        for (const i of root.restored) kept[i.id] = i.writtenMs || Date.now()
        root.firstKept = kept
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
        root.firstKept = ({})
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
        const seen = {}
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
    property bool quitting: false
    property Connections quit: Connections {
        target: Qt.application
        function onAboutToQuit() { root.quitting = true }
    }

    // `chat`'s held messages, in order (this account's only).
    function forChat(chat) { return chat && root.loaded ? root.restored.filter(i => i.chat === chat) : [] }
    function count(chat) { return root.forChat(chat).length }
    function item(id) { return root.loaded ? (root.restored.find(i => i.id === id) || null) : null }
    function update(id, change) {
        if (!root.item(id)) return
        root.restored = root.restored.map(i => i.id === id ? Object.assign({}, i, change) : i)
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
        const m = Object.assign({}, i.message || {}, { heldId: i.id })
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
        let list = []
        try { const m = JSON.parse(message || "[]"); list = Array.isArray(m) ? m : [m] } catch (e) { list = [] }
        list = list.map(m => Object.assign({}, m, { heldId: m.heldId || root.newId() }))
        if (root.loaded) {
            const ids = list.map(m => m.heldId)
            const items = list.map(m => ({ id: m.heldId, account: root.mine(), chat: "", people: people || [], topic: topic || "", refused: true, message: m }))
            root.restored = root.restored.filter(i => ids.indexOf(i.id) < 0).concat(items)
            root.save()
        }
        return JSON.stringify(list.length === 1 ? list[0] : list)
    }

    property Connections files: Connections {
        target: root.chats
        function onHeldFilesSent(id) { root.remove(id) }
    }
}
