// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "key_press.mjs" as KeyPress

// Fluent's Combobox with a search icon, as Teams' "Translate messages into
// this language" (measured on winpc 2026-11-14): 294 x 32, the outline
// dropdown's border and underline, a 16 px search icon 8 in, the value at
// 28 and the chevron 10 from the right. Opening it empties the field so you
// can type to filter; its listbox (Fluent's surface, padding 4, 340 tall)
// opens below, or above when there is no room, with 50 px options: the
// chosen one's check (16) 6 in, the name at 28 (14 px) over a second name
// (12 px, NeutralForeground2).
// By keyboard (TASK-0857), as Fluent's Combobox: the field is the Tab stop and
// keeps the focus; Down, Up, Enter or typing opens the list, on the chosen
// option or the first one found; Up and Down go through it, stopping at its
// ends (a screen reader hears each), Enter picks, Esc closes it and Tab closes
// it and goes on.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// [{key, label, sublabel}]
    property var options: []
    property string current: ""
    property string accessibleName: ""
    /// Shown (NeutralForeground2) while nothing is chosen.
    property string placeholder: ""
    property real listHeight: 340
    signal picked(string key)
    implicitWidth: 294; implicitHeight: 32

    readonly property var currentOption: options.find(o => o.key === current) || null
    readonly property var shown: {
        const q = field.text.trim().toLowerCase()
        if (!list.opened || q === "") return options
        return options.filter(o => o.label.toLowerCase().indexOf(q) >= 0 || (o.sublabel || "").toLowerCase().indexOf(q) >= 0)
    }

    /// The keyboard is in use on the options.
    property bool ring: false
    /// Open the list, emptied, or with what was just typed to filter it.
    function openList(typed) {
        if (list.opened) return
        ring = false
        // Below when it fits, else above (as Teams' listbox flips).
        const w = root.Window.window
        const below = root.mapToItem(null, 0, root.height).y
        list.y = (w && below + root.listHeight + 2 > w.height && root.mapToItem(null, 0, 0).y > root.listHeight + 2) ? -root.listHeight - 2 : root.height + 2
        if (!typed) field.text = ""
        list.open()
        field.forceActiveFocus()
    }

    function closeList() { list.close() }
    function openByKeys() { openList(); ring = true }
    function move(step) {
        if (!list.opened) { openByKeys(); return }
        if (!shown.length) return
        const to = Math.max(0, Math.min(view.currentIndex + step, shown.length - 1))
        view.currentIndex = to
        ring = true
        field.Accessible.announce(shown[to].label)
    }
    function chooseCurrent(e) {
        if (!KeyPress.acts(e)) return
        if (!list.opened) { openByKeys(); return }
        const o = shown[view.currentIndex]
        if (o) { picked(o.key); list.close() }
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: root.th.focusRing(over)
    }

    Rectangle {
        anchors.fill: parent; radius: 4
        color: root.th.surface
        border.color: !root.enabled ? root.th.pick("#E0E0E0", "#424242", "#FFFFFF") : hover.hovered ? root.th.strokeHover : root.th.stroke; border.width: 0.67
        Rectangle { anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: list.opened || field.activeFocus ? 2 : root.th.tableBorder; color: list.opened || field.activeFocus ? root.th.brand : root.enabled ? root.th.textSecondary : root.th.pick("#E0E0E0", "#424242", "#000000") }
        FluentIcon { x: 8; anchors.verticalCenter: parent.verticalCenter; name: "search-16"; size: 16; color: root.enabled ? root.th.text : root.th.disabled }
        TextInput {
            id: field
            x: 28; anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 28 - 40
            clip: true
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
            selectByMouse: true
            selectionColor: root.th.brand
            // (Tab reaches the box, as Fluent's Combobox input)
            activeFocusOnTab: root.enabled
            Accessible.role: Accessible.ComboBox
            Accessible.name: root.accessibleName
            Accessible.description: root.currentOption ? root.currentOption.label : ""
            onTextEdited: { root.openList(true); view.currentIndex = root.shown.length ? 0 : -1 }
            Keys.onDownPressed: root.move(1)
            Keys.onUpPressed: root.move(-1)
            Keys.onReturnPressed: e => root.chooseCurrent(e)
            Keys.onEnterPressed: e => root.chooseCurrent(e)
            // (Closed, Esc is the page's.)
            Keys.onEscapePressed: e => { e.accepted = list.opened; list.close() }
            Keys.onTabPressed: e => { list.close(); e.accepted = false }
            Keys.onBacktabPressed: e => { list.close(); e.accepted = false }
            // The chosen language while the list is shut.
            Text {
                visible: !list.opened && field.text === ""
                width: parent.width; elide: Text.ElideRight
                anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: root.currentOption ? root.currentOption.label : root.placeholder
                font: field.font; color: !root.enabled ? root.th.disabled : root.currentOption ? root.th.text : root.th.textSecondary
            }
        }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-20"; size: 20; color: root.enabled ? root.th.textSecondary : root.th.disabled }
        HoverHandler { id: hover; cursorShape: Qt.IBeamCursor }
        // keyboard: the field in it is the combobox, with the focus and the keys
        TapHandler { onTapped: list.opened ? list.close() : root.openList() }
    }
    Popup {
        id: list
        width: root.width
        height: root.listHeight
        padding: 4
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        onOpened: {
            const i = field.text !== "" ? (root.shown.length ? 0 : -1) : root.shown.findIndex(o => o.key === root.current)
            view.currentIndex = i
            view.positionViewAtIndex(Math.max(0, i), ListView.Center)
        }
        onClosed: field.text = ""
        contentItem: ListView {
            id: view
            clip: true
            model: root.shown
            boundsBehavior: Flickable.StopAtBounds
            // keyboard-group: the field's Up, Down, Enter and Esc go through the options
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                id: opt
                required property var modelData
                required property int index
                width: view.width; height: 50; radius: 4
                color: optHover.hovered || view.currentIndex === index ? root.th.menuHover : "transparent"
                FluentIcon { visible: opt.modelData.key === root.current; x: 6; anchors.verticalCenter: parent.verticalCenter; name: "checkmark-16"; size: 16; color: root.th.onFill(opt, root.th.text) }
                Column {
                    x: 28; y: 6; width: parent.width - 36
                    spacing: 2
                    Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: opt.modelData.label; font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.onFill(opt, root.th.text) }
                    Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: opt.modelData.sublabel || ""; font.family: root.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight; color: root.th.onFill(opt, root.th.textSecondary) }
                }
                HoverHandler { id: optHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { root.picked(opt.modelData.key); list.close() } }
                FocusOutline { visible: root.ring && view.currentIndex === opt.index }
                Accessible.selected: view.currentIndex === index
                Accessible.role: Accessible.ListItem
                Accessible.name: opt.modelData.label + ", " + (opt.modelData.sublabel || "")
            }
        }
    }
}
