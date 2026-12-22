// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A profile or hover card's quick message (TASK-0951): sent to that person
// only (ChatBackend::send_quick_message: their 1:1 chat, made if there's
// none), whatever chat is open or opens next. Their chat is opened to show
// it, as before. A send that fails gives the text back (`failed`): the card
// shows it again with an error, never dropped, never sent elsewhere.
// (Before, when their chat wasn't the open one, the text waited in a
// window-wide value and was sent into whichever chat opened next: a refused
// or slow open sent it to someone else. Main.qml;
// desktop/tests/tst_quick_message_sender.qml.)
QtObject {
    id: root
    // chatBackend: sendQuickMessage(target, text), openChatWith(oid, name)
    required property var chats
    // callBackend: callActionDone(op, ok), "quick" for this send's answer
    required property var calls
    // The send waiting for its answer: {mri, name, text}.
    property var sending: null
    signal failed(string mri, string name, string text)

    function send(mri, name, text) {
        const t = String(text || "").trim()
        if (!mri || !t) return
        // (Shown in their chat, as the card did; the message itself goes by
        // person, so an open that's refused or slow can't redirect it.)
        if (String(mri).startsWith("8:orgid:")) root.chats.openChatWith(String(mri).slice(8), name)
        root.sending = { mri: mri, name: name, text: t }
        root.chats.sendQuickMessage(mri, t)
    }

    property Connections answers: Connections {
        target: root.calls
        function onCallActionDone(op, ok) {
            if (op !== "quick" || !root.sending) return
            const s = root.sending
            root.sending = null
            if (!ok) root.failed(s.mri, s.name, s.text)
        }
    }
}
