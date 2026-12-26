// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A recap's Custom summary templates (TASK-1207 #3): a template you made
// has an Actions (···) button inside its card, and the card's own tap
// chooses the template and asks for its summary. One click on Actions
// opens the template's menu and asks for nothing. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    // (Main's shared web profile, which the window looks up; no recording
    // here, so no player page is made.)
    QtObject { id: webAppsProfile }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend; Backends.chat = chatBackend }

    function summaries() { return backend.mockRec.calls.filter(c => c[0] === "eventsRequest" && c[1] === "recapSummary") }

    Component { id: recapComponent; Ost.RecapWindow { width: 1100; height: 760 } }

    TestCase {
        name: "NestedTapsRecap"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }

        function test_actions_on_a_template_opens_its_menu_only() {
            const win = createTemporaryObject(recapComponent, top, { recap: { thread_id: "19:meeting@thread.v2", title: "Weekly" } })
            verify(win)
            win.visible = true
            win.pillForTest("CustomSummary")
            backend.eventsReply(win.tag + "templates", JSON.stringify({ templates: [{ id: "T1", name: "My notes" }] }))
            let card = null
            tryVerify(() => !!(card = find(win.contentItem, i => i.visible && i.modelData && i.modelData.key === "T1" && i.moreButton !== undefined)), 2000, "my template's card")
            mouseMove(card, card.width / 2, card.height / 2)
            tryVerify(() => card.moreButton.visible, 2000, "Actions shown on hover")
            backend.mockCalls = []
            const more = card.moreButton
            mouseClick(more, more.width / 2, more.height / 2)
            tryCompare(win, "menuFor", "T1")
            wait(200)
            compare(top.summaries().length, 0, "no summary asked for")
            win.closeTemplateMenuForTest()
        }
    }
}
