// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Sharing a channel with a team, adding an existing page, adding people to a
// chat, and boxes with a number, by keyboard alone (TASK-1419). Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHostBackend; Backends.call = callBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Column {
        x: 40; y: 40; spacing: 20
        Ost.TimerSpin { id: spin; value: 5; max: 6; label: "Minutes"; onEdited: v => value = v }
        Ost.QuantityBox { id: quantity; onPicked: v => value = v }
    }
    Rectangle { objectName: "after"; y: 780; width: 20; height: 20; activeFocusOnTab: true }
    Ost.ExistingPageDialog { id: page }
    Ost.ShareChannelDialog { id: share }
    Ost.AddPeopleDialog { id: add }

    SignalSpy { id: newPage; target: page; signalName: "newPage" }
    SignalSpy { id: added; target: add; signalName: "accepted" }

    KeyTestCase {
        id: t
        name: "ChannelDialogsKeys"
        property var dlg: null

        function type(text) { for (const c of text) keyClick(c) }
        function onField(name) { onStop(name); verify(focused() instanceof TextInput, name + " is a field") }
        /// Tab from here goes through `names`, a "_" before a field's.
        function round(names) {
            for (const n of names) { keyClick(Qt.Key_Tab); if (n.startsWith("_")) onField(n.slice(1)); else on(n, "Tab") }
        }
        function shown(d) { dlg = d; tryVerify(() => d.opened) }
        function links() { return backend.mockCalls.filter(c => c[0] === "openExternal").map(c => c[1]) }
        function asked(from, name) { return from.mockCalls.filter(c => c[0] === name).map(c => c.slice(1)) }

        function init() {
            guard()
            opener.forceActiveFocus()
            for (const b of [backend, chatBackend, appHostBackend]) b.mockCalls = []
            newPage.clear(); added.clear()
            dlg = null
        }
        function cleanup() {
            guarded()
            if (dlg) { dlg.close(); tryVerify(() => !dlg.visible) }
        }

        function test_an_existing_page() {
            page.start("team", "19:c@thread.tacv2"); shown(page)
            onField("Paste a link")
            round(["New Page", "Cancel", "_Paste a link"])
            type("loop")
            keyClick(Qt.Key_Return)
            compare(asked(appHostBackend, "resolvePageLink"), [["loop"]])
            appHostBackend.pageLinkJson = JSON.stringify({ link: "loop", page: { name: "Plan", edited_by: "Test 4", web_url: "https://loop.example.test/1" } })
            on("Confirm", "the page is there: the link can't be changed any more")
            round(["Open in Loop"])
            keyClick(Qt.Key_Return)
            compare(links(), ["https://loop.example.test/1"])
            round(["New Page", "Cancel", "Confirm"])
            keyClick(Qt.Key_Space)
            compare(asked(appHostBackend, "addExistingPage"), [["team", "19:c@thread.tacv2", "loop"]])
        }
        function test_a_page_found_after_the_keyboard_went_on() {
            page.start("team", "19:c@thread.tacv2"); shown(page)
            type("plan")
            keyClick(Qt.Key_Return)
            round(["New Page", "Cancel"])
            appHostBackend.pageLinkJson = JSON.stringify({ link: "plan", page: { name: "Plan" } })
            tryVerify(() => page.confirming)
            on("Cancel", "not taken away from where it is")
        }
        function test_a_channel_shared_with_a_team() {
            share.start("team", { id: "19:c@thread.tacv2", name: "Plans" }, "team", "19:t@thread.tacv2"); shown(share)
            const field = "Type a name or email of a team owner"
            onField(field)
            type("ann")
            tryVerify(() => asked(chatBackend, "channelAction").length === 1)
            chatBackend.channelActionResult = JSON.stringify({ op: "add-member-search", ok: true, data: { query: "ann", people: [{ name: "Ann One", mri: "8:orgid:1" }, { name: "Ann Two", mri: "8:orgid:2" }, { name: "Ann Three", mri: "8:orgid:3" }] } })
            tryCompare(share, "at", 0)
            keyClick(Qt.Key_Up); compare(share.at, 0, "the first stays the first")
            for (let i = 0; i < 4; i++) keyClick(Qt.Key_Down)
            compare(share.at, 2, "and the last the last")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            compare(share.stateForTest().picked, "Ann Two")
            onField(field)
            compare(focused().text, "Ann Two", "the field says who")
            type("x")
            compare(focused().text, "Ann Two")
            round(["Remove Ann Two"])
            keyClick(Qt.Key_Space)
            onField(field)
            compare(focused().text, "")
            compare(share.picked, null)
            round(["Cancel", "What’s shared with the invite?"])
            keyClick(Qt.Key_Return)
            compare(links(), ["https://go.microsoft.com/fwlink/?linkid=2201215"])
            share.pick({ name: "Ann One", mri: "8:orgid:1" })
            onField(field)
            round(["Remove Ann One", "Cancel", "Send invite"])
            keyClick(Qt.Key_Return)
            compare(asked(chatBackend, "channelAction").pop(), ["share-team-owner", "team", "19:c@thread.tacv2", JSON.stringify({ users: ["8:orgid:1"] })])
        }
        // The history choices are one stop; the days are a field of their own.
        function test_people_added_to_a_chat() {
            const none = "Don't include chat history", some = "Include history from the past number of days:", all = "Include all chat history"
            add.start(); shown(add)
            round([none])
            compare(add.history, -1)
            keyClick(Qt.Key_Down); on(some); compare(add.history, 1)
            keyClick(Qt.Key_Down); on(all); compare(add.history, 0)
            keyClick(Qt.Key_Up); on(some); compare(add.history, 1)
            keyClick(Qt.Key_Tab)
            verify(focused() instanceof TextInput && focusName().includes("past"), "the days: " + focusName())
            keySequence(StandardKey.SelectAll)
            type("14")
            compare(add.days, 14)
            round(["Cancel"])
            add.pickerRef.picked = [{ mri: "8:orgid:1", name: "Ann One" }]
            round(["Add"])
            keyClick(Qt.Key_Return)
            compare(added.count, 1)
            compare(added.signalArguments[0][1], 14)
            // Next time it starts with none again, also for the keyboard.
            add.start(); shown(add)
            round([none])
            compare(add.history, -1)
        }
        function test_a_number_of_minutes() {
            round(["_Minutes"])
            compare(focused().selectedText, "05", "ready to be typed over")
            keyClick(Qt.Key_Up); keyClick(Qt.Key_Up)
            compare(spin.value, 6)
            keyClick(Qt.Key_Down)
            compare(spin.value, 5)
        }
        function test_how_many() {
            const box = "quantity dropdown selector"
            round(["_Minutes", box])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryCompare(quantity, "value", 2)
            on(box, "picked, the focus is back on it")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            onField("quantity input box")
            type("25")
            keyClick(Qt.Key_Tab)
            onStop("after")
            compare(quantity.value, 25)
            keyClick(Qt.Key_Backtab)
            onField("quantity input box")
            quantity.typing = false
        }
    }
}
