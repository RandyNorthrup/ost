// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Create a team by keyboard (CreateTeamDialog.qml, TASK-0857): every link,
// field and button is a stop; the team types are one, the arrows only moving
// and Enter or Space picking; a page left is back on the button that opened
// it. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.CreateTeamDialog { id: dlg }
    SignalSpy { id: more; target: dlg; signalName: "moreOptions" }
    SignalSpy { id: cancels; signalName: "clicked" }

    KeyTestCase {
        id: t
        name: "CreateTeamDialogKeys"

        property int answers: 0
        function answer(op, data, ok) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, ok: ok !== false, data: data, n: ++answers })
        }
        function asked(op) { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === op) }
        /// The focus is on the field `name` (a field shows it by its line).
        function onField(name, why) { onStop(name, why); verify(focused() instanceof TextInput || focused() instanceof TextEdit) }
        function tabTo(name) {
            for (let i = 0; i < 20 && focusName() !== name; i++) keyClick(Qt.Key_Tab)
            on(name, "Tab gets to it")
        }
        function scratch() { dlg.startScratch(false); tryVerify(() => dlg.opened); onField("Team name") }
        function template() {
            dlg.startTemplate({ id: "t1", name: "Plan", channels: [{ id: "General", displayName: "General" }, { id: "c2", displayName: "Ideas" }, { id: "c3", displayName: "News" }] })
            tryVerify(() => dlg.opened)
        }
        function type(text) { for (const c of text) keyClick(c) }
        readonly property string typeName: "Select the button to change the team type and sensitivity label. Your current team type is: "

        function init() {
            guard()
            dlg.fromPage = false
            opener.forceActiveFocus()
            chatBackend.mockCalls = []
            backend.mockCalls = []
            more.clear()
        }
        function cleanup() {
            guarded()
            theme.highContrast = false
            dlg.close()
            tryVerify(() => !dlg.visible)
        }

        function test_the_form_in_order() {
            scratch()
            answer("channel-agent-offered", { offered: true })
            type("New")
            keyClick(Qt.Key_Tab); onField("Description")
            type("x")
            keyClick(Qt.Key_Tab); on(typeName + "Private", "Tab leaves the description, no tab typed")
            compare(dlg.bodyForTest().description, "x")
            tabs(["information"])
            const info = focused()
            verify(info.Accessible.description.indexOf("We create the first channel") === 0, "its text is read")
            keyClick(Qt.Key_Tab); onField("First channel name")
            tabs(["More naming options", "Add Channel Agent", "information", "What's a team?", "Cancel"])
            keyClick(Qt.Key_Tab); on("More create team options", "no first channel yet: Create is no stop; round to the top")
            keyClick(Qt.Key_Tab); onField("Team name")
            keyClick(Qt.Key_Backtab); on("More create team options")
            keyClick(Qt.Key_Backtab); on("Cancel")
        }

        function test_the_links() {
            scratch()
            tabTo("What's a team?")
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").length, 1, "Enter opens it once")
            keyClick(Qt.Key_Space)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").length, 2, "and Space")
            tabTo("More create team options")
            keyClick(Qt.Key_Return)
            compare(more.count, 1)
            tryVerify(() => !dlg.visible)
        }

        function test_the_types_move_and_only_enter_picks() {
            scratch()
            tabTo(typeName + "Private")
            keyClick(Qt.Key_Return)
            compare(dlg.page, "type")
            on("Private, People need permission to join", "on the one it has")
            keyClick(Qt.Key_Down)
            on("Public, Anyone in your org can join")
            compare(dlg.isPublic, false, "an arrow only moves")
            compare(dlg.page, "type")
            keyClick(Qt.Key_Tab)
            on("Back", "the types are one stop")
            keyClick(Qt.Key_Backtab)
            on("Public, Anyone in your org can join")
            keyClick(Qt.Key_Space)
            compare(dlg.isPublic, true)
            compare(dlg.page, "form")
            on(typeName + "Public", "back on the button")
            keyClick(Qt.Key_Space)
            on("Public, Anyone in your org can join", "again: on the one it has now")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(dlg.page, "form", "Back goes back")
            compare(dlg.isPublic, true)
            on(typeName + "Public")
        }

        // High contrast fills the chosen type with its light blue, and Create
        // with white.
        function test_the_outline_in_high_contrast() {
            theme.highContrast = true
            scratch()
            type("New")
            dlg.setFirstChannelForTest("First")
            tabTo("Create")
            ringSeenOn(focused().color)
            tabTo(typeName + "Private")
            keyClick(Qt.Key_Return)
            on("Private, People need permission to join")
            ringSeenOn(focused().color)
        }

        // The mouse leaves no outline on the page it opens, and the field
        // has the caret again after it.
        function test_the_types_by_mouse() {
            scratch()
            const button = named(dlg.contentItem, typeName + "Private")[0]
            mouseClick(button)
            compare(dlg.page, "type")
            const cards = named(dlg.contentItem, "Private, People need permission to join").concat(named(dlg.contentItem, "Public, Anyone in your org can join"))
            compare(cards.length, 2)
            compare(cards.map(c => outline(c).visible), [false, false])
            compare([cards[0].mapToItem(dlg.contentItem, 0, 0).y, cards[1].mapToItem(dlg.contentItem, 0, 0).y], [62.7, 139.7])
            verify(!outline(focused()), "nor anywhere")
            keyClick("z")
            compare(dlg.bodyForTest().name, "", "nor is anything typed into the form behind it")
            keyClick(Qt.Key_Tab)
            on("Private, People need permission to join", "Tab goes on in the page")
            mouseClick(cards[1])
            compare(dlg.page, "form")
            compare(dlg.isPublic, true)
            onField("Team name")
            tabTo(typeName + "Public")
            keyClick(Qt.Key_Return)
            on("Public, Anyone in your org can join", "by keyboard then: on the one the mouse chose")
        }

        function test_general_from_the_menu() {
            scratch()
            tabTo("More naming options")
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() === "Set name to General")
            keyClick(Qt.Key_Return)
            compare(dlg.bodyForTest().firstChannel, "General")
            on("More naming options", "the menu gives the focus back")
            keyClick(Qt.Key_Space)
            tryVerify(() => focusName() === "Set name to General")
            keyClick(Qt.Key_Escape)
            on("More naming options", "Esc closes the menu alone")
            verify(dlg.opened)
        }

        function test_the_channel_agents_box() {
            scratch()
            answer("channel-agent-offered", { offered: true })
            tabTo("Add Channel Agent")
            compare(focused().Accessible.role, Accessible.CheckBox)
            keyClick(Qt.Key_Space)
            compare(dlg.addAgent, true)
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Return)
            compare(dlg.addAgent, false)
            compare(named(dlg.contentItem, "Add Channel Agent").filter(i => i.Accessible.role === Accessible.CheckBox).length, 1, "one box for a screen reader")
            mouseClick(focused())
            compare(dlg.addAgent, true, "a click ticks it once")
        }

        function test_create_once_and_kept_while_creating() {
            scratch()
            type("Team")
            compare(named(dlg.contentItem, "Create")[0].enabled, false)
            dlg.setFirstChannelForTest("One")
            tabTo("Create")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Return)
            compare(asked("create-team").length, 1, "once, however often")
            on("Create", "it keeps the focus while it creates")
            answer("create-team", null, false)
            keyClick(Qt.Key_Space)
            compare(asked("create-team").length, 2, "again once it failed")
            answer("create-team", { group_id: "g", thread_id: "t" })
            tryVerify(() => !dlg.visible)
            onStop("opener", "the focus is back where it was")
        }

        function test_cancel_closes() {
            scratch()
            tabTo("Cancel")
            keyClick(Qt.Key_Space)
            tryVerify(() => !dlg.visible)
            onStop("opener")
        }

        function test_customize_channels() {
            template()
            tabTo("Customize channels")
            keyClick(Qt.Key_Return)
            compare(dlg.page, "customize")
            onField("Ideas", "General can't be renamed: the next one")
            keyClick(Qt.Key_End)
            type("ab")
            compare(focused().text, "Ideasab", "the field keeps the keyboard as one types")
            keyClick(Qt.Key_Tab); onField("News")
            tabs(["Cancel customizing", "Done", "Close"])
            keyClick(Qt.Key_Tab); onField("Ideas")
            tabTo("Done")
            keyClick(Qt.Key_Return)
            compare(dlg.page, "form")
            compare(dlg.bodyForTest().channels, ["General", "Ideasab", "News"])
            on("Customize channels")
            // Cancel drops what was typed.
            keyClick(Qt.Key_Space)
            onField("Ideasab")
            type("z")
            tabTo("Cancel customizing")
            keyClick(Qt.Key_Space)
            compare(dlg.bodyForTest().channels, ["General", "Ideasab", "News"])
            on("Customize channels")
            keyClick(Qt.Key_Space)
            compare(focused().text, "Ideasab")
        }

        function test_discard_starts_on_no() {
            template()
            onField("Team name")
            tabTo("Cancel")
            keyClick(Qt.Key_Return)
            on("No, go back")
            tabs(["Yes, discard"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            on("Cancel", "No: back where it was")
            verify(dlg.opened)
            tabTo("Close")
            keyClick(Qt.Key_Space)
            on("No, go back")
            keyClick(Qt.Key_Escape)
            on("Close", "Esc closes the question alone")
            verify(dlg.opened)
            keyClick(Qt.Key_Space)
            on("No, go back")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            tryVerify(() => !dlg.visible)
            onStop("opener")
        }

        // By the mouse the question starts on no button, whatever it was on last.
        function test_discard_by_mouse() {
            template()
            tabTo("Cancel")
            keyClick(Qt.Key_Return)
            on("No, go back")
            keyClick(Qt.Key_Escape)
            on("Cancel")
            named(dlg.contentItem, "Team name")[0].forceActiveFocus()
            // (A clone's form has no Cancel: the row of buttons puts it beside
            // Create again at the next frame only, and until then a click at
            // its middle is on Create.)
            verify(waitForPolish(top.Window.window), "laid out")
            compare(named(top.Window.contentItem, "No, go back").length, 0, "the question is gone")
            cancels.target = named(dlg.contentItem, "Cancel")[0]
            cancels.clear()
            mouseClick(cancels.target)
            compare(cancels.count, 1, "the click is Cancel's")
            tryVerify(() => named(top.Window.contentItem, "No, go back").length === 1, 5000, "Cancel asks the question")
            compare(outline(named(top.Window.contentItem, "No, go back")[0]).visible, false)
            tabs(["No, go back"])
            keyClick(Qt.Key_Escape)
            onField("Team name")
        }

        function test_a_clones_boxes() {
            dlg.startClone({ id: "g1", name: "Old", people: 3 })
            tryVerify(() => dlg.opened)
            onField("Team name")
            tabTo("Tabs")
            compare(focused().Accessible.role, Accessible.CheckBox)
            keyClick(Qt.Key_Space)
            compare(dlg.pickTabs, false)
            on("Tabs")
            tabs(["Team settings"])
            keyClick(Qt.Key_Return)
            compare(dlg.pickSettings, false)
            tabs(["Members (3 people)"])
            keyClick(Qt.Key_Space)
            compare(dlg.pickMembers, true)
            tabs(["Create", "Close"])
            // The form scrolls to what the keyboard reaches.
            const box = named(dlg.contentItem, "Team settings")[0]
            let flick = box
            while (flick && flick.contentY === undefined) flick = flick.parent
            fuzzyCompare(flick.contentY, 16.2, 0.01, "scrolled to the last boxes")
        }
    }
}
