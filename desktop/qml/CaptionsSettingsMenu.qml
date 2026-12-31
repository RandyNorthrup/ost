// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "roving.mjs" as Roving

// Teams' caption settings menu (the caption window's gear, or "…" ▸ Open
// caption settings; measured on winpc, 2026-11-09), rows 32 tall with 2
// between and padding 4:
// - "Meeting spoken language" with the language (12/20, #616161) before a
//   20 px chevron 6 in; it opens the languages to the left;
// - a divider (6 above and below);
// - Caption styles (its 20 px glyph), the Caption styles pane;
// - "Position" with "At bottom" / "At top" and a chevron;
// - a divider;
// - "Always turn on captions" and "Filter profane words" with 40 x 20
//   switches 10 in from the right.
// By keyboard (TASK-0857) it is a menu, as MenuPopup's are: it takes the focus
// as it opens, on its first row (outlined when it was opened by keyboard, or
// once an arrow is used); Up and Down go round, Enter or Space presses;
// Enter, Space or Right on a row with a list opens it on the chosen one, where
// Up and Down go round, Enter or Space picks (the arrows alone don't: a pick
// closes the menu) and Left or Esc is back on the row; Esc gives the focus
// back and Tab goes on past what opened the menu.
Popup {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The meeting's spoken language code ("en-us") and its name.
    property string language: "en-us"
    property string languageName: qsTr("English (US)")
    /// [{code, name}] Teams' spoken languages.
    property var languages: []
    /// "Top" or "Bottom".
    property string position: "Bottom"
    property bool alwaysOn: false
    property bool filterProfanity: false
    signal languagePicked(string code)
    signal captionStyles()
    signal positionPicked(string position)
    signal alwaysOnToggled(bool on)
    signal filterProfanityToggled(bool on)

    padding: 4
    implicitWidth: Math.ceil(Math.max(
        6 + metrics.advanceWidth(qsTr("Meeting spoken language")) + 6 + small.advanceWidth(languageName) + 6 + 20 + 6,
        30 + metrics.advanceWidth(qsTr("Position")) + 6 + small.advanceWidth(positionName) + 6 + 20 + 6,
        6 + metrics.advanceWidth(qsTr("Always turn on captions")) + 10 + 40 + 10,
        30 + metrics.advanceWidth(qsTr("Caption styles")) + 6)) + 2 * padding
    background: FluentSurface { depth: 16; radius: 4 }
    FontMetrics { id: metrics; font.family: root.th.font; font.pixelSize: root.th.base }
    FontMetrics { id: small; font.family: root.th.font; font.pixelSize: 12 }
    readonly property string positionName: position === "Top" ? qsTr("At top") : qsTr("At bottom")
    onClosed: { languageMenu.close(); positionMenu.close() }
    focus: true
    /// The outline shows: the keyboard is in use.
    property bool ring: false
    /// A row's own key opens its list: the keyboard goes into it.
    property bool byKeys: false
    onAboutToShow: {
        const f = parent ? parent.Window.activeFocusItem : null
        ring = !!f && (f === parent || f.parent === parent)
        rows.current = null
        rows.lastIndex = -1
    }
    onOpened: rows.forceActiveFocus(Qt.TabFocusReason)
    function press(row) { byKeys = true; row.activated(); byKeys = false }
    /// Tab: on past what opened the menu (Shift+Tab: onto it).
    function tabOut(forward) {
        const w = contentItem.Window.window
        // (The lists first: each gives the focus back to its row.)
        languageMenu.close(); positionMenu.close(); close()
        const on = forward && w && w.activeFocusItem ? w.activeFocusItem.nextItemInFocusChain(true) : null
        if (on) on.forceActiveFocus(Qt.TabFocusReason)
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: !!parent && parent.activeFocus && root.ring
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: root.th.focusRing(over)
    }

    component Row32: Rectangle {
        id: r
        property string label
        property string icon: ""
        property string value: ""
        property bool chevron: false
        signal activated()
        signal hovered()
        width: parent.width; height: 32; radius: 4
        color: rh.hovered ? root.th.menuHover : "transparent"
        FluentIcon { visible: r.icon.length > 0; x: 6; y: 6; size: 20; name: r.icon; color: root.th.onFill(r, rh.hovered ? root.th.text : root.th.textStrong) }
        Text {
            x: r.icon.length > 0 ? 30 : 6; y: 6; height: 20
            verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: r.label
            font.family: root.th.font; font.pixelSize: root.th.base
            color: root.th.onFill(r, rh.hovered ? root.th.text : root.th.textStrong)
        }
        Text {
            visible: r.value.length > 0
            anchors.right: r.chevron ? chev.left : parent.right; anchors.rightMargin: 6
            y: 6; height: 20
            verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: r.value
            font.family: root.th.font; font.pixelSize: 12
            color: root.th.onFill(r, root.th.textSecondary)
        }
        FluentIcon { id: chev; visible: r.chevron; anchors.right: parent.right; anchors.rightMargin: 6; y: 6; size: 20; name: "chevron-right-20"; color: root.th.onFill(r, rh.hovered ? root.th.text : root.th.textStrong) }
        HoverHandler { id: rh; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) r.hovered() }
        TapHandler { onTapped: r.activated() }
        FocusOutline {}
        Accessible.onPressAction: root.press(r)
        Accessible.role: Accessible.MenuItem
        Accessible.name: r.value.length > 0 ? r.label + ", " + r.value : r.label
    }
    component SwitchRow32: Rectangle {
        id: s
        property string label
        property bool checked: false
        signal toggled()
        signal hovered()
        width: parent.width; height: 32; radius: 4
        color: sh.hovered ? root.th.menuHover : "transparent"
        Text {
            x: 6; y: 6; height: 20
            verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: s.label
            font.family: root.th.font; font.pixelSize: root.th.base
            color: root.th.onFill(s, sh.hovered ? root.th.text : root.th.textStrong)
        }
        Rectangle {
            anchors.right: parent.right; anchors.rightMargin: 10; y: 6
            width: 40; height: 20; radius: 10
            color: s.checked ? (sh.hovered ? root.th.brandHover : root.th.checkedFill) : "transparent"
            // (On in High contrast: an edge, as the row can be as light blue.)
            border.color: s.checked && !root.th.highContrast ? "transparent" : root.th.onFill(s, root.th.textSecondary)
            border.width: 0.67
            Rectangle {
                width: 14.4; height: 14.4; radius: 7.2
                anchors.verticalCenter: parent.verticalCenter
                x: (s.checked ? 20.67 : 0.67) + 9 - 7.2
                color: s.checked ? root.th.hc("white", "#000000") : root.th.onFill(s, root.th.textSecondary)
            }
        }
        HoverHandler { id: sh; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) s.hovered() }
        TapHandler { onTapped: s.toggled() }
        FocusOutline {}
        Accessible.onPressAction: s.toggled()
        Accessible.onToggleAction: s.toggled()
        Accessible.role: Accessible.CheckBox
        Accessible.name: s.label
        Accessible.checked: s.checked
    }
    component Divider: Item {
        width: parent.width; height: 8.67
        Rectangle { y: 4; x: -root.padding - 1; width: root.width + 2; height: root.th.tableBorder; color: root.th.divider }
    }

    contentItem: RovingColumn {
        id: rows
        readonly property int openKey: Application.layoutDirection === Qt.RightToLeft ? Qt.Key_Left : Qt.Key_Right
        items: [languageRow, stylesRow, positionRow, alwaysRow, profaneRow]
        wrap: true
        function openList(e) {
            const row = [languageRow, positionRow].find(r => r.activeFocus)
            e.accepted = !!row && e.key === openKey
            if (e.accepted) { root.ring = true; root.press(row) }
        }
        Keys.onRightPressed: e => openList(e)
        Keys.onLeftPressed: e => openList(e)
        // (Seen, not taken: the group moves on them.)
        Keys.onDownPressed: e => { root.ring = true; e.accepted = false }
        Keys.onUpPressed: e => { root.ring = true; e.accepted = false }
        Keys.onTabPressed: root.tabOut(true)
        Keys.onBacktabPressed: root.tabOut(false)
        spacing: 2
        Row32 {
            id: languageRow
            label: qsTr("Meeting spoken language"); value: root.languageName; chevron: true
            onHovered: { positionMenu.close(); root.openLanguages() }
            onActivated: root.openLanguages()
        }
        Divider {}
        Row32 {
            id: stylesRow
            label: qsTr("Caption styles"); icon: "caption-styles-20"
            onHovered: { languageMenu.close(); positionMenu.close() }
            onActivated: { root.close(); root.captionStyles() }
        }
        Row32 {
            id: positionRow
            label: qsTr("Position"); icon: "caption-position-20"; value: root.positionName; chevron: true
            onHovered: { languageMenu.close(); root.openPositions() }
            onActivated: root.openPositions()
        }
        Divider {}
        SwitchRow32 {
            id: alwaysRow
            label: qsTr("Always turn on captions"); checked: root.alwaysOn
            onHovered: { languageMenu.close(); positionMenu.close() }
            onToggled: root.alwaysOnToggled(!root.alwaysOn)
        }
        SwitchRow32 {
            id: profaneRow
            label: qsTr("Filter profane words"); checked: root.filterProfanity
            onHovered: { languageMenu.close(); positionMenu.close() }
            onToggled: root.filterProfanityToggled(!root.filterProfanity)
        }
    }

    // The pick-one lists open to the left, their surface overlapping ours by
    // 5 (as Teams' do), level with the row.
    // (Open already, a list keeps its rows: the pointer coming over its row
    // while the keyboard is in the list would make them anew under it.)
    function openLanguages() {
        if (languageMenu.opened) { languageMenu.openList(byKeys); return }
        const current = languages.find(l => l.code === language)
        languageMenu.items = (current ? [{ label: current.name, checked: true, code: current.code }] : [])
            .concat(languages.map(l => ({ label: l.name, checked: false, code: l.code })))
        languageMenu.x = -languageMenu.implicitWidth + 5 - root.padding
        languageMenu.y = languageRow.mapToItem(root.contentItem, 0, 0).y + 0.67
        languageMenu.openList(byKeys)
    }
    function openPositions() {
        if (positionMenu.opened) { positionMenu.openList(byKeys); return }
        positionMenu.items = [{ label: qsTr("At top"), checked: position === "Top" }, { label: qsTr("At bottom"), checked: position !== "Top" }]
        positionMenu.x = -positionMenu.implicitWidth + 5 - root.padding
        positionMenu.y = positionRow.mapToItem(root.contentItem, 0, 0).y
        positionMenu.openList(byKeys)
    }
    // A list by keyboard: RadioMenu draws its rows for the pointer; here they
    // take the focus, the outline on them, their keys read where they end up.
    component KeysRadioMenu: RadioMenu {
        id: list
        property bool byKeys: false
        property int at: 0
        focus: byKeys
        function openList(keys) {
            if (keys) { byKeys = true; at = Math.max(0, items.findIndex(i => i.checked)) }
            const reuse = opened
            open()
            if (keys && reuse) goTo(at)
        }
        onOpened: if (byKeys) goTo(at)
        onClosed: byKeys = false
        Component.onCompleted: contentItem.Keys.pressed.connect(list.keyPressed)
        /// Its rows, in order.
        function choiceRows() {
            const out = []
            const go = it => { if (it.Accessible.role === Accessible.RadioButton) out.push(it); else for (var c of it.children) go(c) }
            go(contentItem)
            return out
        }
        function goTo(i) {
            const row = choiceRows()[i]
            if (!row) return
            at = i
            listRing.parent = row
            row.forceActiveFocus(Qt.TabFocusReason)
        }
        function keyPressed(e) {
            e.accepted = true
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
                if (!e.isAutoRepeat) { const i = at; close(); picked(i) }
            } else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) root.tabOut(e.key === Qt.Key_Tab)
            else if (e.key === Qt.Key_Left || e.key === Qt.Key_Right) { if (e.key !== rows.openKey) close() }
            else {
                const to = Roving.gridStep(e.key, at, items.length, 1)
                if (to >= 0) goTo(to)
                else e.accepted = false
            }
        }
        FocusOutline { id: listRing }
        FocusFollow { view: list.contentItem as Flickable; margin: 0 }
    }
    KeysRadioMenu {
        id: languageMenu
        parent: root.contentItem
        dividerAfterFirst: true
        onPicked: i => { const code = items[i].code; root.close(); if (code !== root.language) root.languagePicked(code) }
    }
    KeysRadioMenu {
        id: positionMenu
        parent: root.contentItem
        onPicked: i => { root.close(); root.positionPicked(i === 0 ? "Top" : "Bottom") }
    }
}
