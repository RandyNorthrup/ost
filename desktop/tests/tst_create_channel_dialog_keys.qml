// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Create a channel by keyboard (CreateChannelDialog.qml, TASK-0857): every
// field and button is a stop, the type a list, the layouts and the teams to
// pick from one stop each where the arrows choose. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.CreateChannelDialog { id: dlg }

    KeyTestCase {
        id: t
        name: "CreateChannelDialogKeys"

        property int answers: 0
        function answer(op, data, ok, error) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, ok: ok !== false, data: data, error: error || "", n: ++answers })
        }
        function creates() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "create-channel") }
        function onField(name, why) { onStop(name, why); verify(focused() instanceof TextInput || focused() instanceof TextEdit) }
        function tabTo(name) {
            for (let i = 0; i < 20 && focusName() !== name; i++) keyClick(Qt.Key_Tab)
            on(name, "Tab gets to it")
        }
        function type(text) { for (const c of text) keyClick(c) }
        function team(id, name, more) { return Object.assign({ id: id, name: name, people: 2, "public": true, channels: [] }, more) }
        function teams(list) { chatBackend.teamsJson = JSON.stringify(list) }
        function start() { dlg.start("t1", "Alpha"); tryVerify(() => dlg.opened); onField("Channel name") }
        function startPick() { dlg.startPick(); tryVerify(() => dlg.opened); onField("Channel name") }
        /// The picker, opened by Enter on its button, with the focus on the list.
        function pickerList() {
            startPick()
            tabTo("Select a team")
            keyClick(Qt.Key_Return)
            onField("Find teams")
            keyClick(Qt.Key_Tab)
        }
        readonly property string standard: "Standard Everyone on the team has access."
        readonly property string shared: "Shared People or teams in your org or outside your org can have access."
        readonly property string priv: "Private Specific people on the team have access."

        function init() {
            guard()
            teams([team("t1", "Alpha"), team("t2", "Beta"), team("t3", "Gamma")])
            opener.forceActiveFocus()
            chatBackend.mockCalls = []
            backend.mockCalls = []
        }
        function cleanup() {
            guarded()
            dlg.close()
            tryVerify(() => !dlg.visible)
        }

        function test_the_form_in_order() {
            start()
            type("Plans")
            keyClick(Qt.Key_Tab); onField("Description")
            type("x")
            tabs(["Learn more about channel types", "Choose a channel type"])
            compare(dlg.description, "x", "Tab leaves the description, no tab typed")
            tabs(["Threads", "Cancel"])
            keyClick(Qt.Key_Tab); onField("Channel name", "no type yet: Create is no stop")
            dlg.type = "Standard"
            keyClick(Qt.Key_Backtab); on("Create", "it is one now")
            keyClick(Qt.Key_Backtab); on("Cancel")
            keyClick(Qt.Key_Backtab); on("Threads")
            keyClick(Qt.Key_Backtab); on("Recommend that people show this channel in their channel lists")
        }

        function test_learn_more() {
            start()
            tabTo("Learn more about channel types")
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").length, 1)
        }

        function test_the_type_list() {
            start()
            tabTo("Choose a channel type")
            keyClick(Qt.Key_Down)
            on(standard, "Down opens it, on the first")
            keyClick(Qt.Key_Down); on(shared)
            compare(dlg.type, "", "the arrows only move in it")
            keyClick(Qt.Key_End); on(priv)
            keyClick(Qt.Key_Down); on(priv, "it stops at the end")
            keyClick(Qt.Key_Escape)
            on("Choose a channel type", "Esc closes the list alone")
            verify(dlg.opened)
            compare(dlg.type, "")
            keyClick(Qt.Key_Return)
            on(standard)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(dlg.type, "Shared")
            on("Choose a channel type")
            compare(focused().Accessible.description, "Shared")
            keyClick(Qt.Key_Space)
            on(shared, "opened again: on the one it has")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Space)
            compare(dlg.type, "Standard")
            tabs(["Recommend that people show this channel in their channel lists"])
            keyClick(Qt.Key_Space)
            compare(dlg.recommend, true)
            keyClick(Qt.Key_Return)
            compare(dlg.recommend, false)
        }
        // By the mouse the list takes no focus.
        function test_the_type_list_by_mouse() {
            start()
            mouseClick(named(dlg.contentItem, "Choose a channel type")[0])
            tryVerify(() => named(top.Window.contentItem, shared).length === 1)
            waitForPolish(top.Window.window)
            onField("Channel name")
            mouseClick(named(top.Window.contentItem, shared)[0])
            compare(dlg.type, "Shared")
            onField("Channel name")
        }

        // It goes with the dialog, and isn't there when that opens again.
        function test_the_type_list_goes_with_the_dialog() {
            start()
            mouseClick(named(dlg.contentItem, "Choose a channel type")[0])
            tryVerify(() => named(top.Window.contentItem, shared).length === 1)
            dlg.close()
            tryVerify(() => !dlg.visible)
            tryVerify(() => named(top.Window.contentItem, shared).length === 0, 1000, "closed with it")
            start()
            wait(0)
            compare(named(top.Window.contentItem, shared).length, 0)
        }

        function test_the_layouts_choose() {
            start()
            tabTo("Threads")
            keyClick(Qt.Key_Right)
            on("Posts")
            compare(dlg.layout, "PostReply", "the arrows choose")
            keyClick(Qt.Key_Right); on("Posts")
            tabs(["Cancel"])
            keyClick(Qt.Key_Backtab); on("Posts", "Tab lands on the chosen one")
            keyClick(Qt.Key_Left)
            compare(dlg.layout, "Conversational")
            keyClick(Qt.Key_Tab)
            mouseClick(named(dlg.contentItem, "Posts")[0])
            compare(dlg.layout, "PostReply")
            on("Cancel", "a click doesn't move the focus")
            keyClick(Qt.Key_Backtab); on("Posts")
            // Opened again it starts over.
            dlg.close()
            tryVerify(() => !dlg.visible)
            start()
            compare(dlg.layout, "Conversational")
            tabTo("Threads")
        }

        function test_create_once_and_kept_while_creating() {
            start()
            type("Plans")
            dlg.type = "Standard"
            tabTo("Create")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(creates().length, 1, "once, however often")
            on("Create", "it keeps the focus while it creates")
            answer("create-channel", null, false, "500")
            keyClick(Qt.Key_Space)
            compare(creates().length, 2)
            answer("create-channel", { type: "Standard", id: "c", name: "Plans" })
            tryVerify(() => !dlg.visible)
            onStop("opener")
        }
        function test_cancel_and_esc() {
            start()
            tabTo("Cancel")
            keyClick(Qt.Key_Space)
            tryVerify(() => !dlg.visible)
            onStop("opener")
            start()
            tabTo("Cancel")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dlg.visible)
            onStop("opener")
        }

        function test_picking_a_team() {
            pickerList()
            on("Alpha", "the teams are one stop")
            compare(dlg.pickChoice, "", "Tab alone chooses none")
            keyClick(Qt.Key_Down)
            on("Beta")
            compare(dlg.pickChoice, "t2", "the arrows choose")
            keyClick(Qt.Key_End)
            compare(dlg.pickChoice, "t3")
            compare(dlg.teamId, "", "nothing before Done")
            tabs(["Back", "Done"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("Gamma", "back in on the chosen one")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(dlg.teamId, "t3")
            compare(dlg.picking, false)
            onField("Channel name")
            keyClick(Qt.Key_Backtab); on("Selected team: Gamma")
            keyClick(Qt.Key_Space)
            onField("Find teams")
            keyClick(Qt.Key_Tab); on("Gamma", "opened again: on the team it has")
        }
        function test_enter_chooses_the_first() {
            pickerList()
            on("Alpha")
            keyClick(Qt.Key_Return)
            compare(dlg.pickChoice, "t1")
            compare(dlg.picking, true, "Done goes on")
        }
        function test_leaving_the_picker() {
            pickerList()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Escape)
            on("Select a team", "Esc from the list: back on the button")
            verify(dlg.opened)
            compare(dlg.teamId, "")
            keyClick(Qt.Key_Return)
            onField("Find teams")
            keyClick(Qt.Key_Tab); on("Alpha", "the team left without Done is forgotten")
            keyClick(Qt.Key_Tab); on("Back")
            keyClick(Qt.Key_Tab); onField("Find teams", "none chosen: Done is no stop")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Space)
            on("Select a team")
            // By the mouse no button is left with an outline.
            dlg.openPicker()
            mouseClick(named(dlg.contentItem, "Back")[0])
            onField("Channel name")
        }
        // The teams come in anew: the keyboard stays on its team; one that is
        // gone chooses no other.
        function test_the_teams_made_anew() {
            pickerList()
            keyClick(Qt.Key_Down)
            on("Beta")
            teams([team("t0", "Aaa"), team("t1", "Alpha"), team("t2", "Beta"), team("t3", "Gamma")])
            on("Beta", "on its team, a row further")
            compare(dlg.pickChoice, "t2")
            keyClick(Qt.Key_Down); on("Gamma")
            keyClick(Qt.Key_Up)
            teams([team("t0", "Aaa"), team("t1", "Alpha"), team("t3", "Gamma")])
            on("Gamma", "gone: on the one in its place")
            compare(dlg.pickChoice, "t2", "which isn't chosen by that")
            teams([])
            onField("Find teams", "none left")
        }
        function test_the_mouse_chose_another() {
            pickerList()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Tab); on("Back")
            mouseClick(named(dlg.contentItem, "Gamma")[0])
            compare(dlg.pickChoice, "t3")
            on("Back")
            keyClick(Qt.Key_Backtab)
            on("Gamma")
        }
        function test_a_long_list_scrolls_to_the_keyboard() {
            teams(Array.from({ length: 40 }, (_, i) => team("x" + i, "Team " + i)))
            pickerList()
            on("Team 0")
            keyClick(Qt.Key_End)
            on("Team 39")
            keyClick(Qt.Key_Up)
            on("Team 38")
            compare(dlg.pickChoice, "x38")
        }
    }
}
