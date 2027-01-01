// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A chat's Shared tab ▸ Upload ▸ Attach cloud files (TASK-1351): what's
// picked goes to the chat once it's read, each file once, the first one
// too. A real Conversation. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; userName: "Me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend; mockReturns: ({ sendChatWindowFiles: "" }) }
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

    readonly property string chat: "19:ost-shared@thread.v2"

    TestCase {
        name: "SharedTabCloudFiles"
        when: windowShown

        property var view: null

        function init() {
            for (const x of [backend, chatBackend, filesBackend]) x.mockCalls = []
            chatBackend.mockReturns = { sendChatWindowFiles: "" }
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: top.chat, chatName: "A", isGroup: true, messages: [] })
            verify(conv)
            conv.tab = "Shared"
            tryVerify(() => !!conv.sharedTabForTest())
            view = conv.sharedTabForTest()
        }
        function attach() {
            for (const l of [view.resources, view.children])
                for (let i = 0; i < l.length; i++) if (/^CloudAttach/.test(String(l[i]))) return l[i]
            return null
        }
        function file(name) { return { name: name, web_url: "https://example.sharepoint.com/Shared/" + name, kind: "docx" } }
        /// The file picked, as the cloud picker hands it over.
        function pick(...names) { attach().cloudPickerNow().attached(names.map(file)) }
        /// The read of `name` answered (`error`: it couldn't be read).
        function read(name, error) {
            const asked = filesBackend.mockCalls.filter(c => c[0] === "driveAction" && /:attach_prepare$/.test(c[1]) && JSON.parse(c[2]).name === name).pop()
            verify(asked, name + " is read")
            filesBackend.driveActionDone(asked[1], error ? "" : JSON.stringify({ file: { name: name, object_url: file(name).web_url }, thumbnail: "" }), error || "")
        }
        /// What went to the chat: each send's file names.
        function sent() {
            return chatBackend.mockCalls.filter(c => c[0] === "sendChatWindowFiles")
                .map(c => { compare(c[1], top.chat); return c[2].split("\n").map(l => JSON.parse(l.replace(/^cloud:/, "")).name) })
        }
        function toasts() { return backend.mockCalls.filter(c => c[0] === "showToast").map(c => c[1]) }

        function test_each_file_goes_once() {
            pick("one.docx")
            compare(sent(), [], "it's being read")
            read("one.docx")
            compare(sent(), [["one.docx"]])
            pick("two.docx")
            read("two.docx")
            compare(sent(), [["one.docx"], ["two.docx"]])
            compare([attach().pending.length, toasts().length], [0, 0])
        }
        // Two at once go together, when both are read.
        function test_two_go_together() {
            pick("one.docx", "two.docx")
            read("one.docx")
            compare(sent(), [])
            read("two.docx")
            compare(sent(), [["one.docx", "two.docx"]])
        }
        // One that can't be read is said; the other goes.
        function test_one_that_cant_be_read_is_said() {
            pick("one.docx", "two.docx")
            read("one.docx", "gone")
            compare(toasts(), ["Couldn't attach the file. Please try again."])
            read("two.docx")
            compare(sent(), [["two.docx"]])
        }
        // Not sent (said once): it stays picked, and goes with the next.
        function test_one_that_didnt_go_goes_with_the_next() {
            chatBackend.mockReturns = { sendChatWindowFiles: "Couldn't send" }
            pick("one.docx")
            read("one.docx")
            compare([sent().length, toasts()], [1, ["Couldn't send"]])
            chatBackend.mockReturns = { sendChatWindowFiles: "" }
            pick("two.docx")
            read("two.docx")
            compare(sent().slice(1), [["one.docx", "two.docx"]])
        }
    }
}
