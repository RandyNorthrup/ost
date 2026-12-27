// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Enter takes the one Up and Down marked, not whoever took its row when the
// list changed by itself (TASK-1272, part B): New chat's To line, whose
// interim list the service's answer replaces after the typing. Gone from the
// new list, the first Enter only marks the first; a second Enter takes it.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend {
        id: backend
        signedIn: true
        userMri: "8:orgid:me"
        mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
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

    function person(id, name) { return { id: id, name: name, mail: name.replace(/ /g, "") + "@x" } }

    TestCase {
        id: t
        name: "ListMarks"
        when: windowShown

        function init() { failOnWarning(/TypeError|ReferenceError|is not a function/) }

        function newChat() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/NewChat.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const f = createTemporaryObject(c, top, { width: 900, height: 700 })
            verify(f)
            // The directory's interim list while Teams' picker hasn't answered.
            f.people = [top.person("8:orgid:a", "OST Test A"), top.person("8:orgid:b", "OST Test B"), top.person("8:orgid:c", "OST Test C")]
            f.setFieldForTest("ost")
            tryVerify(() => f.suggesting)
            return f
        }

        // The answer for the same words comes after the arrows: B now
        // stands third. Enter adds B, not whoever took its row.
        function test_new_chat_enter_adds_the_one_marked() {
            const f = newChat()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(f.suggestions[f.highlight].name, "OST Test B")
            f.suggested = { query: "ost", items: [{ id: "8:orgid:x", name: "OST Test X" }, { id: "8:orgid:a", name: "OST Test A" }, { id: "8:orgid:b", name: "OST Test B" }] }
            compare(f.suggestions.length, 3)
            compare(f.highlight, 2, "the mark stays on B")
            keyClick(Qt.Key_Return)
            compare(f.picked.map(p => p.name), ["OST Test B"])
        }

        // B isn't in the answer: Enter adds nobody, it marks the first; a
        // second Enter adds that one.
        function test_new_chat_marked_one_gone_enter_marks_the_first() {
            const f = newChat()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            f.suggested = { query: "ost", items: [{ id: "8:orgid:x", name: "OST Test X" }, { id: "8:orgid:a", name: "OST Test A" }] }
            compare(f.highlight, -1)
            keyClick(Qt.Key_Return)
            compare(f.picked, [], "added somebody else than B")
            compare(f.highlight, 0)
            keyClick(Qt.Key_Return)
            compare(f.picked.map(p => p.name), ["OST Test X"])
        }
    }
}
