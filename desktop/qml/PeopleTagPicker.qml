// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick

import com.ost.desktop
import "focus_within.mjs" as FocusWithin
import "mark_key.mjs" as MarkKey
import "roving.mjs" as Roving

// Teams' people picker in its small dialogs (Fluent TagPicker, measured on
// winpc in Share someone's contact info and Add): a #F5F5F5 box, rounded 4,
// 12 in, a brand line under it while focused; picked people are white
// pills (a 24 px picture, the name, a dismiss); matches drop down under it.
// By keyboard (TASK-0857): the pills are one Tab stop, Left and Right along
// them, Enter or Space removing one and going on to the next; then the field,
// which keeps the focus while Up and Down go through the matches (a screen
// reader hears each), Enter picks one, and Esc or Tab closes them until more
// is typed.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    width: 368.7
    height: control.height
    property string placeholder: qsTr("Enter name")
    /// The people picked: [{mri, name}].
    property var picked: []
    /// MRIs not to offer (already in the chat).
    property var exclude: []
    readonly property string query: field.text.trim()
    readonly property var results: {
        if (query.length < 2 || !Backends.chat.peopleJson) return []
        const list = JSON.parse(Backends.chat.peopleJson)
        return list.map(p => ({ mri: Mri.work(p.id), name: p.name, sub: p.job_title || p.mail || "" }))
            .filter(p => !root.picked.some(x => x.mri === p.mri) && root.exclude.indexOf(p.mri) < 0)
    }
    /// Esc or Tab closed the matches; the arrows are in use on them.
    property bool closed: false
    property bool ring: false
    onQueryChanged: { marked = ""; closed = false; ring = false; if (query.length >= 2) Backends.chat.searchPeople(query) }
    /// The match the arrows went to (its MRI; mark_key.mjs): when more come
    /// in, the mark stays on that person, so that Enter doesn't pick whoever
    /// took the place; gone (-1), Enter only marks the first.
    property string marked: ""
    readonly property int current: marked ? MarkKey.at(results, marked, p => p.mri) : 0
    onCurrentChanged: if (current < 0) ring = false
    function enter() {
        const e = MarkKey.enter(results, marked, p => p.mri)
        if (!e) return
        if (e.take !== undefined) { pick(results[e.take]); return }
        marked = results[0].mri
        ring = true
        field.Accessible.announce(results[0].name)
    }
    function reset() { picked = []; field.text = ""; marked = "" }
    /// Taken out: the pills are made anew, and the keyboard goes on to the
    /// next one.
    function remove(i) {
        const at = tags.keysAt()
        picked = picked.filter((_, n) => n !== i)
        if (at >= 0) tags.focusChip(at)
    }
    function move(key) {
        const to = Roving.gridStep(key, current, results.length, 1)
        if (to < 0) return
        marked = results[to].mri
        ring = true
        field.Accessible.announce(results[to].name)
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
    function focusField() { field.forceActiveFocus() }
    function pick(p) {
        if (!p) return
        picked = picked.concat([{ mri: p.mri, name: p.name }])
        field.text = ""
        field.forceActiveFocus()
    }
    // The typed part bold, as Teams' picker shows it.
    function bold(s, q) {
        const t = String(s || "")
        const i = q ? t.toLowerCase().indexOf(q.toLowerCase()) : -1
        const esc = x => root.th.esc(x)
        if (i < 0) return esc(t)
        return esc(t.slice(0, i)) + "<b>" + esc(t.slice(i, i + q.length)) + "</b>" + esc(t.slice(i + q.length))
    }

    Rectangle {
        id: control
        width: parent.width
        height: root.picked.length > 0 ? 38.7 : 33.3
        radius: 4
        color: root.th.pick("#F5F5F5", "#1F1F1F", "#000000")
        Flow {
            id: tags
            x: 12.6; width: parent.width - 24
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            // The chips' keyboard group (a Flow, as RovingRow is for a Row);
            // the field is a stop of its own.
            property list<Item> items: [chipRep]
            property Item current: null
            property int lastIndex: -1
            activeFocusOnTab: root.picked.length > 0 || activeFocus
            onActiveFocusChanged: if (activeFocus) Roving.entered(tags)
            // keyboard-group: Left and Right go along the chips, Enter and Space remove one
            Keys.onPressed: e => { e.accepted = Roving.keyPressed(tags, e, Window.activeFocusItem, false, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
            /// The chip the keyboard is on, or -1.
            function keysAt() {
                for (let i = 0; i < chipRep.count; i++) if (FocusWithin.within(Window.activeFocusItem, chipRep.itemAt(i))) return i
                return -1
            }
            /// On chip `i`, or the last one; none left, on the field.
            function focusChip(i) { (chipRep.count > 0 ? chipRep.itemAt(Math.min(i, chipRep.count - 1)) : field).forceActiveFocus(Qt.TabFocusReason) }
            Repeater {
                id: chipRep
                model: root.picked
                Rectangle {
                    id: chip
                    required property var modelData
                    required property int index
                    width: 31 + nameText.implicitWidth + 4 + 19; height: 25.3; radius: height / 2
                    color: root.th.surface
                    Avatar { x: 1; anchors.verticalCenter: parent.verticalCenter; size: 24; name: parent.modelData.name; photoId: parent.modelData.mri }
                    Text { id: nameText; x: 33; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: parent.modelData.name; font.family: root.th.font; font.pixelSize: 14; color: root.th.textStrong }
                    FluentIcon { x: nameText.x + nameText.implicitWidth + 4; anchors.verticalCenter: parent.verticalCenter; name: "dismiss-12"; size: 12; color: root.th.textStrong }
                    TapHandler { onTapped: root.remove(chip.index) }
                    FocusOutline { radius: parent.height / 2 }
                    Accessible.onPressAction: root.remove(chip.index)
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Remove %1").arg(modelData.name)
                }
            }
            TextInput {
                id: field
                width: Math.max(80, tags.width - (root.picked.length ? 160 : 0))
                height: 32
                verticalAlignment: TextInput.AlignVCenter
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                selectByMouse: true
                activeFocusOnTab: true
                Text {
                    visible: !field.text && root.picked.length === 0
                    anchors.verticalCenter: parent.verticalCenter
                    textFormat: Text.PlainText
                    text: root.placeholder
                    font: field.font; color: root.th.pick("#424242", "#D6D6D6", "#FFFFFF")
                }
                Keys.onDownPressed: e => { if (matches.visible) root.move(e.key) }
                Keys.onUpPressed: e => { if (matches.visible) root.move(e.key) }
                Keys.onReturnPressed: e => { if (matches.visible && !e.isAutoRepeat) root.enter() }
                Keys.onEnterPressed: e => { if (matches.visible && !e.isAutoRepeat) root.enter() }
                // (Esc is the dialog's once they are closed.)
                Keys.onEscapePressed: e => { e.accepted = matches.visible; root.closed = true }
                Keys.onTabPressed: e => { root.closed = true; e.accepted = false }
                Keys.onBacktabPressed: e => { root.closed = true; e.accepted = false }
                Keys.onPressed: event => {
                    if (event.key === Qt.Key_Backspace && !field.text && root.picked.length) { root.picked = root.picked.slice(0, -1); event.accepted = true }
                }
                Accessible.role: Accessible.EditableText
                Accessible.name: root.placeholder
            }
        }
        Rectangle {
            visible: field.activeFocus
            anchors.bottom: parent.bottom; width: parent.width; height: 2
            color: root.th.brand
        }
    }
    // The matches: white, rounded 4, a menu shadow; rows 50 tall from 4 in,
    // 2 apart, the active one #F5F5F5.
    Item {
        id: matches
        // keyboard-group: the field's Up, Down, Enter and Esc go through the rows
        visible: root.results.length > 0 && !root.closed
        y: control.height
        width: root.width; height: 4 + root.results.length * 52 - 2 + 4
        z: 10
        FluentSurface { anchors.fill: parent; depth: 16; radius: 4; color: root.th.surface }
        Column {
            x: 4; y: 4; spacing: 2
            Repeater {
                model: root.results
                Rectangle {
                    id: hcFill1
                    required property var modelData
                    required property int index
                    width: 346.7; height: 50; radius: 4
                    color: index === root.current || rowHover.hovered ? root.th.pick("#F5F5F5", "#2E2E2E", "#1AEBFF") : "transparent"
                    Avatar { x: 12; y: 9; size: 32; name: parent.modelData.name; photoId: parent.modelData.mri }
                    Text { x: 60; y: 6.5; height: 20; verticalAlignment: Text.AlignVCenter; width: 280; elide: Text.ElideRight; textFormat: Text.StyledText; text: root.bold(parent.modelData.name, root.query); font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(hcFill1, root.th.pick("#424242", "#D6D6D6", "#FFFFFF")) }
                    Text { x: 60; y: 27.5; height: 16; verticalAlignment: Text.AlignVCenter; width: 280; elide: Text.ElideRight; textFormat: Text.StyledText; text: root.bold(parent.modelData.sub, root.query); font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(hcFill1, root.th.textSecondary) }
                    HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.pick(parent.modelData) }
                    FocusOutline { visible: root.ring && parent.index === root.current }
                    Accessible.selected: index === root.current
                    Accessible.role: Accessible.ListItem
                    Accessible.name: modelData.name
                }
            }
        }
    }
    function typeForTest(t) { field.text = t }
    function pickFirstForTest() { if (results.length) pick(results[0]) }
}
