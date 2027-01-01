// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The title bar's Back/Forward history (NavHistory.qml, as Main.qml drives
// it: the app bar's change calls appChanged, a chat's change records once
// the turn is over).
TestCase {
    id: tc
    name: "NavHistory"
    when: windowShown

    // The place shown, as Main.qml's navCurrent gives it: the app, and in
    // Chat the chat that is open (it stays open while another app shows).
    property var place: ({ view: "chat", chatId: "", chatName: "", tab: "", page: "" })
    property string openChat: ""
    function at(view) { place = { view: view, chatId: view === "chat" ? openChat : "", chatName: "", tab: "", page: "" } }

    Ost.NavHistory { id: nav; function here() { return tc.place } }

    // As Main.qml: the app bar switches, then (for Chat) the chat it opens
    // is selected in the same turn, whose change records a turn later.
    function switchTo(view) { at(view); nav.appChanged(view) }
    function selectChat(id) { openChat = id; at("chat"); Qt.callLater(nav.record) }
    function places() { return nav.stack.map(p => p.view + (p.chatId ? ":" + p.chatId : "")) }

    function init() {
        nav.stack = []; nav.index = -1; nav.applying = false
        openChat = "old"
        at("chat")
        nav.record()
        switchTo("search")
        compare(places(), ["chat:old", "search"])
    }

    // A chat opened from a search result: switching to Chat and selecting
    // it is one visit, so Back goes to the results (TASK-1241).
    function test_a_chat_opened_from_the_results_is_one_place() {
        switchTo("chat")
        selectChat("found")
        wait(0)
        compare(places(), ["chat:old", "search", "chat:found"])
        compare(nav.index, 2)
        compare(nav.stack[nav.index - 1].view, "search", "Back goes to the results")
    }

    // The same chat as before: still one place, the chat.
    function test_the_chat_that_was_open_is_one_place_too() {
        switchTo("chat")
        selectChat("old")
        wait(0)
        compare(places(), ["chat:old", "search", "chat:old"])
    }

    // The app bar's Chat alone (no chat selected) is the chat that is open.
    function test_chat_from_the_app_bar_records_the_open_chat() {
        switchTo("chat")
        wait(0)
        compare(places(), ["chat:old", "search", "chat:old"])
    }

    // Any other app counts at once, without waiting for the turn to end.
    function test_another_app_counts_at_once() {
        switchTo("calendar")
        compare(places(), ["chat:old", "search", "calendar"])
    }

    // While Back or Forward shows a place, nothing it changes is a visit.
    function test_nothing_counts_while_a_place_is_applied() {
        nav.applying = true
        switchTo("chat")
        selectChat("found")
        wait(0)
        compare(places(), ["chat:old", "search"])
        compare(nav.index, 1)
    }
}
