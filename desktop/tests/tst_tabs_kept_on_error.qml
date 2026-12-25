// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A chat's tabs read again (a tab added, renamed or removed) whose read
// fails (TASK-1119): the backend answers the tabs last shown with the error
// added, and the open app's page stays: the same page, not made again, its
// tab still chosen, the strip with all its tabs. An answer without that tab
// closes its page. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 700

    // The pane reads its theme from Main.qml's context.
    Ost.Theme { id: theme }
    AppHostBackend { id: appHost }
    QtObject {
        id: chatBackend
        property string currentChatId: root.chat
    }
    Component.onCompleted: { Backends.chat = chatBackend; Backends.appHost = appHost }
    readonly property string chat: "19:tabs@thread.v2"
    Ost.Conversation { id: pane; anchors.fill: parent; chatId: root.chat; chatName: "Tabs" }

    function appTab(id, name) {
        return { id: id, name: name, kind: "Extension", app_id: "11111111-2222-3333-4444-555555555555",
                 entity_id: "e-" + id, content_template: "about:blank", menu: [] }
    }
    function answer(tabs, error) {
        const a = { channel: root.chat, kind: "chat", tabs: tabs }
        if (error) a.error = error
        return JSON.stringify(a)
    }

    TestCase {
        name: "TabsKeptOnError"
        when: windowShown

        function init() {
            appHost.channelTabsJson = ""
            pane.tab = ""
        }

        function openPolls() {
            appHost.channelTabsJson = root.answer([root.appTab("t1", "Polls"), root.appTab("t2", "Site")])
            pane.openTab(pane.tabNames.indexOf("Polls"))
            compare(pane.tab, "Polls")
            tryVerify(() => pane.hostedTabForTest() !== null, 2000, "the Polls page is open")
            return pane.hostedTabForTest()
        }

        function test_a_failed_read_again_keeps_the_open_page() {
            const page = openPolls()
            const loads = pane.hostedTabLoadsForTest()
            // Read again, the read failed: the tabs shown come back with the
            // error (backend_app_host.rs TabAnswers).
            appHost.channelTabsJson = root.answer([root.appTab("t1", "Polls"), root.appTab("t2", "Site")], "HTTP 429")
            wait(50)
            verify(pane.hostedTabForTest() === page, "the same page, not a new one")
            compare(pane.hostedTabLoadsForTest(), loads, "no page made again")
            compare(pane.tab, "Polls", "its tab still chosen")
            verify(pane.tabNames.indexOf("Polls") >= 0 && pane.tabNames.indexOf("Site") >= 0, "the strip has all its tabs: " + pane.tabNames)
        }

        function test_an_answer_without_the_tab_closes_its_page() {
            openPolls()
            appHost.channelTabsJson = root.answer([root.appTab("t2", "Site")])
            tryVerify(() => pane.hostedTabForTest() === null, 2000, "the page closes with its tab")
            compare(pane.tabNames.indexOf("Polls"), -1)
        }
    }
}
