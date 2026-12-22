// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A card's quick message (QuickMessageSender.qml, TASK-0951): sent to that
// person only, whatever chat is open or opens next; a failed send comes back
// with its text. The fake chat backend switches synchronously, as
// ChatBackend::select_chat does. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root

    QtObject {
        id: chats
        property string currentChatId: ""
        property bool refuse: false
        // What went where: [target, text] for a quick send, ["open chat", id, text] for a send into the open chat.
        property var sent: []
        function oneOnOneChatId(oid) { return "19:me_" + oid + "@unq.gbl.spaces" }
        function openChatWith(oid, name) { if (!refuse) currentChatId = oneOnOneChatId(oid) }
        function select(id) { currentChatId = id }
        function sendQuickMessage(target, text) { sent = sent.concat([[target, text]]) }
        function sendMessage(text) { sent = sent.concat([["open chat", currentChatId, text]]) }
    }
    QtObject {
        id: calls
        signal callActionDone(string op, bool ok)
    }
    Ost.QuickMessageSender {
        id: sender
        chats: chats
        calls: calls
        property var gaveBack: []
        onFailed: (mri, name, text) => gaveBack = gaveBack.concat([[mri, text]])
    }

    TestCase {
        name: "QuickMessageSender"
        function init() { chats.currentChatId = ""; chats.refuse = false; chats.sent = []; sender.sending = null; sender.gaveBack = [] }

        function test_sent_to_that_person_and_their_chat_shown() {
            chats.select(chats.oneOnOneChatId("t1"))
            sender.send("8:orgid:t2", "OST Test 2", " hi ")
            compare(chats.sent, [["8:orgid:t2", "hi"]])
            compare(chats.currentChatId, chats.oneOnOneChatId("t2"))
        }
        // The case that sent to the wrong person: their chat isn't opened
        // (refused), and the user opens someone else's.
        function test_a_refused_open_never_sends_elsewhere() {
            chats.select(chats.oneOnOneChatId("t3"))
            chats.refuse = true
            sender.send("8:orgid:t2", "OST Test 2", "for test2 only")
            chats.refuse = false
            chats.select(chats.oneOnOneChatId("t1"))
            compare(chats.sent, [["8:orgid:t2", "for test2 only"]])
        }
        function test_switching_chats_after_sends_nothing_more() {
            sender.send("8:orgid:t2", "OST Test 2", "once")
            chats.select(chats.oneOnOneChatId("t1"))
            chats.select(chats.oneOnOneChatId("t2"))
            compare(chats.sent, [["8:orgid:t2", "once"]])
        }
        function test_a_failed_send_gives_the_text_back() {
            sender.send("8:orgid:t2", "OST Test 2", "keep me")
            calls.callActionDone("quick", false)
            compare(sender.gaveBack, [["8:orgid:t2", "keep me"]])
            compare(sender.sending, null)
        }
        function test_a_sent_message_gives_nothing_back() {
            sender.send("8:orgid:t2", "OST Test 2", "fine")
            calls.callActionDone("other", false)
            calls.callActionDone("quick", true)
            compare(sender.gaveBack, [])
        }
        function test_a_personal_contact_is_sent_by_person_without_an_open() {
            chats.select(chats.oneOnOneChatId("t1"))
            sender.send("8:live:friend", "Friend", "hello")
            compare(chats.sent, [["8:live:friend", "hello"]])
            compare(chats.currentChatId, chats.oneOnOneChatId("t1"))
        }
        function test_no_person_or_no_text_sends_nothing() {
            sender.send("", "", "x")
            sender.send("8:orgid:t2", "OST Test 2", "   ")
            compare(chats.sent, [])
        }
    }
}
