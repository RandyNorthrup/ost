// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The People app by keyboard (PeopleView.qml, TASK-0857): the views, the
// column headers and the contacts are one Tab stop each, the rest one apiece;
// in the list Up and Down go from contact to contact, Left and Right along
// their row, whose buttons show as on hover. Every change makes the list anew:
// the keyboard stays with its contact. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    // (The app's window, as the view reads it.)
    id: window
    function showToast() {}
    width: 1400
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1300; height: 700
        sourceComponent: Ost.PeopleView {}
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "PeopleViewKeys"
        scene: window
        readonly property var v: made.item
        property var asked: []
        Connections {
            target: t.v
            function onChatWith(mri, name) { t.asked = t.asked.concat([["chat", mri]]) }
            function onCallPerson(mri, name) { t.asked = t.asked.concat([["call", mri]]) }
            function onRemove(id) { t.asked = t.asked.concat([["remove", id]]) }
            function onChange(op, json) { const c = JSON.parse(json); t.asked = t.asked.concat([[op, c.contact ? c.contact.id : c.form.first, c.on === undefined ? c.name : c.on]]) }
        }
        function person(id, name, more) { return Object.assign({ id: id, name: name, first: name, last: "", mri: "8:orgid:" + id, email: id + "@example.com", phone: "", mobile: "", company: "", office_location: "", categories: [], favorite: false }, more || {}) }
        readonly property var people: [person("ann", "Ann", { phone: "+1 555 0100" }), person("bob", "Bob", { mri: "" }), person("cat", "Cat", { favorite: true })]
        readonly property var cats: [{ name: "Red", color: "preset0" }, { name: "Blue", color: "preset7" }]
        function load(list) { v.data_ = { contacts: list, categories: cats } }
        function init() {
            // (Presence.qml is a singleton only in the app's own module; a used
            // MenuPopup's rows say "of null" as it is destroyed with its row.)
            guard(new RegExp("^(?![\\s\\S]*(Presence|MenuPopup\\.qml:[\\d:]+ TypeError: Cannot read property '\\w+' of null))[\\s\\S]*(" + faults.source + ")"))
            made.active = false
            made.active = true
            load(people)
            waitForRendering(v)
            before.forceActiveFocus()
            backend.mockCalls = []
            settingsBackend.mockCalls = []
            asked = []
        }
        /// The contact whose row the focus is in, and on what.
        function inRow(id, name, why) {
            tryVerify(() => { for (let p = focused(); p; p = p.parent) if (p.cells) return p.modelData.id === id && focusName() === name; return false }, 1000, (why || "") + " " + id + ": " + name)
            on(name)
        }
        function opened(url) { return backend.mockCalls.filter(c => c[0] === "openExternal").map(c => c[1]) }
        function toFind() {
            tabs(["Add contact", "All contacts", "Sort"])
            keyClick(Qt.Key_Tab)
            onStop("Find a contact")
        }
        function toRows() {
            toFind()
            tabs(["Name", "Manage column view"])
            keyClick(Qt.Key_Tab)
            inRow("ann", "Favorite")
        }
        function keys(k, n) { for (let i = 0; i < n; i++) keyClick(k) }

        function test_order_and_one_stop_for_the_contacts() {
            toRows()
            compare(focused().Accessible.description, "Ann")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("ann", "Favorite")
            keyClick(Qt.Key_Backtab)
            on("Manage column view")
        }

        function test_views() {
            tabs(["Add contact", "All contacts"])
            keyClick(Qt.Key_Down)
            on("Favorites")
            compare(v.view, "all", "the arrows open nothing")
            keyClick(Qt.Key_Down)
            on("Categories")
            keyClick(Qt.Key_Space)
            compare(v.categoriesOpen, false)
            keyClick(Qt.Key_Down)
            on("Categories", "shut: the last")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_End)
            on("Blue")
            keyClick(Qt.Key_Up)
            on("Red")
            keyClick(Qt.Key_Return)
            compare(v.view, "cat:Red")
            load(people)
            on("Red", "the contacts came in again")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Backtab)
            on("Add contact")
            tabs(["Red"])
        }

        function test_sort_and_find() {
            tabs(["Add contact", "All contacts", "Sort"])
            keyClick(Qt.Key_Return)
            onStop("First name")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.sortField, "LAST_NAME")
            on("Sort")
            keyClick(Qt.Key_Tab)
            onStop("Find a contact")
            keyClick(Qt.Key_B)
            tabs(["Clear"])
            keyClick(Qt.Key_Space)
            onStop("Find a contact", "its button went: back in the box")
            compare(focused().text, "")
        }

        function test_columns() {
            toFind()
            tabs(["Name"])
            keyClick(Qt.Key_Right)
            on("Contact info")
            keyClick(Qt.Key_Return)
            compare(v.sortField + " " + v.sortDirection, "EMAIL_ADDRESS ASCENDING")
            keyClick(Qt.Key_Space)
            compare(v.sortDirection, "DESCENDING")
            on("Contact info")
            tabs(["Manage column view"])
            keyClick(Qt.Key_Return)
            on("Categories", "past the two that always show")
            keyClick(Qt.Key_Space)
            compare(v.showCategories, true)
            on("Categories", "still on it")
            keyClick(Qt.Key_Down)
            on("Company")
            keyClick(Qt.Key_Return)
            compare(v.showCompany, false)
            keyClick(Qt.Key_Escape)
            on("Manage column view")
            keyClick(Qt.Key_Space)
            on("Categories")
            keyClick(Qt.Key_Tab)
            on("Manage column view", "Tab shuts it")
        }

        function test_a_contacts_row() {
            toRows()
            keyClick(Qt.Key_Space)
            compare(asked, [["favorite", "ann", true]])
            keyClick(Qt.Key_Right)
            inRow("ann", "Chat")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            inRow("ann", "Audio call")
            keyClick(Qt.Key_Space)
            compare(asked.slice(1), [["chat", "8:orgid:ann"], ["call", "8:orgid:ann"]])
            keyClick(Qt.Key_Right)
            inRow("ann", "More options")
            keyClick(Qt.Key_Right)
            inRow("ann", "ann@example.com")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            inRow("ann", "+1 555 0100")
            keyClick(Qt.Key_Space)
            compare(opened(), ["mailto:ann%40example.com", "tel:%2B1%20555%200100"])
            keyClick(Qt.Key_Down)
            inRow("bob", "bob@example.com", "no number: his last")
            compare(named(v, "Audio call").length, 2 - 1, "only the keyboard's row shows its buttons")
            keyClick(Qt.Key_Left)
            inRow("bob", "More options")
            keyClick(Qt.Key_Left)
            inRow("bob", "Favorite", "nobody to call or chat with: past those")
            keyClick(Qt.Key_End)
            inRow("cat", "Remove from favorites")
        }

        function test_the_contacts_come_in_again() {
            toRows()
            keyClick(Qt.Key_Right)
            inRow("ann", "Chat")
            load([person("al", "Al")].concat(people))
            inRow("ann", "Chat", "one more before her")
            load(people.slice(1))
            on("All contacts", "gone: not on the next one's star")
            keyClick(Qt.Key_Return)
            compare(asked, [])
        }

        function toMore() {
            toRows()
            keys(Qt.Key_Right, 3)
            inRow("ann", "More options")
            keyClick(Qt.Key_Return)
            onStop("Edit")
        }

        function test_menu_and_delete() {
            toMore()
            keyClick(Qt.Key_Escape)
            inRow("ann", "More options", "back from its menu")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_End)
            onStop("Delete")
            keyClick(Qt.Key_Return)
            on("Cancel", "the question, on its safe side")
            keyClick(Qt.Key_Escape)
            inRow("ann", "More options")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            on("Cancel")
            tabs(["Delete"])
            keyClick(Qt.Key_Space)
            compare(asked, [["remove", "ann"]])
            load(people.slice(1))
            on("All contacts")
        }

        function test_add_category() {
            toMore()
            keys(Qt.Key_Down, 3)
            onStop("Add category")
            keyClick(Qt.Key_Right)
            on("Red")
            keyClick(Qt.Key_Left)
            onStop("Add category", "back in the menu")
            keyClick(Qt.Key_Return)
            on("Red")
            keyClick(Qt.Key_Escape)
            onStop("Add category")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            on("Blue")
            keyClick(Qt.Key_Return)
            compare(asked, [["category", "ann", true]])
            inRow("ann", "More options", "picked: both shut")
            keyClick(Qt.Key_Return)
            keys(Qt.Key_Down, 3)
            keyClick(Qt.Key_Return)
            on("Red")
            keyClick(Qt.Key_Tab)
            onStop("Type a category name")
            keyClick(Qt.Key_N)
            keyClick(Qt.Key_Return)
            compare(asked.length, 2)
            inRow("ann", "More options")
        }

        function test_edit_contact() {
            toMore()
            keyClick(Qt.Key_Return)
            onStop("Company", "the directory's fields are fixed")
            tabs(["Cancel"])
            keyClick(Qt.Key_Tab)
            onStop("Company", "nothing to save yet")
            keyClick(Qt.Key_X)
            tabs(["Cancel", "Save"])
            keyClick(Qt.Key_Return)
            compare(asked.length, 1)
            compare(asked[0].slice(0, 2), ["edit", "ann"])
            inRow("ann", "More options")
        }

        /// The directory's answer to what is typed.
        function found(list) {
            tryVerify(() => backend.mockCalls.some(c => c[0] === "eventsRequest"))
            const c = backend.mockCalls.filter(x => x[0] === "eventsRequest").pop()
            backend.eventsReply(c[2], JSON.stringify({ q: JSON.parse(c[3]).q, people: list }))
        }
        function test_add_contact() {
            tabs(["Add contact"])
            keyClick(Qt.Key_Return)
            onStop("Type a name or number")
            keyClick(Qt.Key_D)
            found([{ name: "Dee", mri: "8:orgid:dee", detail: "DEE" }, { name: "Dan", mri: "8:orgid:dan", detail: "DAN", given: "Dan" }])
            compare(focused().Accessible.description, "Dee")
            keyClick(Qt.Key_Down)
            compare(focused().Accessible.description, "Dan")
            keyClick(Qt.Key_Return)
            on("Add", "picked: the box went")
            keyClick(Qt.Key_Backtab)
            on("Cancel")
            tabs(["Add"])
            keyClick(Qt.Key_Space)
            onStop("Phone")
            keyClick(Qt.Key_Tab)
            onStop("Company")
            tabs(["Cancel", "Save"])
            keyClick(Qt.Key_Space)
            compare(asked, [["add", "Dan", undefined]])
            on("Add contact", "back where it was opened")
        }
        // An answer that comes in after an arrow marked somebody.
        function test_add_contact_keeps_its_mark() {
            const dee = { name: "Dee", mri: "8:orgid:dee", detail: "DEE" }, dan = { name: "Dan", mri: "8:orgid:dan", detail: "DAN", given: "Dan" }, di = { name: "Di", mri: "8:orgid:di", detail: "DI", given: "Di" }
            tabs(["Add contact"])
            keyClick(Qt.Key_Return)
            onStop("Type a name or number")
            keyClick(Qt.Key_D)
            found([dee, dan])
            keyClick(Qt.Key_Down)
            compare(focused().Accessible.description, "Dan")
            found([di, dee, dan])
            compare(focused().Accessible.description, "Dan", "one more above him")
            found([di, dee])
            compare(focused().Accessible.description, "", "gone: nobody is marked")
            keyClick(Qt.Key_Return)
            onStop("Type a name or number", "the first Enter takes nobody")
            compare(focused().Accessible.description, "Di", "it marks the first, and reads them out")
            keyClick(Qt.Key_Return)
            on("Add", "the second takes them")
            keyClick(Qt.Key_Space)
            onStop("Phone")
            keyClick(Qt.Key_Tab)
            onStop("Company")
            tabs(["Cancel", "Save"])
            keyClick(Qt.Key_Space)
            compare(asked, [["add", "Di", undefined]])
        }
        function test_add_by_its_button_keeps_the_mark() {
            const dee = { name: "Dee", mri: "8:orgid:dee", detail: "DEE", given: "Dee" }, dan = { name: "Dan", mri: "8:orgid:dan", detail: "DAN", given: "Dan" }
            tabs(["Add contact"])
            keyClick(Qt.Key_Return)
            onStop("Type a name or number")
            keyClick(Qt.Key_D)
            found([dee, dan])
            keyClick(Qt.Key_Down)
            found([dee])
            tabs(["Cancel", "Add"])
            keyClick(Qt.Key_Space)
            on("Add", "Dan is gone: Dee isn't taken for him")
            keyClick(Qt.Key_Space)
            onStop("Phone", "pressed again, for Dee")
        }
        function test_add_contact_cancelled() {
            tabs(["Add contact"])
            keyClick(Qt.Key_Space)
            onStop("Type a name or number")
            tabs(["Cancel"])
            keyClick(Qt.Key_Tab)
            onStop("Type a name or number", "Add is off")
            keyClick(Qt.Key_Escape)
            on("Add contact")
        }

        function test_no_contacts_yet() {
            load([])
            tabs(["Add contact", "All contacts", "Add new contact"])
            keyClick(Qt.Key_Return)
            onStop("Type a name or number")
            keyClick(Qt.Key_Escape)
            on("Add new contact")
            load(people)
            on("All contacts", "contacts came in: the button went")
        }

        function test_the_mouse_moves_no_focus() {
            const row = named(v, "Cat, cat@example.com", Accessible.ListItem)[0]
            mouseMove(row, 600, 30)
            tryVerify(() => named(row, "Chat").length === 1)
            mouseClick(named(row, "Chat")[0])
            compare(asked, [["chat", "8:orgid:cat"]])
            compare(focusName(), "before")
            mouseMove(before, 5, 5)
            tryVerify(() => named(row, "Chat").length === 0)
        }
    }
}
