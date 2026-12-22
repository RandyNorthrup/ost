// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A new chat's first message (its text, files and clip; NewChat.message()),
// waiting while the chat is made (TASK-0952): bound to what was asked
// (a Teams free person's mri for start_external_chat, the oids for
// create_group_chat) and sent only on ChatBackend's new_chat_answered for
// it, into the chat it made. A refused or failed chat gives it back
// (`givenBack`: the New chat form shows it again), never kept for a later
// chat. (Before, one window-wide value, newGroupMessage, was sent into
// whichever new chat was made next, and kept after a failure: a later Teams
// free chat with someone else got it. Main.qml;
// desktop/tests/tst_new_chat_first_messages.qml.)
QtObject {
    id: root
    // chatBackend: currentChatId, newChatAnswered(asked, id, outcome)
    required property var chats
    // What waits: [{asked, people, topic, message}], one per request, in
    // the order asked (the backend answers each request once).
    property var waiting: []
    // Send `message` (NewChat.message()'s JSON) in the open chat, the one made for it.
    signal send(string message)
    // No chat for `people` (and `topic`): `refused` by Teams, or it failed.
    signal givenBack(var people, string topic, string message, bool refused)

    // A chat asked for as `asked` (the mri or oids given to the backend),
    // with `message` to send in it once made.
    function ask(asked, people, topic, message) {
        if (!asked) return
        root.waiting = root.waiting.concat([{ asked: asked, people: people || [], topic: topic || "", message: message || "" }])
    }

    property Connections answers: Connections {
        target: root.chats
        function onNewChatAnswered(asked, id, outcome) {
            const w = root.waiting.find(x => x.asked === asked)
            if (!w) return
            root.waiting = root.waiting.filter(x => x !== w)
            if (outcome === "made" && id && root.chats.currentChatId === id) { if (w.message) root.send(w.message); return }
            root.givenBack(w.people, w.topic, w.message, outcome === "refused")
        }
    }
}
