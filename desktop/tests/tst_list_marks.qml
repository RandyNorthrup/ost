// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Enter takes the one Up and Down marked, not whoever took its row when the
// list changed by itself (TASK-1272, part B): New chat's To line, whose
// interim list the service's answer replaces after the typing; the message
// box's @mention picker, where the directory answers after the typing; the
// meeting options' people picker, whose invitees the options reload. Gone
// from the new list, the first Enter only marks the first; a second Enter
// takes it.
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
        // (Who the meeting options' picker added.)
        property var added: []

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

        function composeBox() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ComposeBox.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const b = createTemporaryObject(c, top, { width: 640, y: 400 })
            verify(b)
            chatBackend.peopleJson = ""
            b.focusEditor()
            for (const ch of "hi @os") keyClick(ch)
            return b
        }
        // (A mention's words are joined by no-break spaces.)
        function said(b) { return b.plainText().replace(/\u00a0/g, " ") }
        function directory(names) {
            chatBackend.peopleJson = JSON.stringify(names.map(n => ({ id: "id-" + n, name: "OST Test " + n, mail: n + "@x" })))
        }

        // The directory's answer comes after the arrows and puts Z first:
        // Enter mentions B, not whoever took its row.
        function test_mention_enter_inserts_the_one_marked() {
            const b = composeBox()
            directory(["A", "B"])
            const picker = b.mentionPickerForTest()
            tryVerify(() => picker.opened)
            keyClick(Qt.Key_Down)
            compare(picker.people[picker.current].name, "OST Test B")
            directory(["Z", "A", "B"])
            compare(picker.current, 2, "the mark stays on B")
            keyClick(Qt.Key_Return)
            verify(said(b).indexOf("OST Test B") >= 0, said(b))
            verify(said(b).indexOf("OST Test A") < 0, said(b))
        }

        // B isn't in the answer: Enter mentions nobody, it marks the first;
        // a second Enter mentions that one.
        function test_mention_marked_one_gone_enter_marks_the_first() {
            const b = composeBox()
            directory(["A", "B"])
            const picker = b.mentionPickerForTest()
            tryVerify(() => picker.opened)
            keyClick(Qt.Key_Down)
            directory(["Z", "A"])
            compare(picker.current, -1)
            keyClick(Qt.Key_Return)
            compare(b.plainText(), "hi @os", "mentioned somebody else than B")
            compare(picker.current, 0)
            keyClick(Qt.Key_Return)
            verify(said(b).indexOf("OST Test Z") >= 0, said(b))
        }

        function optionsPicker() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/MeetingPeoplePicker.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const p = createTemporaryObject(c, top, { y: 300 })
            verify(p)
            p.names = { "8:orgid:a": "OST Test A", "8:orgid:b": "OST Test B", "8:orgid:c": "OST Test C", "8:orgid:x": "OST Test X" }
            p.candidates = [{ mri: "8:orgid:a" }, { mri: "8:orgid:b" }, { mri: "8:orgid:c" }]
            t.added = []
            p.changed.connect(people => t.added = people.map(x => p.names[x.mri]))
            p.typeForTest("ost")
            return p
        }

        // The options reload while the arrows are on B, and B now stands
        // third: Enter adds B.
        function test_meeting_options_enter_adds_the_one_marked() {
            const p = optionsPicker()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(p.nameOf(p.matches[p.current]), "OST Test B")
            p.candidates = [{ mri: "8:orgid:x" }, { mri: "8:orgid:a" }, { mri: "8:orgid:b" }]
            compare(p.current, 2, "the mark stays on B")
            keyClick(Qt.Key_Return)
            compare(t.added, ["OST Test B"])
        }

        // B is gone from the reloaded options: Enter adds nobody, it marks
        // the first; a second Enter adds that one.
        function test_meeting_options_marked_one_gone_enter_marks_the_first() {
            const p = optionsPicker()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            p.candidates = [{ mri: "8:orgid:x" }, { mri: "8:orgid:a" }]
            compare(p.current, -1)
            keyClick(Qt.Key_Return)
            compare(t.added, [], "added somebody else than B")
            compare(p.current, 0)
            keyClick(Qt.Key_Return)
            compare(t.added, ["OST Test X"])
        }
    }
}
