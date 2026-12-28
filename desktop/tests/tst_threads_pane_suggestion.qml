// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A bot-mention suggestion in a Threads channel ("Ask for changes";
// ThreadsPane.qml, TASK-0957): its text goes into the reply box of the
// thread it was pressed for, once that box is there, and into no other
// thread opened meanwhile. Offscreen (tools/ci/qml-tests.sh).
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

    // The channel's conversation, as far as the pane reads it.
    Item {
        id: convo
        property bool threadsLayout: true
        property string chatName: "General"
        property var messages: [{ id: "m1", text: "Release plan" }, { id: "m2", text: "Lunch?" }]
        function threadStarters(m) { return m }
        function stamp(s) { return s }
    }

    Component { id: paneC; Ost.ThreadsPane { width: 500; height: 700; host: convo; channelId: "19:channel@thread.tacv2" } }

    TestCase {
        name: "ThreadsPaneSuggestion"
        when: windowShown

        // The open thread's reply box, as text.
        function box(p) { return p.threadForTest().composeForTest().plainText() }
        // Longer than the pane waits between two looks at the box.
        function settle() { wait(500) }

        function test_the_text_goes_into_its_threads_box() {
            const p = createTemporaryObject(paneC, top)
            p.openThread("m1")
            p.applySuggestion({ text: "Please change it" })
            tryVerify(() => box(p).indexOf("Please change it") >= 0, 3000, "in the thread it was pressed for")
            settle()
            compare(box(p).split("Please change it").length, 2, "once: " + box(p))
        }
        function test_a_thread_opened_meanwhile_does_not_get_it() {
            const p = createTemporaryObject(paneC, top)
            p.openThread("m1")
            p.applySuggestion({ text: "Please change it" })
            p.openThread("m2")
            settle()
            verify(p.threadForTest().composeReady(), "the other thread's box is there")
            compare(box(p), "", "the other thread's box stays empty")
            // Back in its own thread: there it is.
            p.openThread("m1")
            tryVerify(() => box(p).indexOf("Please change it") >= 0, 3000, "in the thread it was pressed for")
        }
        // The same root id in another channel is another thread.
        function test_another_channels_thread_does_not_get_it() {
            const p = createTemporaryObject(paneC, top)
            p.openThread("m1")
            p.applySuggestion({ text: "Please change it" })
            p.channelId = "19:other@thread.tacv2"
            settle()
            verify(p.threadForTest().composeReady())
            compare(box(p), "")
        }
        // A second one asked for takes the first's place.
        function test_the_last_one_asked_for_goes_in() {
            const p = createTemporaryObject(paneC, top)
            p.openThread("m1")
            p.applySuggestion({ text: "The first" })
            p.openThread("m2")
            p.applySuggestion({ text: "The second" })
            tryVerify(() => box(p).indexOf("The second") >= 0, 3000)
            compare(box(p).indexOf("The first"), -1)
        }
    }
}
