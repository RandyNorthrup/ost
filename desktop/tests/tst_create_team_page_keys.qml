// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Create team page by keyboard (CreateTeamPage.qml, TASK-0857): the three
// ways are one stop where the arrows choose, the cards one with the arrows
// through them, a template's details open on Close and give the focus back to
// their card. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1340
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.CreateTeamPage { id: page; anchors.fill: parent }
    Rectangle { id: after; objectName: "after"; width: 20; height: 20; activeFocusOnTab: true }
    SignalSpy { id: back; target: page; signalName: "back" }

    KeyTestCase {
        id: t
        name: "CreateTeamPageKeys"

        property int answers: 0
        function answer(op, data, ok) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, ok: ok !== false, data: data, n: ++answers })
        }
        function opened() { return backend.mockCalls.filter(c => c[0] === "openExternal").length }
        function template(i) { return { id: "t" + i, name: "Template " + i, category: "Kind", short_description: "What it is", description: "", icon: "", path: "p" + i } }
        function templates(n) { answer("team-templates", Array.from({ length: n }, (_, i) => template(i + 1))) }
        function team(id, name) { return { id: id, name: name, role: "admin", "public": true, description: "" } }
        /// Tab from the start of the page.
        function enter() { before.forceActiveFocus(); tabs(["Back to channel list"]) }
        function details() {
            answer("team-template", { id: "t2", name: "Template 2", description: "", channels: [{ id: "General", displayName: "General" }], listed_channels: [], app_ids: ["a"],
                apps: [{ id: "a", name: "Lists", icon: "", items: ["One", "Two"] }, { id: "b", name: "Plain", icon: "", items: [] }, { id: "c", name: "Pages", icon: "", items: ["Three"] }] })
        }

        function init() {
            guard()
            backend.mockReturns = { appPicture: "" }
            chatBackend.teamsJson = JSON.stringify([team("a", "Alpha"), team("b", "Beta"), team("c", "Gamma"), team("d", "Delta")])
            before.forceActiveFocus()
            page.load()
            templates(5)
            answer("my-groups", [])
            chatBackend.mockCalls = []
            backend.mockCalls = []
            back.clear()
        }
        function cleanup() {
            guarded()
            page.templateDialogForTest().close()
            page.createDialogForTest().close()
            tryVerify(() => !page.templateDialogForTest().visible && !page.createDialogForTest().visible)
        }

        function test_opened_tab_starts_on_the_page() {
            before.forceActiveFocus()
            page.load()
            verify(!before.activeFocus)
            tabs(["Back to channel list"])
            keyClick(Qt.Key_Return)
            compare(back.count, 1)
            keyClick(Qt.Key_Space)
            compare(back.count, 2)
        }

        function test_the_page_in_order() {
            enter()
            tabs(["From template", "What's a team?"])
            keyClick(Qt.Key_Return)
            compare(opened(), 1)
            tabs(["From scratch"])
            keyClick(Qt.Key_Tab); onStop("after", "the cards are one stop")
            keyClick(Qt.Key_Backtab); on("From scratch")
            keyClick(Qt.Key_Backtab); on("What's a team?")
            keyClick(Qt.Key_Backtab); on("From template")
        }

        function test_the_ways_choose() {
            enter()
            tabs(["From template"])
            keyClick(Qt.Key_Down); on("From another team")
            compare(page.view, "another")
            tabs(["What's a team?", "Alpha"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("From another team")
            keyClick(Qt.Key_End)
            compare(page.view, "group")
            tabs(["What's a team?", "Learn more"])
            keyClick(Qt.Key_Space)
            compare(opened(), 1)
            // The page chosen again by the mouse: Tab lands on it.
            mouseClick(named(page, "From template")[0])
            enter()
            tabs(["From template"])
        }

        function test_the_template_cards() {
            enter()
            tabs(["From template", "What's a team?", "From scratch"])
            keyClick(Qt.Key_Right); on("Template 1")
            keyClick(Qt.Key_Down); on("Template 3")
            keyClick(Qt.Key_Left); on("Template 2")
            // The templates come in again: the keyboard stays.
            templates(7)
            on("Template 2")
            keyClick(Qt.Key_End); on("Template 7")
            keyClick(Qt.Key_Home); on("From scratch")
            keyClick(Qt.Key_Return)
            const dlg = page.createDialogForTest()
            tryVerify(() => dlg.opened)
            compare(dlg.kind, "scratch")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dlg.visible)
            on("From scratch", "closed: back on its card")
        }
        // From here it has Teams' Close, and asks before it discards.
        // (No template's card under Close: the click would open it too,
        // TASK-1288.)
        function test_from_scratch_asks_before_discarding() {
            templates(0)
            enter()
            tabs(["From template", "What's a team?", "From scratch"])
            keyClick(Qt.Key_Return)
            const dlg = page.createDialogForTest()
            tryVerify(() => dlg.opened)
            compare(dlg.fromPage, true)
            const close = named(dlg.contentItem, "Close")
            compare(close.length, 1, "it has Close")
            mouseClick(close[0])
            tryVerify(() => named(top.Window.contentItem, "No, go back").length === 1, 1000, "asked")
            verify(dlg.opened)
            waitForPolish(top.Window.window)
            mouseClick(named(top.Window.contentItem, "Yes, discard")[0])
            tryVerify(() => !dlg.visible)
            // Opened from elsewhere the next time it has neither.
            dlg.startScratch()
            tryVerify(() => dlg.opened)
            compare(named(dlg.contentItem, "Close").length, 0)
            mouseClick(named(dlg.contentItem, "Cancel")[0])
            tryVerify(() => !dlg.visible)
        }

        function test_the_cards_scroll_into_sight() {
            templates(15)
            enter()
            tabs(["From template", "What's a team?", "From scratch"])
            keyClick(Qt.Key_End); on("Template 15")
            const p = focused().mapToItem(page, 0, 0)
            verify(p.y >= 0 && p.y + focused().height <= page.height, "" + p.y)
        }

        function test_a_templates_details() {
            enter()
            tabs(["From template", "What's a team?", "From scratch"])
            keyClick(Qt.Key_Down); on("Template 2")
            keyClick(Qt.Key_Return)
            const d = page.templateDialogForTest()
            tryVerify(() => d.opened)
            compare(chatBackend.mockCalls.filter(c => c[1] === "team-template").length, 1)
            on("Close")
            keyClick(Qt.Key_Tab); on("Close", "nothing else yet: Use this template waits for the details")
            details()
            tabs(["Hide Lists items"])
            keyClick(Qt.Key_Return)
            compare(d.folded.a, true)
            on("Show Lists items", "folded, the button keeps the keyboard")
            keyClick(Qt.Key_Space)
            on("Hide Lists items")
            tabs(["Hide Pages items", "Use this template", "Close"])
            keyClick(Qt.Key_Escape)
            tryVerify(() => !d.visible)
            on("Template 2")
        }
        function test_using_a_template() {
            enter()
            tabs(["From template", "What's a team?", "From scratch"])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Space)
            const d = page.templateDialogForTest()
            tryVerify(() => d.opened)
            details()
            on("Close")
            keyClick(Qt.Key_Backtab); on("Use this template")
            keyClick(Qt.Key_Return)
            const dlg = page.createDialogForTest()
            tryVerify(() => dlg.opened)
            verify(!d.visible)
            compare(dlg.kind, "template")
            onStop("Team name")
            dlg.close()
            tryVerify(() => !dlg.visible)
            on("Template 2")
        }
        // By the mouse the details start on nothing.
        function test_details_by_mouse() {
            mouseClick(named(page, "Template 2")[0])
            const d = page.templateDialogForTest()
            tryVerify(() => d.opened)
            verify(!outline(focused()), "no outline")
            keyClick(Qt.Key_Tab); on("Close")
        }

        function test_your_teams() {
            page.view = "another"
            enter()
            tabs(["From another team", "What's a team?", "Alpha"])
            keyClick(Qt.Key_Right); on("Beta")
            // Three to a row at this width.
            keyClick(Qt.Key_Down); on("Delta")
            keyClick(Qt.Key_Up); on("Alpha")
            keyClick(Qt.Key_Right)
            chatBackend.teamsJson = JSON.stringify([team("z", "Zeta"), team("a", "Alpha"), team("b", "Beta")])
            on("Beta", "the teams come in anew: on its card")
            keyClick(Qt.Key_Return)
            const dlg = page.createDialogForTest()
            tryVerify(() => dlg.opened)
            compare(dlg.source.id, "b")
            dlg.close()
            on("Beta")
            chatBackend.teamsJson = "[]"
            on("From another team", "none left: on the way chosen")
        }

        function test_your_groups() {
            answer("my-groups", [{ id: "g1", name: "Group 1", mail: "", description: "" }, { id: "g2", name: "Group 2", mail: "", description: "" }])
            page.view = "group"
            enter()
            tabs(["From group", "What's a team?", "Learn more", "Group 1"])
            keyClick(Qt.Key_Right); on("Group 2")
            keyClick(Qt.Key_Return)
            tryVerify(() => named(top.Window.contentItem, "Cancel").length === 1, 1000, "it asks first")
            compare(chatBackend.mockCalls.filter(c => c[1] === "create-team").length, 0)
            keyClick(Qt.Key_Escape)
            on("Group 2")
        }
    }
}
