// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A thread whose first message has no text (ThreadsPane.qml, TASK-1228):
// only a file, a forward without a note, a deleted one, a meeting's row,
// or one that isn't loaded (a link to an old reply). It can be answered as
// any other, and is called what Teams calls it. The messages are as
// api::messages' view_of makes them. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 500
    height: 700

    // What the pane and its thread's Conversation read: the theme from
    // Main.qml's context, the backends from the registry (stand-ins).
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ picture: "", regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    // The channel's own conversation, beside the pane as in Main.qml.
    Ost.Conversation { id: convo; visible: false; width: 400; height: 700; isChannel: true; channelLayout: "Conversational"; chatId: "19:channel@thread.tacv2"; chatName: "General" }

    Component { id: paneC; Ost.ThreadsPane { width: 500; height: 700; host: convo; channelId: convo.chatId } }

    TestCase {
        name: "ThreadsPaneNoText"
        when: windowShown

        function message(id, more) { return Object.assign({ id: id, kind: "message", text: "", html: "", sender: "Bea", sender_mri: "8:orgid:b", time: "2026-12-23T10:00:00Z", files: [] }, more) }
        function texts(item, out, seen) {
            if (!item || seen.has(item) || item.visible === false) return out
            seen.add(item)
            if (typeof item.text === "string" && item.text !== "") out.push(item.text)
            for (const c of (item.data || [])) texts(c, out, seen)
            if (item.contentItem) texts(item.contentItem, out, seen)
            return out
        }
        // The open thread can be answered: its reply box is there and takes text.
        function answerable(p) {
            const box = p.threadForTest().composeForTest()
            verify(p.threadForTest().visible, "the thread is open")
            verify(box.visible, "its reply box is there")
            verify(p.threadForTest().composeReady())
        }

        function init() { convo.messages = []; chatBackend.threadWindowsJson = "" }

        function test_the_reply_box_is_there_data() {
            return [
                { tag: "text", root: message("m1", { text: "Release plan\nwith details" }), title: "Release plan" },
                { tag: "a file only", root: message("m1", { files: [{ name: "Plan.docx" }] }), title: "Sent a file" },
                { tag: "a forward without a note", root: message("m1", { forward: { sender_name: "Cy", text: "The original", html: "The original" } }), title: "Forwarded a message" },
                { tag: "deleted", root: message("m1", { deleted: true, mine: true }), title: "Thread" },
                { tag: "a meeting's row", root: message("m1", { kind: "call", meeting_title: "Weekly" }), title: "Weekly" }
            ]
        }
        function test_the_reply_box_is_there(data) {
            convo.messages = [data.root]
            const p = createTemporaryObject(paneC, top)
            p.openThread("m1")
            answerable(p)
            compare(p.title, data.title)
        }
        // A link to an old reply: the channel's messages don't go back to
        // the thread's first one. The thread's own come a moment later.
        function test_a_first_message_that_is_not_loaded() {
            const p = createTemporaryObject(paneC, top)
            p.openThread("m1")
            answerable(p)
            compare(p.title, "Thread")
            const threads = {}
            threads[p.threadKey] = [message("m1", { text: "Release plan" }), message("m2", { root_id: "m1", text: "Looks good" })]
            chatBackend.threadWindowsJson = JSON.stringify(threads)
            compare(p.title, "Release plan")
            answerable(p)
        }
        // The list of threads and a reply also sent to the channel
        // ("Replied in thread: …") name it the same.
        function test_the_list_and_a_shared_reply_name_it() {
            convo.messages = [message("m1", { files: [{ name: "Plan.docx" }] }), message("m2", { root_id: "m1", text: "Thanks", shared_in_main: true }),
                              message("m4", { root_id: "m3", text: "Me too", shared_in_main: true })]
            compare(convo.threadStarters(convo.messages).filter(m => m.shared_in_main).map(m => m.thread_title), ["Sent a file", "Thread"])
            const p = createTemporaryObject(paneC, top)
            tryVerify(() => texts(p, [], new Set()).indexOf("Sent a file") >= 0, 2000, "the row says what it is: " + JSON.stringify(texts(p, [], new Set())))
        }
    }
}
