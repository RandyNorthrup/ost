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
        onSetStatusUntil: (status, duration) => statuses = statuses.concat([status])
        onSearchSubmitted: (text, filters) => searched = searched.concat([text])
        onStartCallWith: (mri, name) => called = called.concat([name])
        onOpenAppStore: appId => stores = stores.concat([appId])
    }

    TestCase {
        name: "SearchMarks"
        when: windowShown

        function init() {
            // (The status line's badge reads the app's Presence singleton, which
            // the test module hasn't: its warning isn't this test's.)
            failOnWarning(/^(?!.*PresenceBadge\.qml).*(TypeError|ReferenceError|is not a function)/)
            bar.leaveSlash()
            bar.gotoOn = false
            bar.setSearchText("")
            bar.searchFieldItem.focus = false
            bar.slashApps = []
            bar.topPeople = []
            bar.searched = []; bar.called = []; bar.stores = []; bar.statuses = []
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
    }
}
