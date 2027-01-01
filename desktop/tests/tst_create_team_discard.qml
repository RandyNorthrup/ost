// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A team created "From scratch" on the Create team page: Close and Cancel ask
// before what was typed is discarded, and act on nothing under the dialog.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1340
    height: 800

    Backend { id: backend; mockReturns: ({ appPicture: "" }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }
    Ost.Theme { id: theme }

    Ost.CreateTeamPage { id: page; anchors.fill: parent }

    TestCase {
        name: "CreateTeamDiscard"
        when: windowShown

        readonly property var dlg: page.createDialogForTest()
        readonly property var details: page.templateDialogForTest()

        function named(name, from) {
            const out = []
            const go = it => {
                if (!it || !it.visible) return
                if (it.Accessible.name === name) out.push(it)
                for (const c of it.children) go(c)
            }
            go(from || root.Window.contentItem)
            return out
        }
        function press(name, from) {
            waitForPolish(root.Window.window)
            const found = named(name, from)
            compare(found.length, 1, name)
            mouseClick(found[0])
        }
        function init() {
            page.load()
            // (Enough cards that one lies under each button.)
            chatBackend.channelActionResult = JSON.stringify({ op: "team-templates", ok: true, n: Math.random(),
                data: Array.from({ length: 12 }, (_, i) => ({ id: "t" + i, name: "Template " + i, category: "", short_description: "", description: "", icon: "", path: "p" + i })) })
        }
        function cleanup() {
            details.close()
            dlg.close()
            tryVerify(() => !details.visible && !dlg.visible)
        }

        function test_from_scratch_asks_data() { return [{ tag: "Close" }, { tag: "Cancel" }] }
        function test_from_scratch_asks(d) {
            press("From scratch")
            tryVerify(() => dlg.opened)
            dlg.setNameForTest("My team")
            press(d.tag, dlg.contentItem)
            tryVerify(() => named("Yes, discard").length === 1, 1000, "it asks")
            verify(!details.visible, "nothing under the button opened")
            press("No, go back")
            tryVerify(() => named("Yes, discard").length === 0)
            verify(dlg.opened)
            compare(dlg.bodyForTest().name, "My team", "what was typed is still there")
            press(d.tag, dlg.contentItem)
            tryVerify(() => named("Yes, discard").length === 1)
            press("Yes, discard")
            tryVerify(() => !dlg.visible)
            verify(!details.visible, "nothing under the button opened")
        }

        // Elsewhere (the chat list's New team) it has no Close, and Cancel
        // closes it, as in Teams; also after one from the page.
        function test_from_elsewhere_cancel_closes() {
            press("From scratch")
            tryVerify(() => dlg.opened)
            dlg.close()
            tryVerify(() => !dlg.visible)
            dlg.startScratch()
            tryVerify(() => dlg.opened)
            compare(named("Close", dlg.contentItem).length, 0)
            press("Cancel", dlg.contentItem)
            tryVerify(() => !dlg.visible)
        }
    }
}
