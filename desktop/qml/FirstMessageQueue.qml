// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A New chat form's messages for a chat (NewChat.message()'s, or the list a
// refused try kept), sent in order from that chat's compose box
// (`conversation`: Conversation.qml). The first goes at once unless one
// still waits for its clip there (adoptAndSend says no); the rest wait
// their turn, one at a time (Conversation.sendKept), only into the chat
// they were written for (they wait while another chat is open). One
// refused at Send (refused(), from Conversation's firstMessageRefused,
// which comes inside the send's own call) goes back to the form with the
// ones after it, once each (givenBack), or into the chat's box when no
// form wrote them (keepRefused).
// (Main.qml; desktop/tests/tst_first_message_queue.qml.)
Timer {
    id: root
    interval: 200; repeat: true
    triggeredOnStart: true
    /// The chat view whose box sends them: chatId, adoptAndSend(p),
    /// sendKept(p), keepRefused(m).
    property var conversation: null
    /// By chat: the messages still to go, in order.
    property var queues: Object.create(null)
    /// By chat: {people, topic} the messages were written to.
    property var from: Object.create(null)
    /// Refused ones, with those after them, for the New chat form.
    signal givenBack(var people, string topic, string json)
    /// Why a message was refused (a toast).
    signal refusedWhy(string why)

    function add(list, people, topic) {
        if (!list || !list.length) return
        const id = root.conversation.chatId
        const from = Object.assign(Object.create(null), root.from)
        from[id] = { people: people || [], topic: topic || "" }
        root.from = from
        // All in the queue, behind any still waiting for that chat; the
        // first goes at once, as the form's message always has (the chat's
        // box takes it), unless one waits for its clip there (adoptAndSend
        // says no).
        const first = !(root.queues[id] || []).length
        root.setQueue(id, (root.queues[id] || []).concat(list))
        if (first) root.next(id, p => root.conversation.adoptAndSend(p))
        root.restart()
    }
    function setQueue(id, q) {
        const all = Object.assign(Object.create(null), root.queues)
        if (q.length) all[id] = q; else delete all[id]
        root.queues = all
    }
    /// The chat's next message out of its queue before `send` (a refusal
    /// inside it finds only those after it), back in front if it didn't go.
    function next(id, send) {
        const q = root.queues[id] || []
        if (!q.length) return
        const p = q[0]
        root.setQueue(id, q.slice(1))
        if (!send(p)) root.setQueue(id, [p].concat(root.queues[id] || []))
    }
    onTriggered: {
        root.next(root.conversation.chatId, p => root.conversation.sendKept(p))
        if (Object.keys(root.queues).length === 0) root.stop()
    }
    /// `message` refused at Send (`why`): it and the chat's waiting ones
    /// back where they were written; the chat's draft stays.
    function refused(message, why) {
        const id = root.conversation.chatId
        // (Taken out of the queue before its send: only those after it.)
        const rest = root.queues[id] || []
        root.setQueue(id, [])
        const from = root.from[id] || { people: [], topic: "" }
        if (why) root.refusedWhy(why)
        if (from.people.length) root.givenBack(from.people, from.topic, JSON.stringify([message].concat(rest)))
        // (No form to give them back to: in the chat's box, to send again.)
        else [message].concat(rest).reverse().forEach(m => root.conversation.keepRefused(m))
    }
}
