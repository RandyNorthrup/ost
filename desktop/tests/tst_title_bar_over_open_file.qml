// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The search suggestions with a file, a picture or a call that failed open
// over the window's views (TASK-1244): they show over it, a click on one
// opens it, and what lay over the views is closed first when it opens in
// the window. title_bar_over_open_file.test.mjs holds Main.qml to the same.
Item {
    id: root
    width: 1280
    height: 800

    // What TitleBar reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend; currentChatId: "19:open@thread.v2" }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
    }
    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:me" }

    property var log: []
    Ost.TitleBar {
        id: bar
        width: root.width
        quickSender: sender
        onOpenChat: id => root.log.push("chat " + id)
        onOpenPerson: oid => root.log.push("person " + oid)
        onOpenMeeting: (url, uid) => root.log.push("meeting " + uid)
        onOpenMessage: (thread, id) => root.log.push("message " + id)
        onSearchSubmitted: text => root.log.push("search " + text)
        onSearchPerson: p => root.log.push("results " + p.name)
    }
    Connections { target: bar; ignoreUnknownSignals: true; function onOpening() { root.log.push("opening") } }
    // As Main.qml's file viewer, picture viewer and failed call: z 50.
    Rectangle {
        id: cover
        property int clicks: 0
        z: 50
        y: bar.height; width: root.width; height: root.height - bar.height
        color: "#FF00FF"
        MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onPressed: cover.clicks++; onWheel: w => { w.accepted = true; cover.clicks++ } }
    }

    TestCase {
        name: "TitleBarOverOpenFile"
        when: windowShown

        readonly property var items: [
            { kind: "chat", title: "Weekly sync", thread: "19:a@thread.v2" },
            { kind: "message", title: "sync at ten", sender: "Ada", thread: "19:b@thread.v2", id: "77", text: "sync at ten" },
            { kind: "file", title: "Sync notes.docx", url: "https://contoso.example/n.docx", ext: "docx" },
            { kind: "text", title: "sync plan" }
        ]
        function find(scope, pred) {
            if (!scope || !scope.visible) return null
            if (pred(scope)) return scope
            for (let i = 0; i < scope.children.length; ++i) { const f = find(scope.children[i], pred); if (f) return f }
            return null
        }
        readonly property Item list: find(bar, it => it.groups !== undefined && it.options !== undefined && it.showPills !== undefined)
        function suggest() {
            bar.setSearchText("sync")
            chatBackend.suggestJson = JSON.stringify({ query: "sync", groups: [{ id: "Top", title: "Top", items: items }] })
            bar.searchFieldItem.forceActiveFocus()
            tryVerify(() => !!list && list.options.length >= items.length, 2000, "suggestions shown")
            waitForRendering(list)
        }
        function rowOf(kind) { return find(list, it => it.it !== undefined && it.it !== null && it.it.kind === kind && it.width > 100 && it.height >= 30) }

        function init() {
            bar.setSearchText("")
            bar.searchFieldItem.focus = false
            cover.clicks = 0
            filesBackend.mockCalls = []
            root.log = []
        }

        function test_they_show_over_it_and_only_while_open() {
            verify(bar.z < cover.z, "under it with no suggestions")
            suggest()
            const p = rowOf("chat").mapToItem(root, 4, 4)
            verify(!Qt.colorEqual(grabImage(root).pixel(p.x, p.y), cover.color), "drawn over it")
            bar.searchFieldItem.focus = false
            tryVerify(() => bar.z < cover.z, 1000, "under it again")
        }

        function test_a_click_opens_it_data() {
            return [
                { tag: "chat", log: ["opening", "chat 19:a@thread.v2"] },
                { tag: "message", log: ["opening", "message 77"] },
                { tag: "text", log: ["opening", "search sync plan"] },
                { tag: "file", log: [], file: "https://contoso.example/n.docx" }
            ]
        }
        function test_a_click_opens_it(row) {
            suggest()
            const r = rowOf(row.tag)
            verify(r, "its row")
            mouseClick(r, r.width / 2, r.height / 2)
            compare(cover.clicks, 0, "nothing reached what lies under them")
            compare(root.log, row.log)
            const opened = filesBackend.mockCalls.filter(c => c[0] === "openFile").map(c => c[1])
            compare(opened, row.file ? [row.file] : [])
        }

        function test_enter_searches() {
            suggest()
            keyClick(Qt.Key_Return)
            compare(root.log, ["opening", "search sync"])
        }

        // (Nothing opens in the window: a file you look at stays.)
        function test_what_opens_nothing_here_closes_nothing_data() {
            return [
                { tag: "a filter", item: { kind: "person", kql: "from", name: "Ada", mri: "8:orgid:ada", oid: "ada" } },
                { tag: "a community", item: { kind: "community", id: "c1", title: "News" } },
                { tag: "the go-to tip", item: { kind: "tip" } }
            ]
        }
        function test_what_opens_nothing_here_closes_nothing(row) {
            suggest()
            bar.pick(row.item)
            compare(root.log, [])
        }
    }
}
