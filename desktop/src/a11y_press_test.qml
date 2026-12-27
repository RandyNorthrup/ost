// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls

// --a11y-press-test (test harness, TASK-1225): a screen reader's press, as
// Orca or Narrator sends it, on each kind of hand-made button OST has,
// offscreen. src/a11ypress.cpp runs the cases below in order, through each
// target's accessible interface (QAccessibleActionInterface::doAction, what
// AT-SPI's DoAction and UIA's Invoke call): setup(), then the action when
// the target lists it (`listed` says whether it must), then check(), whose
// text is the failure ("" passes). A11Y ok / FAIL lines; exits 0 when every
// case passes. `--a11y-press-test=off` runs them without the factory: that
// run must fail (the red drill).
Window {
    id: win
    objectName: "a11yPressTest"
    width: 640; height: 480; visible: true
    property bool flag: false

    component Cell: Rectangle {
        width: 100; height: 40
        property int hits: 0
        property int taps: 0
    }

    // 1. A TapHandler: tapped, at the item's centre in its coordinates.
    Cell {
        id: tap
        x: 10; y: 10
        property real atX: -1
        property real atY: -1
        Accessible.role: Accessible.Button
        Accessible.name: "tap"
        TapHandler {
            onTapped: (point, button) => {
                tap.hits++
                tap.atX = point.position.x
                tap.atY = point.position.y
            }
        }
    }
    // 2. Its own onPressAction: left alone, the TapHandler not run.
    Cell {
        id: own
        x: 120; y: 10
        Accessible.role: Accessible.Button
        Accessible.name: "own"
        Accessible.onPressAction: own.hits++
        TapHandler { onTapped: own.taps++ }
    }
    // 3. A Controls Button: Qt's own press, once.
    Button {
        id: control
        x: 230; y: 10; width: 100; height: 40
        text: "control"
        property int hits: 0
        onClicked: hits++
    }
    // 4, 5. A check box made by hand: Press and Toggle run its tap once
    // each (Qt alone would flip `checked` and run nothing).
    Cell {
        id: box
        x: 340; y: 10
        Accessible.role: Accessible.CheckBox
        Accessible.name: "box"
        Accessible.checkable: true
        Accessible.checked: win.flag
        TapHandler { onTapped: win.flag = !win.flag }
    }
    // 6. A MouseArea: a click at the centre.
    Cell {
        id: area
        x: 10; y: 60
        Accessible.role: Accessible.Button
        Accessible.name: "area"
        MouseArea { anchors.fill: parent; onClicked: area.hits++ }
    }
    // 7. A link Text whose holder takes the tap.
    Cell {
        id: holder
        x: 120; y: 60
        TapHandler { onTapped: holder.hits++ }
        Text {
            id: link
            anchors.fill: parent
            text: "link"
            Accessible.role: Accessible.Link
            Accessible.name: "link"
        }
    }
    // 8. Covered by another item that takes clicks: refused.
    Cell {
        id: covered
        x: 230; y: 60
        Accessible.role: Accessible.Button
        Accessible.name: "covered"
        MouseArea { anchors.fill: parent; onClicked: covered.hits++ }
    }
    Cell {
        id: cover
        x: 230; y: 60
        MouseArea { anchors.fill: parent; onClicked: cover.hits++ }
    }
    // 9. Another button on its centre: refused (the click would be that
    // button's).
    Cell {
        id: nested
        x: 340; y: 60
        Accessible.role: Accessible.Button
        Accessible.name: "nested"
        MouseArea { anchors.fill: parent; onClicked: nested.hits++ }
        Button {
            id: inner
            anchors.centerIn: parent
            width: 40; height: 30
            property int hits: 0
            onClicked: hits++
        }
    }
    // 10. Disabled: refused.
    Cell {
        id: disabled
        x: 10; y: 110
        enabled: false
        Accessible.role: Accessible.Button
        Accessible.name: "disabled"
        TapHandler { onTapped: disabled.hits++ }
    }
    // 11, 12. Under a modal popup: refused; inside it: pressed.
    Cell {
        id: under
        x: 120; y: 110
        Accessible.role: Accessible.Button
        Accessible.name: "under"
        TapHandler { onTapped: under.hits++ }
    }
    Popup {
        id: modal
        x: 300; y: 300; width: 150; height: 60
        modal: true
        closePolicy: Popup.NoAutoClose
        Cell {
            id: inModal
            Accessible.role: Accessible.Button
            Accessible.name: "in modal"
            TapHandler { onTapped: inModal.hits++ }
        }
    }
    // 13. Under an open menu (non-modal, closes on a press outside): the
    // menu closes and the press goes on.
    Cell {
        id: underMenu
        x: 230; y: 110
        Accessible.role: Accessible.Button
        Accessible.name: "under menu"
        TapHandler { onTapped: underMenu.hits++ }
    }
    Popup {
        id: menu
        x: 450; y: 300; width: 150; height: 60
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    }
    // 27. Under a non-modal popup that covers its centre (closes on a press
    // outside): a click there lands in the popup, so it stays open and the
    // item isn't pressed.
    Cell {
        id: underCover
        x: 480; y: 400
        Accessible.role: Accessible.Button
        Accessible.name: "under cover"
        TapHandler { onTapped: underCover.hits++ }
    }
    Popup {
        id: coverMenu
        x: 460; y: 390; width: 150; height: 60
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    }
    // 28, 29. A popup that closes on a press outside its parent (the app
    // bar's flyouts): a press on the parent itself leaves it open and goes
    // on; a press beside both closes it and goes on.
    Cell {
        id: flyoutHost
        x: 230; y: 340
        Accessible.role: Accessible.Button
        Accessible.name: "flyout host"
        TapHandler { onTapped: flyoutHost.hits++ }
        Popup {
            id: flyout
            x: 0; y: 45; width: 150; height: 40
            closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
        }
    }
    Cell {
        id: besideFlyout
        x: 120; y: 340
        Accessible.role: Accessible.Button
        Accessible.name: "beside flyout"
        TapHandler { onTapped: besideFlyout.hits++ }
    }
    // 30. Under a modal popup that closes on a press outside (Popup's
    // default policy): as with a mouse, it closes, and the press doesn't go
    // through.
    Cell {
        id: underClosingModal
        x: 10; y: 340
        Accessible.role: Accessible.Button
        Accessible.name: "under closing modal"
        TapHandler { onTapped: underClosingModal.hits++ }
    }
    Popup {
        id: closingModal
        x: 460; y: 330; width: 150; height: 40
        modal: true
    }
    // 14. A list row nothing presses: no Press offered.
    Cell {
        id: row
        x: 340; y: 110
        Accessible.role: Accessible.ListItem
        Accessible.name: "row"
    }
    // 15. A list row with a tap: Press offered and run.
    Cell {
        id: tapRow
        x: 10; y: 160
        Accessible.role: Accessible.ListItem
        Accessible.name: "tap row"
        TapHandler { onTapped: tapRow.hits++ }
    }
    // 16. Only singleTapped connected: run.
    Cell {
        id: single
        x: 120; y: 160
        Accessible.role: Accessible.Button
        Accessible.name: "single"
        TapHandler { onSingleTapped: single.hits++ }
    }
    // 17. Scrolled out of its list: brought into view, then clicked.
    Flickable {
        id: flick
        x: 10; y: 220; width: 200; height: 100
        clip: true
        contentHeight: 1000
        Cell {
            id: far
            y: 800
            Accessible.role: Accessible.Button
            Accessible.name: "far"
            MouseArea { anchors.fill: parent; onClicked: far.hits++ }
        }
    }

    // 18-20. Made after loading (a Loader's, a Repeater's), while the
    // interfaces of objects made are looked up at once, as a screen
    // reader's bridge does: wired all the same; one with its own
    // onPressAction pressed once, by it.
    Loader {
        id: loaded
        x: 230; y: 160
        active: false
        sourceComponent: Cell {
            id: lc
            Accessible.role: Accessible.Button
            Accessible.name: "loaded"
            TapHandler { onTapped: lc.hits++ }
        }
    }
    Repeater {
        id: repeated
        model: 0
        Cell {
            id: rc
            x: 340; y: 160
            Accessible.role: Accessible.Button
            Accessible.name: "repeated"
            TapHandler { onTapped: rc.hits++ }
        }
    }
    Loader {
        id: loadedOwn
        x: 450; y: 160
        active: false
        sourceComponent: Cell {
            id: lo
            Accessible.role: Accessible.Button
            Accessible.name: "loaded own"
            Accessible.onPressAction: lo.hits++
            TapHandler { onTapped: lo.taps++ }
        }
    }
    // 21. A switched-off button in a clickable row: refused (the row's
    // tap would run).
    Cell {
        id: offRow
        x: 230; y: 210; width: 200
        TapHandler { onTapped: offRow.hits++ }
        Cell {
            id: offButton
            x: 50
            Accessible.role: Accessible.Button
            Accessible.name: "off"
            TapHandler { enabled: false; onTapped: offButton.hits++ }
        }
    }
    // 22. A hover highlight drawn over it (a sibling that takes no
    // click): pressed.
    Cell {
        id: decorated
        x: 450; y: 210
        Accessible.role: Accessible.Button
        Accessible.name: "decorated"
        MouseArea { anchors.fill: parent; onClicked: decorated.hits++ }
    }
    Rectangle { x: 450; y: 210; width: 100; height: 40; color: "#20000000"; border.width: 2 }
    // 23. In an Item without a size: pressed.
    Item {
        x: 230; y: 260
        Cell {
            id: unsized
            Accessible.role: Accessible.Button
            Accessible.name: "unsized"
            MouseArea { anchors.fill: parent; onClicked: unsized.hits++ }
        }
    }
    // 24. A tap that removes its own item.
    ListModel { id: removable; ListElement { n: 1 } }
    Repeater {
        id: removed
        model: removable
        Cell {
            id: gone
            x: 340; y: 260
            Accessible.role: Accessible.Button
            Accessible.name: "removes itself"
            TapHandler {
                onTapped: removable.remove(0)
                onSingleTapped: win.singlesAfterRemoval++
            }
        }
    }
    property int singlesAfterRemoval: 0
    // 25. Two presses in a row on a holder's tap: two taps, never a
    // double tap.
    Cell {
        id: twice
        x: 450; y: 260
        property int doubles: 0
        TapHandler { onTapped: twice.hits++; onDoubleTapped: twice.doubles++ }
        Text {
            id: twiceLink
            anchors.fill: parent
            text: "twice"
            Accessible.role: Accessible.Link
            Accessible.name: "twice"
        }
    }
    // 26. Under a modal popup still opening (visible, not yet opened):
    // refused.
    Cell {
        id: underOpening
        x: 340; y: 400
        Accessible.role: Accessible.Button
        Accessible.name: "under opening"
        TapHandler { onTapped: underOpening.hits++ }
    }
    Popup {
        id: opening
        x: 10; y: 400; width: 150; height: 60
        modal: true
        closePolicy: Popup.NoAutoClose
        enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 5000 } }
    }

    function hits(name, item, n) { return item.hits === n ? "" : name + " hits " + item.hits + ", want " + n }

    QtObject {
        objectName: "case_01_tap_handler"
        property Item target: tap
        function check() {
            return win.hits("tap", tap, 1)
                || (tap.atX === 50 && tap.atY === 20 ? "" : "tapped at " + tap.atX + "," + tap.atY + ", want 50,20")
        }
    }
    QtObject {
        objectName: "case_02_own_press_action"
        property Item target: own
        function check() { return win.hits("own", own, 1) || (own.taps === 0 ? "" : "its TapHandler ran too") }
    }
    QtObject {
        objectName: "case_03_controls_button"
        property Item target: control
        function check() { return win.hits("control", control, 1) }
    }
    QtObject {
        objectName: "case_04_check_box_press"
        property Item target: box
        function check() { return win.flag ? "" : "Press left it unchecked" }
    }
    QtObject {
        objectName: "case_05_check_box_toggle"
        property Item target: box
        property string action: "Toggle"
        function check() { return win.flag ? "Toggle left it checked" : "" }
    }
    QtObject {
        objectName: "case_06_mouse_area"
        property Item target: area
        function check() { return win.hits("area", area, 1) }
    }
    QtObject {
        objectName: "case_07_link_in_holder"
        property Item target: link
        function check() { return win.hits("holder", holder, 1) }
    }
    QtObject {
        objectName: "case_08_covered_refused"
        property Item target: covered
        function check() { return win.hits("covered", covered, 0) || win.hits("cover", cover, 0) }
    }
    QtObject {
        objectName: "case_09_button_on_centre_refused"
        property Item target: nested
        function check() { return win.hits("nested", nested, 0) || win.hits("inner", inner, 0) }
    }
    QtObject {
        objectName: "case_10_disabled_refused"
        property Item target: disabled
        function check() { return win.hits("disabled", disabled, 0) }
    }
    QtObject {
        objectName: "case_11_under_modal_refused"
        property Item target: under
        function setup() { modal.open() }
        function check() { return (modal.opened ? "" : "the modal popup closed") || win.hits("under", under, 0) }
    }
    QtObject {
        objectName: "case_12_inside_modal"
        property Item target: inModal
        function check() {
            const r = win.hits("in modal", inModal, 1)
            modal.close()
            return r
        }
    }
    QtObject {
        objectName: "case_13_menu_closed_first"
        property Item target: underMenu
        function setup() { menu.open() }
        function check() { return (menu.opened ? "the menu stayed open" : "") || win.hits("under menu", underMenu, 1) }
    }
    QtObject {
        objectName: "case_14_bare_row_no_press"
        property Item target: row
        property bool listed: false
        function check() { return "" }
    }
    QtObject {
        objectName: "case_15_tap_row"
        property Item target: tapRow
        function check() { return win.hits("tap row", tapRow, 1) }
    }
    QtObject {
        objectName: "case_16_single_tapped"
        property Item target: single
        function check() { return win.hits("single", single, 1) }
    }
    QtObject {
        objectName: "case_17_scrolled_into_view"
        property Item target: far
        function check() { return win.hits("far", far, 1) || (flick.contentY > 0 ? "" : "not scrolled") }
    }
    QtObject {
        objectName: "case_18_made_by_a_loader"
        property Item target: loaded.item as Item
        function setup() { loaded.active = true }
        function check() { return win.hits("loaded", loaded.item, 1) }
    }
    QtObject {
        objectName: "case_19_made_by_a_repeater"
        property Item target: repeated.count ? repeated.itemAt(0) : null
        function setup() { repeated.model = 1 }
        function check() { return win.hits("repeated", repeated.itemAt(0), 1) }
    }
    QtObject {
        objectName: "case_20_made_later_own_press_action"
        property Item target: loadedOwn.item as Item
        function setup() { loadedOwn.active = true }
        function check() {
            return win.hits("loaded own", loadedOwn.item, 1)
                || ((loadedOwn.item as Cell).taps === 0 ? "" : "its TapHandler ran too")
        }
    }
    QtObject {
        objectName: "case_21_switched_off_refused"
        property Item target: offButton
        function check() { return win.hits("off button", offButton, 0) || win.hits("its row", offRow, 0) }
    }
    QtObject {
        objectName: "case_22_decoration_on_top"
        property Item target: decorated
        function check() { return win.hits("decorated", decorated, 1) }
    }
    QtObject {
        objectName: "case_23_in_an_unsized_item"
        property Item target: unsized
        function check() { return win.hits("unsized", unsized, 1) }
    }
    QtObject {
        objectName: "case_24_tap_removes_its_item"
        property Item target: removed.count ? removed.itemAt(0) : null
        function check() { return removed.count === 0 ? "" : "still there" }
    }
    QtObject {
        objectName: "case_25_two_presses_no_double_tap"
        property Item target: twiceLink
        property int times: 2
        function check() {
            return win.hits("twice", twice, 2) || (twice.doubles === 0 ? "" : "a double tap")
        }
    }
    QtObject {
        objectName: "case_26_under_opening_modal_refused"
        property Item target: underOpening
        function setup() { opening.open() }
        function check() {
            const r = (opening.opened ? "the popup had finished opening: the case tests nothing" : "")
                || win.hits("under opening", underOpening, 0)
            opening.close()
            return r
        }
    }
    QtObject {
        objectName: "case_27_under_covering_menu_refused"
        property Item target: underCover
        function setup() { coverMenu.open() }
        function check() {
            const r = (coverMenu.opened ? "" : "the covering popup closed") || win.hits("under cover", underCover, 0)
            coverMenu.close()
            return r
        }
    }
    QtObject {
        objectName: "case_28_in_flyout_parent_stays_open"
        property Item target: flyoutHost
        function setup() { flyout.open() }
        function check() {
            const r = (flyout.opened ? "" : "the flyout closed on a press in its parent") || win.hits("flyout host", flyoutHost, 1)
            flyout.close()
            return r
        }
    }
    QtObject {
        objectName: "case_29_beside_flyout_closes_it"
        property Item target: besideFlyout
        function setup() { flyout.open() }
        function check() { return (flyout.opened ? "the flyout stayed open" : "") || win.hits("beside flyout", besideFlyout, 1) }
    }
    QtObject {
        objectName: "case_30_under_closing_modal_refused"
        property Item target: underClosingModal
        function setup() { closingModal.open() }
        function check() {
            const r = (closingModal.opened ? "the modal popup stayed open" : "") || win.hits("under closing modal", underClosingModal, 0)
            closingModal.close()
            return r
        }
    }
}
