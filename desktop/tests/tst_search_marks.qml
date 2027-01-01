// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The search box's keyboard mark (SearchSuggest.qml, TASK-1272) stays on the
// row Up and Down went to, by its kind and id: a later answer for the same
// words, apps loaded late into the "/" list and people loaded late for
// "/call" move the rows under it, and Enter opens, runs or calls the one
// marked. Gone from the answer, the first Enter only marks the first row;
// with no arrows, Enter still runs the search. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1280
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me" }
    ChatBackend { id: chatBackend; currentChatId: "19:open@thread.v2" }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }
    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:me" }
    Ost.TitleBar {
        id: bar
        width: root.width
        quickSender: sender
        property var searched: []
        property var called: []
        property var stores: []
        property var statuses: []
        property var went: []
        onOpenPerson: (oid, name) => went = went.concat([name])
        onSetStatusUntil: (status, duration) => statuses = statuses.concat([status])
        onSearchSubmitted: (text, filters) => searched = searched.concat([text])
        onStartCallWith: (mri, name) => called = called.concat([name])
        onOpenAppStore: appId => stores = stores.concat([appId])
    }

    TestCase {
        name: "SearchMarks"
        when: windowShown

        function init() {
            failOnWarning(/TypeError|ReferenceError|is not a function/)
            bar.leaveSlash()
            bar.gotoOn = false
            bar.setSearchText("")
            bar.searchFieldItem.focus = false
            bar.slashApps = []
            bar.topPeople = []
            bar.searched = []; bar.called = []; bar.stores = []; bar.statuses = []; bar.went = []
            chatBackend.suggestJson = ""
            filesBackend.mockCalls = []
        }
        function find(from, test) {
            if (!from) return null
            if (test(from)) return from
            for (const c of from.children) { const r = find(c, test); if (r) return r }
            return null
        }
        function suggest() { return find(bar, it => it.groups !== undefined && it.options !== undefined && it.showPills !== undefined) }
        function files(ns) { return [{ id: "FILES", title: "Files", items: ns.map(n => ({ kind: "file", title: "Budget " + n + ".docx", ext: "docx", url: "https://example.invalid/budget-" + n + ".docx" })) }] }
        function answer(ns) { chatBackend.suggestJson = JSON.stringify({ query: "budget", groups: files(ns) }) }
        function opened() { return filesBackend.mockCalls.filter(c => c[0] === "openFile").map(c => c[2]) }
        function lit() { const s = suggest(); return s.current >= 0 ? (s.options[s.current].title || s.options[s.current].name) : "" }
        function typed(t) {
            bar.setSearchText(t)
            bar.searchFieldItem.forceActiveFocus()
            tryVerify(() => suggest().visible, 2000)
        }

        // An answer with every kind autosuggest.rs makes, two or more rows
        // from one chat, team, message or series each (Codex on #1125): no
        // two rows share a key, and Down goes through every one once.
        function everyKind() {
            const chat = "19:release@thread.v2", ch = "19:general@thread.tacv2", team = "g-1"
            return [
                { id: "TOPHITS", title: "", items: [
                    { kind: "pcs", title: "Ann Lee", oid: "a1", mri: "8:orgid:a1", query: "budget" },
                    { kind: "text", title: "budget review", query: "budget" },
                    { kind: "text", title: "budget plan", query: "budget", history: true }] },
                { id: "PEOPLE", title: "People", items: [
                    { kind: "person", name: "Ann Lee", mri: "8:orgid:a1", oid: "a1" },
                    { kind: "person", name: "Bob Hall", mri: "8:orgid:b2", oid: "b2" }] },
                { id: "CHATS", title: "Chats", items: [
                    { kind: "chat", thread: chat, title: "Release" },
                    { kind: "chat", thread: "19:budget@thread.v2", title: "Budget" },
                    { kind: "team", thread: ch, group: team, title: "Finance" },
                    { kind: "channel", thread: ch, group: team, title: "General", sub: "Finance" },
                    { kind: "channel", thread: "19:q1@thread.tacv2", group: team, title: "Q1", sub: "Finance" }] },
                { id: "FILES", title: "Files", items: [
                    { kind: "file", id: "f1", title: "Budget.xlsx", ext: "xlsx", url: "https://example.invalid/chat/Budget.xlsx" },
                    { kind: "file", id: "f2", title: "Budget notes.docx", ext: "docx", url: "https://example.invalid/chat/Budget notes.docx" }] },
                { id: "EVENTS", title: "Meetings", items: [
                    { kind: "event", id: "19:meeting_x@thread.v2", thread: "19:meeting_x@thread.v2", uid: "u1", title: "Budget sync", start: "2026-12-28T17:00:00Z", recurring: true },
                    { kind: "event", id: "19:meeting_x@thread.v2", thread: "19:meeting_x@thread.v2", uid: "u1", title: "Budget sync", start: "2027-01-04T17:00:00Z", recurring: true }] },
                { id: "MESSAGES", title: "Messages", items: [
                    { kind: "message", id: "1001", thread: chat, parent: "", title: "the budget is in" },
                    { kind: "message", id: "1002", thread: chat, parent: "", title: "budget v2" },
                    { kind: "message", id: "2001", thread: ch, parent: "2000", channel: true, title: "budget reply" },
                    { kind: "message", id: "2002", thread: ch, parent: "2000", channel: true, title: "another budget reply" },
                    { kind: "image", ams: "0-a", id: "1002", thread: chat, title: "budget v2" },
                    { kind: "image", ams: "0-b", id: "1002", thread: chat, title: "budget v2" },
                    { kind: "seemore", query: "budget" }] },
                { id: "COMMUNITIES", title: "Communities", items: [
                    { kind: "community", id: "c1", title: "Budget folks" },
                    { kind: "community", id: "c2", title: "Budget help" }] }
            ]
        }
        function test_every_row_has_its_own_key() {
            typed("budget")
            chatBackend.suggestJson = JSON.stringify({ query: "budget", groups: everyKind() })
            const s = suggest()
            const all = everyKind().reduce((n, g) => n + g.items.length, 0)
            tryVerify(() => s.options.length === all, 2000, "every row in the list")
            const keys = s.options.map(o => s.keyOf(o))
            compare(keys.filter((k, i) => keys.indexOf(k) !== i), [], "no two rows share a key")
            const seen = []
            for (let i = 0; i < s.options.length; i++) {
                keyClick(Qt.Key_Down)
                seen.push(s.current)
            }
            compare(seen, s.options.map((o, i) => i), "Down goes through every row once")
        }

        function test_a_later_answer_keeps_the_mark() {
            typed("budget")
            answer([0, 1, 2])
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            compare(lit(), "Budget 1.docx")
            answer([9, 0, 1, 2])
            compare(lit(), "Budget 1.docx", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(opened(), ["Budget 1.docx"])
        }

        function test_gone_from_the_answer_enter_only_marks_the_first() {
            typed("budget")
            answer([0, 1, 2])
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            answer([9, 0])
            compare(lit(), "", "gone: nothing marked")
            keyClick(Qt.Key_Return)
            compare(opened(), [], "Enter opens nothing")
            compare(bar.searched, [], "nor runs the search")
            compare(lit(), "Budget 9.docx", "it marks the first")
            keyClick(Qt.Key_Return)
            compare(opened(), ["Budget 9.docx"])
        }

        function test_enter_without_arrows_runs_the_search() {
            typed("budget")
            answer([0, 1])
            compare(lit(), "")
            keyClick(Qt.Key_Return)
            compare(opened(), [])
            compare(bar.searched, ["budget"])
        }

        function test_apps_late_in_the_slash_list() {
            typed("/")
            const last = suggest().options.length - 1
            keyClick(Qt.Key_Up)
            compare(suggest().current, last)
            compare(suggest().options[last].kind, "moreapps")
            appHostBackend.composeAppReply("slash-apps", JSON.stringify({ apps: [{ id: "app-polly", name: "Polly", short: "Polls" }] }))
            compare(suggest().options[suggest().current].kind, "moreapps", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(bar.stores, [""], "More apps, not the app that came in its place")
        }

        function test_a_status_set_is_the_one_marked() {
            typed("/")
            keyClick("b")
            compare(lit(), "busy")
            keyClick(Qt.Key_Down)
            compare(lit(), "brb")
            appHostBackend.composeAppReply("slash-apps", JSON.stringify({ apps: [{ id: "app-bingo", name: "Bingo", short: "Games" }] }))
            compare(lit(), "brb", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(bar.statuses, ["BeRightBack"])
        }

        // Go-to: your top people come in late, another one first.
        function goTo() {
            bar.topPeople = [topPerson("Dee"), topPerson("Dev")]
            bar.gotoMode()
            keyClick("d")
            tryVerify(() => suggest().visible, 2000)
            keyClick(Qt.Key_Down)
            compare(lit(), "Dev")
        }
        function topPerson(n) { return { name: n, plain_name: n, mri: "8:orgid:" + n.toLowerCase(), oid: n.toLowerCase() } }
        function test_goto_opens_the_one_marked() {
            goTo()
            bar.topPeople = [topPerson("Dev"), topPerson("Dan")]
            compare(lit(), "Dev", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(bar.went, ["Dev"])
        }
        function test_goto_marked_one_gone_enter_only_marks_the_first() {
            goTo()
            bar.topPeople = [topPerson("Dan"), topPerson("Don")]
            compare(lit(), "", "gone: nothing marked")
            keyClick(Qt.Key_Return)
            compare(bar.went, [], "opened somebody else than Dev")
            compare(lit(), "Dan", "it marks the first")
            keyClick(Qt.Key_Return)
            compare(bar.went, ["Dan"])
        }

        function test_call_rings_the_person_marked() {
            typed("/")
            keyClick("c"); keyClick("a")
            compare(lit(), "call")
            keyClick(Qt.Key_Return)
            compare(bar.slashCmd, "call")
            const p = n => ({ name: n, plain_name: n, mri: "8:orgid:" + n.toLowerCase() })
            bar.topPeople = [p("Dee"), p("Dev")]
            keyClick(Qt.Key_Down)
            compare(lit(), "Dev")
            // (Your top people came in late, another one first.)
            bar.topPeople = [p("Dan"), p("Dee"), p("Dev")]
            compare(lit(), "Dev", "the mark went along")
            keyClick(Qt.Key_Return)
            compare(bar.called, ["Dev"])
        }
        function test_call_gone_only_marks_the_first() {
            typed("/")
            keyClick("c"); keyClick("a")
            keyClick(Qt.Key_Return)
            bar.topPeople = [topPerson("Dee"), topPerson("Dev")]
            keyClick(Qt.Key_Down)
            bar.topPeople = [topPerson("Dan"), topPerson("Dee")]
            keyClick(Qt.Key_Return)
            compare(bar.called, [], "Enter calls nobody")
            compare(lit(), "Dan", "it marks the first")
            keyClick(Qt.Key_Return)
            compare(bar.called, ["Dan"])
        }
    }
}
