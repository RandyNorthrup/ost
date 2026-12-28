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
// meeting options' people picker, whose invitees the options reload; the
// status note's @mention list, where the same words' answer comes again; a
// channel's Meetings, whose organizer filter's search answers after the
// typing. Gone from the new list, the first Enter only marks the first; a
// second Enter takes it.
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

    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:me" }
    Component { id: titleBar; Ost.TitleBar { width: top.width; quickSender: sender } }
    Component { id: channelMeetings; Ost.ChannelMeetingsPane { anchors.fill: parent; teamId: "team"; channelId: "19:c@thread.tacv2" } }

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

        // A bot's command menu where rows look alike: a command named as
        // Teams' own Settings row, and two commands with one name. Down goes
        // through all of them, and Enter opens the marked Settings, not the
        // command of that name.
        function test_bot_menu_rows_with_one_name_are_each_reached() {
            const b = composeBox()
            b.clearForTest()
            let opened = 0
            b.botSettingsRequested.connect(() => opened++)
            b.insertMentionOf({ kind: "bot", mri: "28:poll", appId: "poll", name: "OST Test Bot",
                                commands: [{ title: "Settings", description: "The bot's own" }, { title: "Help" }, { title: "Help" }, { title: "Vote" }],
                                configuration: { fetchTask: true } })
            const picker = b.mentionPickerForTest()
            tryVerify(() => picker.opened)
            compare(picker.people.map(p => p.name), ["Settings", "Help", "Help", "Vote", "Settings"])
            const went = [picker.current]
            for (let i = 0; i < 5; i++) { keyClick(Qt.Key_Down); went.push(picker.current) }
            compare(went, [0, 1, 2, 3, 4, 0], "Down passes every row once")
            keyClick(Qt.Key_Up)
            compare(picker.current, 4)
            const before = b.plainText()
            keyClick(Qt.Key_Return)
            compare(opened, 1, "the bot's configuration didn't open")
            compare(b.plainText(), before, "a command's words went into the box")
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

        // Your status message with "@os" typed, and Teams' answer to it.
        function statusNote() {
            const bar = createTemporaryObject(titleBar, top)
            verify(bar)
            bar.profilePageForTest("note")
            const parts = bar.profileParts()
            parts.noteText.forceActiveFocus()
            for (const ch of "@os") keyClick(ch)
            noteAnswer(["A", "B"])
            tryVerify(() => parts.notePicker.opened)
            return { note: parts.noteText, picker: parts.notePicker, bar: bar }
        }
        function noteAnswer(names) {
            backend.notePeopleJson = JSON.stringify({ query: "@os", people: names.map(n => ({ mri: "8:orgid:" + n, name: "OST Test " + n, mail: n + "@x" })) })
        }
        function noted(s) { return s.bar.noteTextForTest().text.replace(/\u00a0/g, " ").replace(/\u2060/g, "") }

        // The same words' answer comes again and puts Z first: Enter
        // mentions B, not whoever took their row.
        function test_status_note_enter_mentions_the_one_marked() {
            const s = statusNote()
            keyClick(Qt.Key_Down)
            compare(s.picker.people[s.picker.current].name, "OST Test B")
            noteAnswer(["Z", "A", "B"])
            compare(s.picker.current, 2, "the mark stays on B")
            keyClick(Qt.Key_Return)
            compare(noted(s), "OST Test B")
        }

        // B isn't in the answer: Enter mentions nobody, it marks the first;
        // a second Enter mentions them.
        function test_status_note_marked_one_gone_enter_marks_the_first() {
            const s = statusNote()
            keyClick(Qt.Key_Down)
            noteAnswer(["Z", "A"])
            compare(s.picker.current, -1)
            keyClick(Qt.Key_Return)
            compare(noted(s), "@os", "mentioned somebody else than B")
            compare(s.picker.current, 0)
            keyClick(Qt.Key_Return)
            compare(noted(s), "OST Test Z")
        }

        // Another letter starts anew at the first person.
        function test_status_note_typing_drops_the_mark() {
            const s = statusNote()
            keyClick(Qt.Key_Down)
            compare(s.picker.current, 1)
            keyClick("t")
            compare(s.picker.marked, "")
            compare(s.picker.current, 0)
        }

        // A channel's Meetings with "ost" typed in the organizer filter,
        // and the search's answer to it.
        function organizers() {
            const p = createTemporaryObject(channelMeetings, top)
            verify(p)
            chatBackend.findPeopleJson = ""
            p.forTest("organizer")
            for (const ch of "ost") keyClick(ch)
            found(["A", "B"])
            compare(p.forTest("").people, ["OST Test A", "OST Test B"])
            compare(p.forTest("").marked, "OST Test A")
            keyClick(Qt.Key_Down)
            compare(p.forTest("").marked, "OST Test B")
            return p
        }
        function found(names) {
            chatBackend.findPeopleJson = JSON.stringify({ keyword: "ost", people: names.map(n => ({ mri: "8:orgid:" + n, name: "OST Test " + n, mail: n + "@x" })) })
        }

        // The answer comes again and puts Z first: Return filters by B, not
        // by whoever took their row.
        function test_organizer_filter_enter_takes_the_one_marked() {
            const p = organizers()
            found(["Z", "A", "B"])
            compare(p.forTest("").marked, "OST Test B", "the mark stays on B")
            keyClick(Qt.Key_Return)
            compare(p.forTest("").organizer, "OST Test B")
        }

        // B isn't in the answer: Return filters by nobody, it marks the
        // first; a second Return takes them.
        function test_organizer_filter_marked_one_gone_enter_marks_the_first() {
            const p = organizers()
            found(["Z", "A"])
            compare(p.forTest("").marked, "")
            keyClick(Qt.Key_Return)
            compare(p.forTest("").organizer, "", "filtered by somebody else than B")
            compare(p.forTest("").marked, "OST Test Z")
            keyClick(Qt.Key_Return)
            compare(p.forTest("").organizer, "OST Test Z")
        }
    }
}
