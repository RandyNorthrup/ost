// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic
import "focus_scroll.mjs" as FocusScroll
import "grid_keys.mjs" as GridKeys
import "key_press.mjs" as KeyPress

// Teams' emoji panel, shared by the reaction picker (reaction-picker-root,
// 317 x 372) and the compose fun picker's Emoji tab (432.3 tall there). It has:
// - "Find something fun" search (242 x 32, NeutralBackground3, 16 in) and
//   Customize default reactions beside it;
// - one scrolling list of sections from 56 down to the tabs: Recent, then
//   Teams' emoticon categories. Each heading is 14 px medium, over a 290 px
//   grid of 46 px buttons, six a row, with the 30 px emoticon in each. A 5 px
//   grey dot marks emoticons with skin tones;
// - 52 above the bottom a divider, then the category tabs (27.3 x 43.3). The
//   selected one is NeutralBackground1Pressed with its icon in brand.
// Emoticons with skin tones show in the preferred tone; right-clicking one
// opens the six tones (a 309.3 x 79.3 surface, padding 16, over the cell).
// One you already reacted with is "Undo {name}" and removes it.
// Picking an emoticon emits picked(key, on) and done().
// By keyboard (TASK-0857), in reading order (not read in Teams): the search,
// Customize, the emoticons of all sections as one stop with the arrows through
// them, the category tabs as another, where Enter or Space goes to a section.
// The Menu key or Shift+F10 opens an emoticon's tones, or a custom emoji's
// menu. When the sections are made anew the keyboard stays on its emoticon, or
// goes to the search: one in its place would be sent by a second Enter.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string messageId
    // Our reactions on the message (pills with mine set).
    property var mine: []
    // Choosing a default reaction (Customize): no customize button, no undo.
    property bool customizing: false
    // Choosing a section's icon (Teams' section icon picker, 318 x 427): no
    // customize button and no undo either, and the search runs across
    // (286 px).
    property bool iconPick: false
    signal picked(string key, bool on)
    signal customize()
    readonly property var toneNames: [qsTr("no", "messaging:kau178ztw"), qsTr("light", "messaging:kdditzq3h"), qsTr("medium light", "messaging:k1ay2emet"), qsTr("medium", "messaging:kcv8hdqb2"), qsTr("medium dark", "messaging:kbkrx29m7"), qsTr("dark", "messaging:k2kcmet5z")]
    function commonKey(id) { const m = /^(.{1,40})-tone\d$/.exec(id); return m ? m[1] : id }
    function toneOf(id) { const m = /-tone(\d)$/.exec(id); return m ? Number(m[1]) : 0 }
    function shown(e) { Backends.core.skinTone; return e.diverse ? Backends.core.emoticonToned(e.id) : e.id }
    function label(e, id) { return e.diverse ? qsTr("%1 with %2 skin tone").arg(e.description).arg(toneNames[toneOf(id)]) : e.description }
    function myReaction(id) { return root.customizing || root.iconPick ? undefined : root.mine.find(r => r.key === root.commonKey(id)) }
    // Test hook: the tones of an emoticon, as if its cell in Recent's first
    // row were right-clicked.
    function tonesForTest(id) {
        const e = root.byId[id]
        if (!e) return
        tonePicker.cell = null; tonePicker.emoticon = e
        tonePicker.x = 16 + 7.6; tonePicker.y = 56 + 10 + 22 + 15 + 46 - 65.4
        tonePicker.open()
    }
    function choose(id) {
        const r = myReaction(id)
        root.picked(r ? r.my_key : id, !r)
        tonePicker.close(); root.done()
    }
    // Asks the host to close (a pick, or Customize).
    signal done()
    // In the compose fun picker.
    property bool compose: false
    // The org's Custom section, last (with Teams' Add emoji flow).
    property bool customSection: false
    signal addCustomEmoji()
    // Whether the host is open (the catalog loads only then).
    property bool active: false
    width: 317; height: 372

    // (As text first: every picture that lands asks again, and the same
    // catalog mustn't make the sections anew under the keyboard.)
    readonly property string catalogJson: {
        Backends.core.emoticonsVersion
        return root.active ? Backends.core.emoticonCatalogJson() : ""
    }
    readonly property var catalog: catalogJson ? JSON.parse(catalogJson) : []
    readonly property var byId: {
        const m = {}
        for (const c of catalog) for (const e of c.emoticons) m[e.id] = e
        return m
    }
    readonly property var recent: {
        // (Nothing is made until the host opens: TASK-0484.)
        if (!root.active) return []
        const ids = Backends.core.recentReactionsJson ? JSON.parse(Backends.core.recentReactionsJson) : []
        return ids.map(id => root.byId[id] || { id: id, description: Backends.core.emoticonName(id), diverse: false })
    }
    property string query: ""
    readonly property var sections: {
        if (query.trim().length > 0) {
            const q = query.trim().toLowerCase()
            const hits = []
            for (const c of catalog) for (const e of c.emoticons) {
                if (e.description.toLowerCase().indexOf(q) >= 0
                        || (e.keywords || []).some(k => k.toLowerCase().indexOf(q) >= 0)
                        || (e.shortcuts || []).some(k => k.toLowerCase().indexOf(q) >= 0))
                    hits.push(e)
            }
            return [{ id: "search", title: "", emoticons: hits }]
        }
        if (!root.active) return []
        const all = [{ id: "recent", title: qsTr("Recent"), emoticons: recent }].concat(catalog)
        // Teams' "Your org's emoji" tab (customEmoji), headed "Custom": the
        // add button first, then the org's emoji, newest first.
        if (!root.customSection) return all
        const org = (Backends.chat.customEmojiJson ? JSON.parse(Backends.chat.customEmojiJson) : []).map(e => ({ id: e.id, description: e.shortcut, diverse: false, custom: true, creator_name: e.creator_name, created_on: e.created_on }))
        return all.concat([{ id: "customEmoji", title: qsTr("Custom"), tip: qsTr("Your org's emoji"), custom: true, org: org, emoticons: org.length ? (Backends.chat.customEmojiCanAdd ? [{ id: "", addCell: true }] : []).concat(org) : [] }])
    }
    onActiveChanged: if (active && customSection) Backends.chat.loadCustomEmoji()
    /// From the start; on the search, unless the keyboard stays where it is.
    function reset(keepFocus) {
        query = ""; search.text = ""
        list.positionViewAtBeginning()
        list.at = ""; list.pos = ({ s: 0, i: 0 }); list.fresh = true
        if (!keepFocus) search.forceActiveFocus()
    }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }

    // Search (256.7 wide without the customize button; across for an icon).
    Rectangle {
        x: 16; y: 16; width: root.iconPick ? root.width - 32 : root.customizing ? 256.7 : 242; height: 32; radius: 4
        color: root.th.inputFilled; border.color: root.th.transparentStroke
        TextInput {
            id: search
            activeFocusOnTab: true
            x: 10; width: parent.width - 10 - 32; anchors.verticalCenter: parent.verticalCenter
            font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.text
            clip: true
            onTextChanged: root.query = text
            Text {
                visible: !search.text
                text: qsTr("Find something fun")
                font: search.font; color: root.th.textSecondary
            }
            Accessible.role: Accessible.EditableText
            Accessible.name: qsTr("Search for emoji, GIFs or stickers")
        }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; name: "search-20"; size: 20; color: root.th.textSecondary }
    }

    // Customize default reactions (customize-reactions-trigger): 32 x 32 at
    // (269.7, 15.7).
    Rectangle {
        id: custButton
        visible: !root.customizing && !root.iconPick
        x: 269.7; y: 15.7; width: 32; height: 32; radius: 4
        color: "transparent"
        FluentIcon { anchors.centerIn: parent; size: 20; name: custHover.hovered ? "emoji-edit-20-filled" : "emoji-edit-20"; color: custHover.hovered ? root.th.brand : root.th.textStrong }
        HoverHandler { id: custHover; cursorShape: Qt.PointingHandCursor }
        function press() { root.done(); root.customize() }
        TapHandler { onTapped: custButton.press() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) custButton.press() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) custButton.press() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) custButton.press() }
        FocusOutline {}
        ToolTip {
            visible: custHover.hovered; delay: 500
            y: parent.height + 4; padding: 8
            background: FluentSurface { depth: 16; radius: 4 }
            contentItem: Text { text: qsTr("Customize default reactions"); font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
        }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Customize default reactions")
        Accessible.onPressAction: custButton.press()
    }

    ListView {
        id: list
        x: 0; y: 56; width: root.width; height: root.height - 52 - 56
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: root.sections
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        // The tab of the section at the top.
        onContentYChanged: {
            const i = indexAt(10, contentY + 4)
            if (i >= 0 && root.query.trim().length === 0) tabs.topSection = i
        }
        // The keyboard's emoticon: its section and id, and its place.
        property string at: ""
        property var pos: ({ s: 0, i: 0 })
        /// Forget the one left: Tab lands on `pos`.
        property bool fresh: false
        /// How many stops each section has (without emoji of its own yet, the
        /// org's has Add emoji).
        readonly property var stopCounts: root.sections.map(c => c.emoticons.length || (c.custom && Backends.chat.customEmojiCanAdd ? 1 : 0))
        function keyOf(s, i) { return root.sections[s].id + "|" + ((root.sections[s].emoticons[i] || {}).id || "") }
        function stopAt(s, i) {
            forceLayout()
            // (The current section stays made while it's scrolled away.)
            currentIndex = s
            if (!itemAtIndex(s)) positionViewAtIndex(s, ListView.Contain)
            const it = itemAtIndex(s) as Section
            return !it ? null : it.emptyCustom ? it.addButton : it.cells.itemAt(i)
        }
        function goTo(p, reason) {
            const it = p ? stopAt(p.s, p.i) : null
            if (!it) return
            pos = p; at = keyOf(p.s, p.i); fresh = false
            it.forceActiveFocus(reason)
            // (Here, not by FocusFollow: the view hands the focus to its
            // current section on the way, and would scroll to that.)
            FocusScroll.reveal(list, it)
        }
        function find(key) {
            if (key && stopCounts[pos.s] > pos.i && keyOf(pos.s, pos.i) === key) return pos
            for (let s = 0; key && s < stopCounts.length; s++)
                for (let i = 0; i < stopCounts[s]; i++) if (keyOf(s, i) === key) return { s: s, i: i }
            return null
        }
        /// Made anew under the keyboard.
        function settle() {
            if (!stray) return
            const p = find(at)
            if (p) goTo(p, Qt.OtherFocusReason)
            else search.forceActiveFocus(Qt.OtherFocusReason)
        }
        readonly property Item focusedItem: Window.activeFocusItem
        /// The focus is on the list, or on a section, as the view gives it to
        /// its current one: on no emoticon.
        readonly property bool stray: focusedItem === list || !!(focusedItem as Section)
        onStrayChanged: if (stray) Qt.callLater(list.settle)
        onActiveFocusChanged: if (activeFocus && (fresh || stray))
            goTo(find(at) || (stopCounts[pos.s] > pos.i ? pos : GridKeys.step(Qt.Key_Home, null, stopCounts, 6)), Qt.TabFocusReason)
        activeFocusOnTab: stopCounts.some(n => n > 0) || activeFocus
        keyNavigationEnabled: false
        highlightFollowsCurrentItem: false
        // keyboard-group: the arrows go through the emoticons, Enter and Space press one, Menu or Shift+F10 opens its menu
        Keys.onPressed: e => {
            const it = focusedItem
            if (stray || e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
                e.accepted = true
                if (KeyPress.acts(e)) it.Accessible.pressAction()
                return
            }
            if (e.key === Qt.Key_Menu || (e.key === Qt.Key_F10 && (e.modifiers & Qt.ShiftModifier))) {
                e.accepted = true
                const cell = it as Cell
                if (cell && KeyPress.acts(e)) root.openMenuOf(cell, cell.width / 2, cell.height / 2, true)
                return
            }
            const to = GridKeys.step(e.key, find(at) || pos, stopCounts, 6)
            if (!to) return
            e.accepted = true
            goTo(to, e.key === Qt.Key_Left || e.key === Qt.Key_Up ? Qt.BacktabFocusReason : Qt.TabFocusReason)
        }
        delegate: Section {
            id: section
            cells: cellRep
            addButton: hcFill1
            required property var modelData
            required property int index
            readonly property int rows: Math.ceil(modelData.emoticons.length / 6)
            readonly property real topGap: index === 0 ? 10 : 2
            // No org emoji yet: Teams' first-time block (287 x 284).
            emptyCustom: modelData.custom === true && modelData.emoticons.length === 0
            width: list.width
            height: topGap + (modelData.title ? 20 + 2 : 0) + (emptyCustom ? 284 : 15 + rows * 46 + 20)
            Item {
                visible: section.emptyCustom
                x: 15; y: section.topGap + 22; width: 287; height: 284
                Text {
                    x: 33.5; y: 38; width: 220
                    horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                    lineHeight: 20; lineHeightMode: Text.FixedHeight
                    // Without creation rights Teams says it found nothing.
                    text: Backends.chat.customEmojiCanAdd ? qsTr("Add your own emoji that everyone in your org can use.") : qsTr("We didn't find any matches.")
                    font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.text
                }
                Rectangle {
                    id: hcFill1
                    visible: Backends.chat.customEmojiCanAdd
                    x: 33.5; y: 110; width: 220; height: 32; radius: 4
                    color: addHover.hovered ? root.th.brandHover : root.th.brandFill
                    Text { anchors.centerIn: parent; text: qsTr("Add emoji"); font.family: root.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.th.onFill(hcFill1, "white") }
                    HoverHandler { id: addHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.addCustomEmoji() }
                    FocusOutline {}
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Add emoji")
                    Accessible.onPressAction: root.addCustomEmoji()
                }
            }
            Text {
                visible: !!section.modelData.title
                x: 16; y: section.topGap; height: 20; verticalAlignment: Text.AlignVCenter
                textFormat: Text.PlainText
                text: section.modelData.title
                font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.Medium; color: root.th.text
                Accessible.role: Accessible.Heading
            }
            Grid {
                x: 16; y: section.topGap + (section.modelData.title ? 22 : 0) + 15
                columns: 6
                Repeater {
                    id: cellRep
                    model: section.modelData.emoticons
                    Cell {
                        id: cell
                        readonly property bool addCell: modelData.addCell === true
                        readonly property string shownId: addCell ? "" : root.shown(modelData)
                        color: cellHover.hovered || (tonePicker.opened && tonePicker.emoticon === modelData && tonePicker.cell === cell) ? root.th.menuHover : "transparent"
                        Emoticon { visible: !cell.addCell; x: 8; y: 8; key: cell.shownId; named: "medium"; size: 30 }
                        // Teams' add entry point (custom-emoji-upload-entrypoint): a 30 px
                        // button with AddRegular, margin 8, tooltip "Add emoji".
                        FluentIcon { visible: cell.addCell; anchors.centerIn: parent; name: "add-20"; size: 20; color: root.th.onFill(cell, cellHover.hovered ? root.th.brand : root.th.textStrong) }
                        Rectangle {
                            visible: cell.modelData.diverse === true
                            x: 40.3; y: 0.6; width: 5; height: 5; radius: 2.5
                            color: root.th.hc("#B9B9B9", "#000000")
                        }
                        HoverHandler { id: cellHover; cursorShape: Qt.PointingHandCursor }
                        function press() { if (addCell) root.addCustomEmoji(); else root.choose(shownId) }
                        TapHandler { onTapped: cell.press() }
                        TapHandler {
                            acceptedButtons: Qt.RightButton
                            enabled: cell.modelData.diverse === true || cell.modelData.custom === true
                            onTapped: ev => root.openMenuOf(cell, ev.position.x, ev.position.y, false)
                        }
                        FocusOutline {}
                        ToolTip {
                            visible: cellHover.hovered; delay: cell.addCell ? 500 : 1500
                            y: cell.height + 4; padding: 8
                            background: FluentSurface { depth: 16; radius: 4 }
                            contentItem: Text {
                                textFormat: Text.PlainText
                                text: cell.addCell ? qsTr("Add emoji") : cell.modelData.custom ? qsTr("%1\nShortcut: %2").arg(cell.modelData.description).arg(":" + cell.modelData.description + ":") : cell.modelData.description
                                font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text
                            }
                        }
                        Accessible.role: Accessible.MenuItem
                        Accessible.name: cell.addCell ? qsTr("Add emoji") : (root.myReaction(cell.shownId) ? qsTr("Undo %1").arg(root.label(cell.modelData, cell.shownId)) : root.label(cell.modelData, cell.shownId)) + (cell.modelData.custom ? ", " + qsTr("has context menu") : "")
                        Accessible.onPressAction: cell.press()
                    }
                }
            }
        }
    }

    // A section of the list: what the keyboard goes to in it.
    component Section: Item {
        property Repeater cells: null
        property Item addButton: null
        property bool emptyCustom: false
    }
    component Cell: Rectangle {
        required property var modelData
        width: 46; height: 46; radius: 4
    }
    /// An emoticon's skin tones, or a custom emoji's menu (at px, py in it);
    /// by keyboard with the focus in it, and back on the emoticon after.
    function openMenuOf(cell, px, py, byKeys) {
        const e = cell.modelData
        if (e.custom) openCustomMenu(cell, e, px, py, byKeys)
        else if (e.diverse) tonePicker.openAt(cell, e, byKeys)
    }

    // A custom emoji's menu (custom-emoji-context-menu-popover): "Delete
    // emoji for org." and, under a divider, "Created by {who} on {date}".
    property var customTarget: null
    function openCustomMenu(cell, e, px, py, byKeys) {
        customTarget = e
        const p = cell.mapToItem(root, px, py)
        const who = e.creator_name || ""
        const when = e.created_on > 0 ? root.th.date(new Date(e.created_on)) : ""
        // Delete only where the policy allows it (Teams also for tenant admins).
        const del = Backends.chat.customEmojiCanDelete ? [{ key: "delete", label: qsTr("Delete emoji for org."), icon: "delete-20" }] : []
        const info = who && when ? [{ label: qsTr("Created by %1 on %2").arg(who).arg(when), enabled: false }] : []
        customMenu.items = del.concat(del.length && info.length ? [{ separator: true }] : []).concat(info)
        if (customMenu.items.length === 0) return
        customMenu.x = Math.min(p.x, root.width - customMenu.implicitWidth - 4); customMenu.y = p.y
        customMenu.open()
        if (byKeys) customMenu.focusRing = true
    }
    MenuPopup {
        id: customMenu
        onPicked: i => { if (items[i].key === "delete") { deleteDialog.byKeys = focusRing; deleteDialog.open() } }
    }
    Popup {
        id: deleteDialog
        // (By keyboard it starts on Cancel; by the mouse on nothing: the
        // scope would keep the stop left.)
        property bool byKeys: false
        onAboutToShow: contentItem.focus = true
        onOpened: if (byKeys) hcFill2.forceActiveFocus(Qt.TabFocusReason)
        parent: Overlay.overlay
        modal: true; focus: true
        // Teams (winpc 2026-11-16): 600 x 124.7, radius 8, padding 24.67; the
        // title 20/28 semibold, the buttons 16 under it.
        width: 600; padding: 24.67
        anchors.centerIn: parent
        background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
        Overlay.modal: Rectangle { color: root.th.dialogScrim }
        contentItem: Column {
            spacing: 16
            Text { width: 550.66; wrapMode: Text.Wrap; text: qsTr("Are you sure you want to delete it?"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; lineHeight: 28; lineHeightMode: Text.FixedHeight; color: root.th.text; Accessible.role: Accessible.Heading }
            Row {
                anchors.right: parent.right; spacing: 8
                Rectangle {
                    id: hcFill2
                    width: 96; height: 31.3; radius: 4
                    color: dcHover.hovered ? root.th.menuHover : root.th.surface; border.color: root.th.stroke
                    Text { anchors.centerIn: parent; text: qsTr("Cancel"); font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold; color: root.th.onFill(hcFill2, root.th.text) }
                    HoverHandler { id: dcHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: deleteDialog.close() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) deleteDialog.close() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) deleteDialog.close() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) deleteDialog.close() }
                    FocusOutline {}
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Cancel")
                    Accessible.onPressAction: deleteDialog.close()
                }
                Rectangle {
                    id: hcFill3
                    width: 96; height: 31.3; radius: 4
                    color: ddHover.hovered ? root.th.brandHover : root.th.brandFill
                    Text { anchors.centerIn: parent; text: qsTr("Delete"); font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold; color: root.th.onFill(hcFill3, "white") }
                    HoverHandler { id: ddHover; cursorShape: Qt.PointingHandCursor }
                    function press() { if (root.customTarget) Backends.chat.deleteCustomEmoji(root.customTarget.id); deleteDialog.close() }
                    // (Not back on the emoji: it is going, and Enter would send it.)
                    function pressByKeys() { press(); search.forceActiveFocus(Qt.OtherFocusReason) }
                    TapHandler { onTapped: hcFill3.press() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) hcFill3.pressByKeys() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) hcFill3.pressByKeys() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) hcFill3.pressByKeys() }
                    FocusOutline {}
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Delete")
                    Accessible.onPressAction: hcFill3.pressByKeys()
                }
            }
        }
    }
    // Test hook.
    function deleteCustomForTest(id) { Backends.chat.deleteCustomEmoji(id) }

    // The skin tones of one emoticon (measured: 309.3 x 79.3, padding 16,
    // radius 4; 7.6 right of the cell and 65.4 above its top, so it covers
    // the cell's top edge).
    Popup {
        id: tonePicker
        property var emoticon: null
        property Item cell: null
        width: 309.3; height: 79.3; padding: 0
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: FluentSurface { depth: 8; radius: 4; color: root.th.surface }
        // Opened by keyboard it takes the focus, on the tone shown, and Qt
        // gives it back; by the mouse it takes none.
        property bool byKeys: false
        focus: byKeys
        onOpened: if (byKeys) {
            tones.current = toneRep.itemAt(root.toneOf(root.shown(emoticon)))
            tones.forceActiveFocus(Qt.TabFocusReason)
        }
        onClosed: byKeys = false
        function openAt(c, e, keys) {
            close()
            byKeys = !!keys
            cell = c; emoticon = e
            const p = c.mapToItem(root, 0, 0)
            x = Math.min(p.x + 7.6, root.width - width)
            y = p.y - 65.4
            open()
        }
        RovingRow {
            id: tones
            items: [toneRep]
            x: 16.7; y: 16.7
            Repeater {
                id: toneRep
                model: tonePicker.emoticon ? 6 : 0
                Rectangle {
                    id: toneCell
                    required property int index
                    readonly property string toneId: tonePicker.emoticon ? (index === 0 ? tonePicker.emoticon.id : tonePicker.emoticon.id + "-tone" + index) : ""
                    width: 46; height: 46; radius: 4
                    color: toneHover.hovered ? root.th.menuHover : "transparent"
                    Emoticon { x: 8; y: 8; key: toneCell.toneId; named: "medium"; size: 30 }
                    HoverHandler { id: toneHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.choose(toneCell.toneId) }
                    FocusOutline {}
                    Accessible.role: Accessible.MenuItem
                    Accessible.name: tonePicker.emoticon ? root.label(tonePicker.emoticon, toneCell.toneId) : ""
                    Accessible.onPressAction: root.choose(toneCell.toneId)
                }
            }
        }
    }

    Rectangle { x: 9; y: root.height - 52; width: 300; height: 1; color: root.th.divider }
    RovingRow {
        id: tabs
        items: [tabRep]
        /// The section at the list's top.
        property int topSection: 0
        activeFocusOnTab: tabRep.count > 0 || activeFocus
        visible: root.query.trim().length === 0
        x: 8.7; y: root.height - 47.7
        Repeater {
            id: tabRep
            // (Their number: the org's emoji coming in would make them anew,
            // and the keyboard would lose its tab.)
            model: root.query.trim().length === 0 ? root.sections.length : 0
            Rectangle {
                id: tab
                required property int index
                readonly property var modelData: root.sections[index] || ({ id: "", title: "" })
                readonly property bool selected: tabs.topSection === index
                width: 27.3; height: 43.3; radius: 4
                color: selected ? root.th.pressed : "transparent"
                EmojiCategoryIcon {
                    x: 3.6; y: 11.7
                    categoryId: tab.modelData.id
                    color: tab.selected || tabHover.hovered ? root.th.brand : root.th.textSecondary
                }
                HoverHandler { id: tabHover; cursorShape: Qt.PointingHandCursor }
                function open() {
                    list.positionViewAtIndex(index, ListView.Beginning)
                    tabs.topSection = index
                    // (Tab goes on into this section.)
                    list.at = ""; list.pos = { s: index, i: 0 }; list.fresh = true
                }
                TapHandler { onTapped: tab.open() }
                // (Tab lands on the open one.)
                function land() { if (selected) { tabs.selected = tab; tabs.current = tab } }
                onSelectedChanged: land()
                Component.onCompleted: land()
                FocusOutline {}
                ToolTip {
                    visible: tabHover.hovered; delay: 500
                    y: -height - 4; padding: 8
                    background: FluentSurface { depth: 16; radius: 4 }
                    contentItem: Text { textFormat: Text.PlainText; text: tab.modelData.tip || tab.modelData.title; font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
                }
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.tip || modelData.title
                Accessible.selected: selected
                Accessible.onPressAction: tab.open()
            }
        }
    }
}
