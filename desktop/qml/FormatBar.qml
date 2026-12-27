pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import "roving.mjs" as Roving

// Teams' formatting bar (simplified-formatting-toolbar, measured on winpc):
// 43 tall; 32 px buttons from x 6, y 9; groups split by a divider in a
// 9 px gap (Teams desktop 26304/26334; 8.7 on winpc's web client); what doesn't fit goes into More options (newMessageCommands-
// more-options), taken from the end, with no divider before the button;
// Discard (or Cancel when editing) at the end. Highlight, font colour and
// font size open Teams' popups above their button; Insert link its link
// popover; Rich style its Heading 1-3 / Paragraph menu.
Item {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    height: 43
    /// What applies at the cursor (RichText.state).
    property var st: ({})
    property bool editing: false
    /// The channel post composer's bar (measured): Announcement after Code
    /// block, no Discard, the whole 490 for the buttons.
    property bool post: false
    /// (A post's edit has no Announcement, measured 2026-11-24.)
    property bool announcementButton: true
    /// Discard at the end (not in Teams' share dialog's bar, which keeps
    /// the same 458 for its buttons).
    property bool discard: true
    /// The selected text (Insert link's Text to display).
    property string selectedText: ""
    signal command(string op, string arg)
    signal announcementToggled()
    signal discardRequested()
    signal undoRequested()
    signal redoRequested()

    // The keyboard (TASK-0857). Teams' bar is a toolbar named "Message
    // formatting": one Tab stop, Left / Right along its buttons and More
    // options; Esc out of More options' menu puts the focus back on More
    // options; Discard is in a toolbar of its own, where Shift+Tab from the
    // message box lands (Teams 26334 on testpc1, test-infra's compose
    // readings: the walk of 2026-12-25 ~13:00 UTC, the caret in a code
    // block; compose3's of 12-26, the bar's 24 controls without Discard).
    // Each button shows Fluent's focus
    // outline. What Teams' bar wasn't measured doing is a switch each, set as
    // Fluent's toolbars and as the compose toolbar's measured walk do it:
    /// Home and End go to the first and the last button.
    property bool keysHomeEnd: true
    /// Past the last button the arrows go round to the first, and back.
    property bool keysWrap: false
    /// Discard is one of the bar's arrow stops (false, as measured: a Tab
    /// stop of its own, after the bar's).
    property bool discardInGroup: false
    /// A button's tooltip shows while it has the keyboard's focus, as Teams'
    /// More options after its menu's Esc (BarButton).
    property bool tipsOnFocus: true
    /// Enter or Space on a button that acts (Bold): the focus stays on it.
    /// False: it goes where a click sends it, the message box (a click on
    /// Increase indent leaves the focus in Teams' box, measured).
    property bool keysKeepFocus: false
    /// A pick in a menu or picker the keyboard opened: the focus goes back to
    /// the bar's button. False: where the pick sends it, the message box.
    property bool pickKeepsFocus: false
    /// The bar's button whose Enter or Space opened the popup up now.
    property Item keyOpener: null

    readonly property string styleName: st.heading === 1 ? qsTr("Heading 1") : st.heading === 2 ? qsTr("Heading 2") : st.heading === 3 ? qsTr("Heading 3") : qsTr("Paragraph")
    /// Another bar's groups (the Events form's description: Bold, Italic,
    /// Underline | highlight, colour, size, clear | indents, lists | link).
    property var custom: null
    readonly property var groups: {
        if (custom) return custom
        const g = baseGroups.slice()
        if (post && announcementButton) g.splice(4, 0, [{ k: "announcement", icon: "fmt-announcement", label: qsTr("Announcement") }])
        return g
    }
    readonly property var baseGroups: [
        [{ k: "bold", icon: "fmt-bold", label: qsTr("Bold"), on: !!st.bold }, { k: "italic", icon: "fmt-italic", label: qsTr("Italic"), on: !!st.italic },
         { k: "underline", icon: "fmt-underline", label: qsTr("Underline"), on: !!st.underline }, { k: "strike", icon: "fmt-strike", label: qsTr("Strikethrough"), on: !!st.strike }],
        [{ k: "ul", icon: "fmt-bullets", label: qsTr("Bulleted list"), on: st.list === "ul" }, { k: "ol", icon: "fmt-numbers", label: qsTr("Numbered list"), on: st.list === "ol" }],
        [{ k: "highlight", icon: "fmt-highlight", label: qsTr("Text highlight color"), popup: true }, { k: "color", icon: "fmt-font-color", label: qsTr("Font color"), popup: true },
         { k: "size", icon: "fmt-font-size", label: qsTr("Font size"), popup: true }],
        [{ k: "quote", icon: "fmt-quote", label: qsTr("Quote"), on: !!st.quote }, { k: "link", icon: "fmt-link", label: qsTr("Insert link"), popup: true },
         { k: "codeblock", icon: "fmt-code-block", label: qsTr("Code block"), on: !!st.codeBlock }],
        [{ k: "rich", icon: "fmt-rich-style", label: root.styleName, wide: true, popup: true, menuLabel: root.styleName },
         { k: "code", icon: "fmt-inline-code", label: qsTr("Code"), menuLabel: qsTr("%1 (%2)").arg(qsTr("Code")).arg("Ctrl+Shift+C"), on: !!st.code },
         { k: "clear", icon: "fmt-clear-format", label: qsTr("Clear all formatting") }],
        [{ k: "outdent", icon: "fmt-outdent", label: qsTr("Decrease indent") }, { k: "indent", icon: "fmt-indent", label: qsTr("Increase indent") }],
        [{ k: "hr", icon: "fmt-rule", label: qsTr("Insert horizontal rule") }],
        [{ k: "table", icon: "fmt-table", label: qsTr("Insert table"), popup: true },
         { k: "tableInsert", icon: "fmt-table-insert", label: qsTr("Insert column or row"), popup: true },
         { k: "tableDelete", icon: "fmt-table-delete", label: qsTr("Delete column, row, or table"), popup: true }],
        [{ k: "undo", icon: "fmt-undo", label: qsTr("Undo typing") }, { k: "redo", icon: "fmt-redo", label: qsTr("Repeat typing") }]
    ]
    // Teams' toolbar slot: the bar is a flex row whose column gap is
    // calc(100% − 49rem) from 640 wide (38.5rem from 480, 28rem from 240;
    // rem = 10 px), so the buttons get 490 − 32 (Discard) = 458 at 640 and
    // up (measured on winpc: 458 at 746.7).
    // The tiers follow the conversation's width, not the box's (at 1280
    // with the threads pane open Teams' 468 px box in a 532 px
    // conversation keeps Highlight, Font color and Font size).
    property real tierWidth: width
    readonly property real slot: Math.min(tierWidth >= 640 ? 490 : tierWidth >= 480 ? 385 : 280, width) - (post ? 0 : 32)
    // [{item, group, x, divider, glyph}] shown, and the groups (lists of items) that go to
    // More options.
    readonly property var layout: {
        const shown = [], over = []
        let x = 6, full = false
        for (let g = 0; g < groups.length; g++) {
            const left = []
            for (let i = 0; i < groups[g].length; i++) {
                const it = groups[g][i]
                const w = it.wide ? 100 : 32
                const gap = i === 0 && g > 0 && !full ? 9 : 0
                const more = g < groups.length - 1 || i < groups[g].length - 1 ? 32 : 0
                if (!full && x + gap + w + more <= 6 + slot) {
                    shown.push({ item: it, group: g, x: x + gap, divider: gap > 0, glyph: it.wide ? 20 : root.glyphSize(it.icon) })
                    x += gap + w
                } else {
                    full = true
                    left.push(it)
                }
            }
            if (left.length) over.push(left)
        }
        return { shown: shown, over: over, moreX: x }
    }

    /// A button's glyph size, as Teams desktop draws them (TASK-0703;
    /// measured on 26304 and 26334): the fmt- icons cut to the 16 px middle
    /// of Fluent's 20 px grid (viewBox 2 2 16 16) at 16, Text highlight
    /// color's whole 20 px grid at 18, and the other whole-grid icons (Code
    /// block, Announcement, the table ones) at 20, so every glyph is drawn
    /// at Teams' own scale.
    function glyphSize(icon) {
        if (icon === "fmt-highlight") return 18
        return ["fmt-code-block", "fmt-announcement", "fmt-announcement-filled", "fmt-rich-style", "fmt-table-insert", "fmt-table-delete"].indexOf(icon) >= 0 ? 20 : 16
    }
    /// Insert link from a shortcut (Teams + Slack's Ctrl+E): under the
    /// bar's own button when it shows, else under the compose box.
    function showLink(anchor) { link.show(anchor, false) }
    /// Ctrl+K (Teams web 2026-12-09): over the bar's Insert link button
    /// when the bar shows it (false when it doesn't).
    function showLinkOnBar() {
        if (!visible) return false
        const i = layout.shown.findIndex(s => s.item.k === "link")
        if (i < 0) return false
        const it = barRepeater.itemAt(i)
        if (!it) return false
        link.showAt(it, it.width - 16, 0, false)
        return true
    }
    /// The link popover centred on (cx, top) of `item`, its bottom there.
    function showLinkAt(item, cx, top) { link.showAt(item, cx, top, false) }
    /// A button's action: a click, or Enter or Space on it (`byKeys`: the
    /// popup it opens takes the focus, see keysKeepFocus).
    function act(it, button, byKeys) {
        if (it.popup) {
            if (byKeys) root.keyOpener = button
            if (it.k === "highlight") colors.show(button, true, byKeys)
            else if (it.k === "color") colors.show(button, false, byKeys)
            else if (it.k === "size") sizes.show(button, byKeys)
            else if (it.k === "link") link.show(button, byKeys)
            else if (it.k === "rich") styles.show(button, false, byKeys)
            else if (it.k.startsWith("table")) root.tableAt(it.k, button, byKeys)
            return
        }
        if (it.k === "announcement") root.announcementToggled()
        else if (it.k === "undo") root.undoRequested()
        else if (it.k === "redo") root.redoRequested()
        else root.command(it.k === "quote" ? "quote" : it.k, "")
        if (byKeys) root.keysDone(button, root.keysKeepFocus)
    }
    /// After the keyboard acted: the focus back on `button` when `keep` (the
    /// host's command may have sent it to the message box meanwhile).
    function keysDone(button, keep) {
        if (!keep || !button) return
        Qt.callLater(() => { if (button.visible) button.forceActiveFocus(Qt.OtherFocusReason) })
    }
    /// A Repeater's shown items, in order.
    function itemsOf(rep) {
        const out = []
        for (let i = 0; i < rep.count; i++) {
            const it = rep.itemAt(i)
            if (it && it.visible) out.push(it)
        }
        return out
    }
    /// A popup's stops by keyboard (Fluent's menus and pickers; roving.mjs's
    /// gridStep): the arrows move the focus, Enter or Space activate the
    /// focused stop (its activate(true)), Esc, Tab or Shift+Tab close the
    /// popup (the focus back on what opened it); `cols` more than 1 is a grid after
    /// `lead` stops of a row each. Whether the key was taken.
    function popupKeys(e, popup, stops, cols, lead) {
        if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return false
        if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab || e.key === Qt.Key_Escape) { popup.close(); return true }
        const at = stops.findIndex(s => s.activeFocus)
        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
            if (at < 0) return false
            if (!e.isAutoRepeat) stops[at].activate(true)
            return true
        }
        const n = Roving.gridStep(e.key, at, stops.length, cols, lead)
        if (n < 0) return false
        stops[n].forceActiveFocus(Qt.TabFocusReason)
        return true
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px, radius 4) on what has
    // the focus: an item of the bar or of its popups only gets it from the
    // keyboard, or back from a popup the keyboard opened.
    component Ring: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2
        border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }
    // A popup of the bar's: opened by keyboard it takes the focus (show()
    // puts it on its first stop), and closing gives it back to the item that
    // had it, the button that opened it (Esc out of More options: on More
    // options, as Teams'). Qt's Popup does that itself (drill d1,
    // 2026-12-26: a hand-back of our own taken out, every Esc test still
    // passed). Opened by the mouse it takes none, the message box keeping
    // it and its selection.
    component KeyPopup: Popup {
        property bool byKeys: false
        parent: Overlay.overlay
        padding: 0
        focus: byKeys
        onClosed: byKeys = false
    }

    // The buttons, More options and Discard: the bar's keyboard group. Each
    // slot holds its group's divider and its button, so the slots sit end
    // to end from x 6 (the layout's x) and a Row lays them out as before;
    // Discard keeps its place at the end.
    RovingRow {
        id: barRow
        objectName: "formatBarGroup"
        x: 6; y: 9; height: 32
        items: root.discardInGroup ? [barRepeater, moreBtn, discardBtn] : [barRepeater, moreBtn]
        wrap: root.keysWrap
        homeEnd: root.keysHomeEnd
        Accessible.role: Accessible.ToolBar
        Accessible.name: qsTr("Message formatting")
        Repeater {
            id: barRepeater
            model: root.layout.shown
            // (A focus scope: the arrows give it the focus, its button takes it.)
            FocusScope {
                id: slotItem
                required property var modelData
                width: (modelData.divider ? 9 : 0) + (modelData.item.wide ? 100 : 32); height: 32
                Rectangle { visible: slotItem.modelData.divider; x: 4; y: 6; width: 1; height: 20; color: root.th.stroke }
                Rectangle {
                    id: btn
                    objectName: "formatButton_" + slotItem.modelData.item.k
                    focus: true
                    x: slotItem.modelData.divider ? 9 : 0
                    width: slotItem.modelData.item.wide ? 100 : 32; height: 32; radius: 4
                    readonly property bool on: !!slotItem.modelData.item.on
                    color: "transparent"
                    FluentIcon {
                        x: slotItem.modelData.item.wide ? 6 : (32 - size) / 2; anchors.verticalCenter: parent.verticalCenter; size: slotItem.modelData.glyph
                        name: slotItem.modelData.item.icon
                        color: hover.hovered || btn.on ? root.th.brand : root.th.textStrong
                    }
                    Text {
                        visible: !!slotItem.modelData.item.wide
                        x: 30; anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: slotItem.modelData.item.label
                        font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                    }
                    Ring {}
                    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.act(slotItem.modelData.item, btn, false) }
                    ToolTip {
                        visible: (hover.hovered || root.tipsOnFocus && btn.activeFocus) && !slotItem.modelData.item.wide; delay: 500
                        y: -height - 4; padding: 8
                        background: FluentSurface { depth: 16; radius: 4 }
                        contentItem: Text { textFormat: Text.PlainText; text: slotItem.modelData.item.label; font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
                    }
                    Accessible.role: Accessible.Button
                    Accessible.name: slotItem.modelData.item.label
                    Accessible.checkable: slotItem.modelData.item.on !== undefined
                    Accessible.checked: on
                    // Enter or Space on it (the group presses it), or a
                    // screen reader's press.
                    Accessible.onPressAction: root.act(slotItem.modelData.item, btn, true)
                }
            }
        }
        // More options.
        Rectangle {
            id: moreBtn
            objectName: "formatMore"
            visible: root.layout.over.length > 0
            width: 32; height: 32; radius: 4
            color: "transparent"
            FluentIcon { anchors.centerIn: parent; size: 16; name: "fmt-more"; color: moreHover.hovered || overflow.opened ? root.th.brand : root.th.textStrong }
            Ring {}
            HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: overflow.show(false) }
            ToolTip {
                visible: root.tipsOnFocus && moreBtn.activeFocus && !overflow.opened; delay: 500
                y: -height - 4; padding: 8
                background: FluentSurface { depth: 16; radius: 4 }
                contentItem: Text { textFormat: Text.PlainText; text: qsTr("More options"); font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
            }
            // A button that opens a menu (Teams: aria-haspopup=menu): Qt passes
            // ButtonMenu on to AT-SPI as a push button menu (TASK-1206). The
            // buttons that open a dialog stay buttons: ButtonDropDown reaches
            // AT-SPI as the same push button, only named "button with drop
            // down", and QML can't set the has-popup state.
            Accessible.role: Accessible.ButtonMenu
            Accessible.name: qsTr("More options")
            Accessible.onPressAction: overflow.show(true)
        }
        // (Discard's place at the bar's end: 6 in from the right.)
        Item {
            visible: discardBtn.visible
            width: Math.max(0, root.width - 6 - 32 - barRow.x - (root.layout.moreX - 6) - (moreBtn.visible ? 32 : 0)); height: 32
        }
        // Discard draft (Cancel when editing).
        Rectangle {
            id: discardBtn
            objectName: "formatDiscard"
            visible: !root.post && root.discard
            activeFocusOnTab: !root.discardInGroup  // focus-stop: fixed per bar; a RovingRow's is never a stop
            width: 32; height: 32; radius: 4
            color: "transparent"
            FluentIcon { anchors.centerIn: parent; size: root.editing ? 20 : 16; name: root.editing ? "dismiss-20" : "fmt-discard"; color: discardHover.hovered ? root.th.brand : root.th.textStrong }
            Ring {}
            HoverHandler { id: discardHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.discardRequested() }
            // (Its own keys for when it's a Tab stop of its own.)
            Keys.onPressed: e => {
                if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
                if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { e.accepted = true; if (!e.isAutoRepeat) root.discardRequested() }
            }
            ToolTip {
                visible: root.tipsOnFocus && discardBtn.activeFocus; delay: 500
                y: -height - 4; padding: 8
                background: FluentSurface { depth: 16; radius: 4 }
                contentItem: Text { textFormat: Text.PlainText; text: discardBtn.Accessible.name; font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
            }
            Accessible.role: Accessible.Button
            Accessible.name: root.editing ? qsTr("Cancel") : qsTr("Discard")
            Accessible.onPressAction: root.discardRequested()
        }
    }

    // The overflow menu: 247 wide, 8 above and below; 32 px rows (Rich
    // style 34.3), a 16 px icon at 15.7 and the label at 41.7 (14/20);
    // groups split by dividers (16.7).
    // By keyboard (Fluent's menu): it opens on its first row; Down / Up go
    // round, Home / End, Enter or Space pick, Right opens Rich style's menu
    // beside its row; Esc closes it, the focus back on More options.
    KeyPopup {
        id: overflow
        width: 247
        height: Math.min(306, menuCol.height + 16)
        // (Its rows are made the first time it shows: TASK-0484.)
        property bool built: false
        // Measured: its left at the button's, its bottom at the button's top.
        function show(keys) {
            built = true
            const p = moreBtn.mapToItem(Overlay.overlay, 0, 0)
            x = Math.max(8, Math.min(Overlay.overlay.width - width - 8, p.x))
            y = Math.max(8, p.y - height)
            byKeys = !!keys
            if (keys) root.keyOpener = moreBtn
            open()
            if (keys) { const s = stops(); if (s.length) s[0].forceActiveFocus(Qt.TabFocusReason) }
        }
        /// Its rows, in order, across its groups (the Column lays out its
        /// children in that order).
        function stops() {
            const out = []
            for (const g of menuCol.children) {
                for (const r of g.children) {
                    if (r.visible && r.Accessible.role === Accessible.MenuItem) out.push(r)
                }
            }
            return out
        }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        Flickable {
            id: overFlick
            anchors.fill: parent; anchors.topMargin: 8; anchors.bottomMargin: 8
            contentHeight: menuCol.height; clip: true
            // keyboard-group: the menu's rows (popupKeys: Down / Up, Home / End, Enter / Space; Right on Rich style)
            focus: true
            Keys.onPressed: e => {
                const s = overflow.stops(), at = s.findIndex(r => r.activeFocus)
                if (e.key === Qt.Key_Right && !(e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) && at >= 0 && s[at].modelData.k === "rich") { e.accepted = true; s[at].activate(true); return }
                e.accepted = root.popupKeys(e, overflow, s, 1, 0)
            }
            /// The focused row in view.
            function reveal(row) {
                const y = row.mapToItem(menuCol, 0, 0).y
                if (y < contentY) contentY = y
                else if (y + row.height > contentY + height) contentY = y + row.height - height
            }
            Column {
                id: menuCol
                width: 247
                Repeater {
                    model: overflow.built ? root.layout.over : []
                    Column {
                        id: grp
                        required property var modelData
                        required property int index
                        Item {
                            visible: grp.index > 0
                            width: 247; height: 16.7
                            Rectangle { x: 0; y: 8; width: 247; height: 1; color: root.th.stroke }
                        }
                        Repeater {
                            model: grp.modelData
                            Rectangle {
                                id: row
                                required property var modelData
                                width: 245.3; x: 0.7
                                height: modelData.wide ? 34.3 : 32
                                color: rowHover.hovered || row.activeFocus ? root.th.menuHover : "transparent"
                                onActiveFocusChanged: if (activeFocus) overFlick.reveal(row)
                                function activate(keys) {
                                    if (row.modelData.k === "rich") { styles.show(row, true, keys); return }
                                    // The table items open beside their row, the menu
                                    // staying open as in Teams.
                                    if (row.modelData.k.startsWith("table")) { root.tableAt(row.modelData.k, row, keys); return }
                                    overflow.close()
                                    root.act(row.modelData, moreBtn, keys)
                                }
                                FluentIcon {
                                    x: 15.7; anchors.verticalCenter: parent.verticalCenter
                                    size: row.modelData.wide ? 20 : 16
                                    name: row.modelData.icon
                                    color: root.th.onFill(row, row.modelData.on ? root.th.brand : root.th.textStrong)
                                }
                                Text {
                                    x: row.modelData.wide ? 45.7 : 41.7; anchors.verticalCenter: parent.verticalCenter
                                    textFormat: Text.PlainText
                                    text: row.modelData.menuLabel || row.modelData.label
                                    font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(row, root.th.text)
                                }
                                Ring {}
                                HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
                                TapHandler { onTapped: row.activate(false) }
                                Accessible.role: Accessible.MenuItem
                                Accessible.name: row.modelData.menuLabel || row.modelData.label
                                Accessible.onPressAction: row.activate(true)
                            }
                        }
                    }
                }
            }
        }
    }

    // Insert table opens the grid under its item (15.33 in); Insert column
    // or row and Delete column, row, or table open their menus centred on
    // the item, 9 above it (measured on winpc 2026-11-12).
    function tableAt(k, anchor, keys) {
        const p = anchor.mapToItem(Overlay.overlay, 0, 0)
        if (k === "table") { tableGrid.showAt(p.x + 15.33, p.y + anchor.height, keys); return }
        const insert = k === "tableInsert"
        tableMenu.op = insert ? ["table-col-right", "table-col-left", "table-row-above", "table-row-below"] : ["table-del-col", "table-del-row", "table-del"]
        tableMenu.items = insert
            ? [{ label: qsTr("Insert column to the right") }, { label: qsTr("Insert column to the left") }, { label: qsTr("Insert row above") }, { label: qsTr("Insert row below") }]
            : [{ label: qsTr("Delete column") }, { label: qsTr("Delete row") }, { label: qsTr("Delete table") }]
        // (By keyboard its outline shows and Esc gives the focus back to
        // the item that opened it; MenuPopup takes the focus either way.)
        tableMenu.opener = keys ? anchor : null
        tableMenu.open()
        if (keys) tableMenu.focusRing = true
        tableMenu.x = p.x + anchor.width / 2 - tableMenu.width / 2
        tableMenu.y = Math.max(8, p.y - 9 - tableMenu.height)
    }
    // Fluent menus (32 px rows, 2 apart, padding 4, no icons; Teams'
    // measured 174 and 106 wide from their labels).
    MenuPopup {
        id: tableMenu
        parent: Overlay.overlay
        property var op: []
        onPicked: i => {
            const keys = focusRing
            overflow.close(); root.command(op[i], "")
            if (keys) root.keysDone(root.keyOpener, root.pickKeepsFocus)
        }
    }
    // Insert table's grid (Teams': 201.33 wide, padding 16, white, radius 4):
    // "Insert {columns}x{rows} table" (14 px #242424), then 7 x 5 cells of
    // 24 px from 16.67, 36.67; those up to the pointer #5B5FC7 with a white
    // hairline, the rest white with a #424242 one. Teams' "Allow edits" (a
    // Loop table) is left out until Loop components exist (TASK-0085).
    // By keyboard: on the 1 x 1 cell; the arrows move the corner of the
    // table being picked, Enter or Space inserts it.
    KeyPopup {
        id: tableGrid
        width: 201.33; height: 36.67 + 5 * 24 + 16
        property int cols: 1
        property int rows: 1
        function showAt(px, py, keys) {
            cols = 1; rows = 1
            x = Math.max(8, Math.min(Overlay.overlay.width - width - 8, px))
            y = Math.max(8, Math.min(Overlay.overlay.height - height - 8, py))
            byKeys = !!keys
            open()
            if (keys) { const s = root.itemsOf(cellRep); if (s.length) s[0].forceActiveFocus(Qt.TabFocusReason) }
        }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        Text {
            x: 31.67; y: 16.67 - 2
            textFormat: Text.PlainText
            text: qsTr("Insert %1x%2 table").arg(tableGrid.cols).arg(tableGrid.rows)
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
        }
        Grid {
            x: 16.67; y: 36.67; columns: 7
            // keyboard-group: the grid's cells (popupKeys: the arrows, Home / End, Enter / Space)
            focus: true
            Keys.onPressed: e => { e.accepted = root.popupKeys(e, tableGrid, root.itemsOf(cellRep), 7, 0) }
            Repeater {
                id: cellRep
                model: tableGrid.visible ? 35 : 0
                Rectangle {
                    id: cell
                    required property int index
                    readonly property int c: index % 7 + 1
                    readonly property int r: Math.floor(index / 7) + 1
                    readonly property bool on: c <= tableGrid.cols && r <= tableGrid.rows
                    width: 24; height: 24
                    color: on ? root.th.brand : root.th.surface
                    border.width: activeFocus ? 2 : 0.67; border.color: activeFocus ? root.th.pick("#000000", "#FFFFFF", "#FFFFFF") : on ? "white" : root.th.pick("#424242", "#ADADAD", "#FFFFFF")
                    onActiveFocusChanged: if (activeFocus) { tableGrid.cols = c; tableGrid.rows = r }
                    function activate(keys) {
                        tableGrid.close(); overflow.close(); root.command("table", cell.c + "x" + cell.r)
                        if (keys) root.keysDone(root.keyOpener, root.pickKeepsFocus)
                    }
                    HoverHandler { cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) { tableGrid.cols = cell.c; tableGrid.rows = cell.r } }
                    TapHandler { onTapped: cell.activate(false) }
                    Accessible.role: Accessible.MenuItem
                    Accessible.name: qsTr("Insert %1 by %2 table").arg(c).arg(r)
                    Accessible.onPressAction: cell.activate(true)
                }
            }
        }
    }

    // Highlight / Font color: 125.3 x 101.7 over the button; "No highlight"
    // or "Automatic" (100 x 24.3), then eight 16 px swatches, 28 apart.
    // By keyboard: on No highlight (Automatic); Down to the swatches, the
    // arrows across them, Enter or Space picks.
    KeyPopup {
        id: colors
        property bool highlight: true
        width: 125.3; height: 101.7
        readonly property var swatches: highlight
            ? [["#DF9299", qsTr("Kobi red")], ["#F4A593", qsTr("Rose bud")], ["#FDD472", qsTr("Goldenrod")], ["#E5F18F", qsTr("Primrose")],
               ["#82CDA8", qsTr("Mantis")], ["#9DD9DB", qsTr("Regent St. blue")], ["#C7D4E8", qsTr("Periwinkle gray")], ["#EBD3E1", qsTr("Pale rose")]]
            : [["#B6424C", qsTr("Red")], ["#CD5937", qsTr("Tuscan orange")], ["#FDC030", qsTr("Sunglow")], ["#BDCB4C", qsTr("Pear")],
               ["#2B9B62", qsTr("Eucalyptus")], ["#37797B", qsTr("Faded jade")], ["#1E53A3", qsTr("Fun blue")], ["#A5397A", qsTr("Tyrian purple")]]
        function show(button, hl, keys) {
            highlight = hl
            const p = button.mapToItem(Overlay.overlay, button.width / 2, 0)
            x = p.x - width / 2; y = p.y - height
            byKeys = !!keys
            open()
            if (keys) hcFill1.forceActiveFocus(Qt.TabFocusReason)
        }
        function stops() { return [hcFill1].concat(root.itemsOf(swatchRep)) }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        // keyboard-group: No highlight and the swatches (popupKeys: the arrows, Home / End, Enter / Space)
        Item {
            anchors.fill: parent
            focus: true
            Keys.onPressed: e => { e.accepted = root.popupKeys(e, colors, colors.stops(), 4, 1) }
            Rectangle {
                id: hcFill1
                x: 12.7; y: 8.7; width: 100; height: 24.3; radius: 4
                color: noneHover.hovered || activeFocus ? root.th.menuHover : root.th.surface
                border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 0.67
                Text { anchors.centerIn: parent; text: colors.highlight ? qsTr("No highlight") : qsTr("Automatic"); font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(hcFill1, root.th.text) }
                function activate(keys) {
                    colors.close(); root.command(colors.highlight ? "bg" : "fg", "")
                    if (keys) root.keysDone(root.keyOpener, root.pickKeepsFocus)
                }
                Ring {}
                HoverHandler { id: noneHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: hcFill1.activate(false) }
                Accessible.role: Accessible.Button
                Accessible.name: colors.highlight ? qsTr("No highlight") : qsTr("Automatic")
                Accessible.onPressAction: hcFill1.activate(true)
            }
            Repeater {
                id: swatchRep
                model: colors.visible ? colors.swatches : []
                Rectangle {
                    id: swatch
                    required property var modelData
                    required property int index
                    x: 12.7 + (index % 4) * 28; y: 45 + Math.floor(index / 4) * 28
                    width: 16; height: 16; radius: 4
                    color: modelData[0]
                    border.color: "#33252424"; border.width: 0.67
                    function activate(keys) {
                        colors.close(); root.command(colors.highlight ? "bg" : "fg", swatch.modelData[0])
                        if (keys) root.keysDone(root.keyOpener, root.pickKeepsFocus)
                    }
                    // (The outline 2 px outside the 16 px swatch.)
                    Rectangle {
                        visible: swatch.activeFocus
                        x: -4; y: -4; width: 24; height: 24; radius: 6
                        color: "transparent"; border.width: 2
                        border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
                    }
                    HoverHandler { id: swHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: swatch.activate(false) }
                    ToolTip.visible: swHover.hovered || root.tipsOnFocus && swatch.activeFocus
                    ToolTip.text: modelData[1]
                    Accessible.role: Accessible.CheckBox
                    Accessible.name: modelData[1]
                    Accessible.onPressAction: swatch.activate(true)
                }
            }
        }
    }

    // Font size (compose-font-size): 104.8 wide, 8/4 in; Large, Medium,
    // Small rows 91.5 x 28, 32 apart, the label at 12.
    // By keyboard: on Large; Down / Up go round, Enter or Space picks.
    KeyPopup {
        id: sizes
        width: 104.8; height: 113.3
        function show(button, keys) {
            const p = button.mapToItem(Overlay.overlay, button.width / 2, 0)
            x = p.x - width / 2; y = p.y - height
            byKeys = !!keys
            open()
            if (keys) { const s = root.itemsOf(sizeRep); if (s.length) s[0].forceActiveFocus(Qt.TabFocusReason) }
        }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        // keyboard-group: the sizes (popupKeys: Down / Up, Home / End, Enter / Space)
        Item {
            anchors.fill: parent
            focus: true
            Keys.onPressed: e => { e.accepted = root.popupKeys(e, sizes, root.itemsOf(sizeRep), 1, 0) }
            Repeater {
                id: sizeRep
                model: !sizes.visible ? [] : [[qsTr("Large"), "24"], [qsTr("Medium"), ""], [qsTr("Small"), "13"]]
                Rectangle {
                    id: hcFill2
                    required property var modelData
                    required property int index
                    x: 6.7; y: 10.7 + index * 32; width: 91.5; height: 28; radius: 4
                    color: szHover.hovered || activeFocus ? root.th.menuHover : "transparent"
                    Text { x: 12; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: parent.modelData[0]; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(hcFill2, root.th.text) }
                    function activate(keys) {
                        sizes.close(); root.command("size", hcFill2.modelData[1])
                        if (keys) root.keysDone(root.keyOpener, root.pickKeepsFocus)
                    }
                    Ring {}
                    HoverHandler { id: szHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: hcFill2.activate(false) }
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: modelData[0]
                    Accessible.onPressAction: hcFill2.activate(true)
                }
            }
        }
    }

    // Rich style: Heading 1 (18 light), Heading 2 (14 bold), Heading 3 (12
    // bold), Paragraph; 130.4 wide, rows 117 wide from 6.7, #424242.
    // By keyboard: on Heading 1; Down / Up go round, Enter or Space picks;
    // beside the More menu Left closes it, back on its row.
    KeyPopup {
        id: styles
        width: 130.4; height: 150.3
        property bool beside: false
        function show(item, besideMenu, keys) {
            const p = item.mapToItem(Overlay.overlay, 0, 0)
            beside = besideMenu
            // Measured beside the More menu: 1 right of the row, 58 above it.
            if (beside) { x = p.x + item.width + 1; y = p.y - 58.1 }
            else { x = p.x; y = p.y - height - 4 }
            x = Math.min(Overlay.overlay.width - width - 8, x)
            byKeys = !!keys
            open()
            if (keys) { const s = root.itemsOf(styleRep); if (s.length) s[0].forceActiveFocus(Qt.TabFocusReason) }
        }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        // keyboard-group: the styles (popupKeys: Down / Up, Home / End, Enter / Space; Left beside the More menu)
        Item {
            anchors.fill: parent
            focus: true
            Keys.onPressed: e => {
                if (e.key === Qt.Key_Left && styles.beside && !(e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) { e.accepted = true; styles.close(); return }
                e.accepted = root.popupKeys(e, styles, root.itemsOf(styleRep), 1, 0)
            }
            Repeater {
                id: styleRep
                model: !styles.visible ? [] : [{ t: qsTr("Heading 1"), l: 1, s: 18, w: Font.Light, y: 10.7, h: 33 }, { t: qsTr("Heading 2"), l: 2, s: 14, w: Font.Bold, y: 47.7, h: 28 },
                        { t: qsTr("Heading 3"), l: 3, s: 12, w: Font.Bold, y: 79.7, h: 28 }, { t: qsTr("Paragraph"), l: 0, s: 14, w: Font.Normal, y: 111.7, h: 28 }]
                Rectangle {
                    id: hcFill3
                    required property var modelData
                    x: 6.7; y: modelData.y; width: 117; height: modelData.h; radius: 4
                    color: stHover.hovered || activeFocus ? root.th.menuHover : "transparent"
                    Text {
                        x: 12; anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: parent.modelData.t
                        font.family: root.th.font; font.pixelSize: parent.modelData.s; font.weight: parent.modelData.w
                        color: root.th.onFill(hcFill3, root.th.pick("#424242", "#D6D6D6", "#FFFFFF"))
                    }
                    function activate(keys) {
                        styles.close(); overflow.close(); root.command("heading", String(hcFill3.modelData.l))
                        if (keys) root.keysDone(root.keyOpener, root.pickKeepsFocus)
                    }
                    Ring {}
                    HoverHandler { id: stHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: hcFill3.activate(false) }
                    Accessible.role: Accessible.MenuItem
                    Accessible.name: modelData.t
                    Accessible.onPressAction: hcFill3.activate(true)
                }
            }
        }
    }

    // Insert link (newMessageCommands-popup-InsertHyperlink-content):
    // 303.3 x 262.7 over the button; Text to display and Address (270 x 32,
    // #F5F5F5, rounded 4); Cancel and Insert (96 x 31.3).
    // It always takes the focus; Tab and Shift+Tab go round its fields and
    // buttons, Enter or Space press a button; opened from the bar by
    // keyboard, Esc or Cancel give the focus back to Insert link.
    KeyPopup {
        id: link
        // (No meeting's people: a link; what is typed in it stays when a
        // meeting's masking tightens. TASK-0642.)
        property bool keepOnMasking: true
        width: 303.3; height: 262.7
        modal: false; focus: true
        function show(button, keys) { showAt(button, button.width / 2, 0, keys) }
        function showAt(item, cx, top, keys) {
            const p = item.mapToItem(Overlay.overlay, cx, top)
            x = Math.max(8, p.x - width / 2); y = Math.max(8, p.y - height)
            shown.text = root.selectedText
            address.text = ""
            byKeys = !!keys
            open();
            const target = shown.text ? address : shown
            target.forceActiveFocus()
        }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        Text { x: 16.7; y: 17.3; text: qsTr("Insert link"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
        Text { x: 16.7; y: 44.7; height: 20; verticalAlignment: Text.AlignVCenter; text: qsTr("Text to display"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
        Rectangle {
            x: 16.7; y: 68.7; width: 270; height: 32; radius: 4
            color: root.th.pick("#F5F5F5", "#1F1F1F", "#000000")
            TextInput {
                id: shown
                x: 10; width: parent.width - 20; anchors.verticalCenter: parent.verticalCenter
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true; selectByMouse: true
                KeyNavigation.tab: address; KeyNavigation.backtab: linkInsert
                Text { visible: !shown.text; text: qsTr("Text to display"); font: shown.font; color: root.th.textSecondary }
            }
            Rectangle { visible: shown.activeFocus; anchors.bottom: parent.bottom; width: parent.width; height: 2; color: root.th.brand }
        }
        Text { x: 16.7; y: 120.7; height: 20; verticalAlignment: Text.AlignVCenter; text: qsTr("Address"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
        Rectangle {
            x: 16.7; y: 144.7; width: 270; height: 32; radius: 4
            color: root.th.pick("#F5F5F5", "#1F1F1F", "#000000")
            TextInput {
                id: address
                x: 10; width: parent.width - 20; anchors.verticalCenter: parent.verticalCenter
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true; selectByMouse: true
                Text { visible: !address.text; text: qsTr("Link to an existing file or web page"); font: address.font; color: root.th.textSecondary }
                Keys.onReturnPressed: link.insert()
                KeyNavigation.tab: linkCancel; KeyNavigation.backtab: shown
            }
            Rectangle { visible: address.activeFocus; anchors.bottom: parent.bottom; width: parent.width; height: 2; color: root.th.brand }
        }
        // Teams accepts web addresses; one without a scheme gets https://.
        readonly property string href: {
            const a = address.text.trim()
            if (!a) return ""
            return /^https?:\/\//i.test(a) ? a : "https://" + a
        }
        function insert() {
            if (!href) return
            close()
            root.command("link", href + "\t" + shown.text.trim())
        }
        Row {
            x: 86.7; y: 208.7; spacing: 8
            Rectangle {
                id: linkCancel
                activeFocusOnTab: true
                width: 96; height: 31.3; radius: 4
                color: lcHover.hovered ? root.th.menuHover : root.th.surface; border.color: root.th.stroke
                Text { anchors.centerIn: parent; text: qsTr("Cancel"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(linkCancel, root.th.text) }
                Ring {}
                HoverHandler { id: lcHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: link.close() }
                KeyNavigation.tab: linkInsert; KeyNavigation.backtab: address
                Keys.onPressed: e => {
                    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
                    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { e.accepted = true; if (!e.isAutoRepeat) link.close() }
                }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Cancel")
                Accessible.onPressAction: link.close()
            }
            Rectangle {
                id: linkInsert
                activeFocusOnTab: true
                readonly property bool can: link.href !== ""
                width: 96; height: 31.3; radius: 4
                color: !can ? root.th.pick("#F0F0F0", "#141414", "#000000") : liHover.hovered ? root.th.brandHover : root.th.brandFill
                Text { anchors.centerIn: parent; text: qsTr("Insert"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(linkInsert, parent.can ? "white" : root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                Ring {}
                HoverHandler { id: liHover; cursorShape: parent.can ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: parent.can; onTapped: link.insert() }
                // (Without an address it stays a stop that does nothing, as
                // Fluent's disabledFocusable.)
                KeyNavigation.tab: shown; KeyNavigation.backtab: linkCancel
                Keys.onPressed: e => {
                    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
                    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { e.accepted = true; if (!e.isAutoRepeat) link.insert() }
                }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Insert")
                Accessible.onPressAction: link.insert()
            }
        }
    }
    // Test hooks.
    function openOverflowForTest() { overflow.show(false) }
    function tableGridForTest(c, r) { tableAt("table", moreBtn, false); tableGrid.cols = c; tableGrid.rows = r }
    function tableMenuForTest(insert) { tableGrid.close(); tableAt(insert ? "tableInsert" : "tableDelete", moreBtn, false) }
    function closeTablePopupsForTest() { tableGrid.close(); tableMenu.close(); overflow.close() }
    function openColorsForTest(hl) { colors.show(moreBtn, hl, false) }
    /// The bar's popups, for a test to see which are open.
    function popupsForTest() { return { overflow: overflow, tableGrid: tableGrid, tableMenu: tableMenu, colors: colors, sizes: sizes, styles: styles, link: link } }
}
