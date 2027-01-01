// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "cell_rows.mjs" as CellRows
import "focus_onward.mjs" as FocusOnward
import "focus_scroll.mjs" as FocusScroll
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress
import "mark_key.mjs" as MarkKey
import "roving.mjs" as Roving

// Teams' Find in chat / Find in channel pane (measured on winpc
// 2026-11-10), 360 wide on the right, a 0.67 px line on its left:
// - the header (61): "Find in chat" (14/600, 20.7 in) and Close (32 x
//   31.3, 312 in);
// - the keyword box (12.7, 69; 335.3 x 32): "Enter a search keyword...",
//   the search icon on the right until there's text, then "Clear";
// - the filters (113 down, from 12.7, 8 apart; pills 24 tall, 12 px):
//   Messages ▾ / Files ▾ (54, brand), then the filters turned on (brand,
//   with ×) in the order they were, then the rest (#E8EBFA): Date ▾,
//   From ▾, and Attachment and Mentions (36) for messages or Type ▾ for
//   files; a 1 px NeutralStroke3 line under them at 153, across the pane
//   (Teams desktop 26304);
// - results grouped by month (12 px #616161, 12.7 in, 8 above and below):
//   a message row (inset 4.7, padding 12 / 8, radius 3; hover #FAFAFA,
//   the open one #EBEBEB) has the sender's 28 px picture with presence,
//   "You" or their name and the time (12, #616161, the time on the right),
//   two lines of the text (14/20, the terms on #F9E2AE) and a #D1D1D1
//   line 8 under; a file row (54 tall, padding 0 8) its 32 px type icon,
//   name (14) and "{who}, {time}" (12, the terms bold) and ··· (Open in
//   browser, Download, Copy link, Favorite);
// - before a search, the search-keywords picture (220) with "Search in
//   this chat" (18/700) and "Find messages, files, and URLs shared in this
//   chat." (12, #616161); with none found, the exclamation picture with
//   "We couldn't find any results in this chat" and "Check for spelling,
//   try another search keyword, or search in another chat."
// The search is Substrate's (chatBackend.findInChat); a message opens in the
// conversation with the terms marked.
// By keyboard (TASK-0857): Close, the keyword box and its Clear, the filters
// (one Tab stop, Left and Right along the pills and their Clear), the results
// (another: Up and Down from one to the next, Right to a file's More options;
// Up from the first and Esc are back in the box, and Down goes from there to
// the first) and the feedback's two thumbs. A pill turned on or off moves to
// its place, the keyboard with it; more results coming in leave it on its own.
Rectangle {
    id: pane
    /// Popups declared in an item of their own (close_popups.mjs).
    readonly property var morePopups: [modeMenu]
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string chatId: ""
    property bool isChannel: false
    /// The chat's members ([{mri, name, mail, presence}]) for From.
    property var members: []
    /// A channel's team group id and folder address (its Files).
    property string channelGroup: ""
    property string channelPath: ""
    signal closed()
    /// A message picked: its hit and the terms to mark.
    signal jumpTo(var hit, var terms)
    color: pane.th.surface
    /// Find in post (a post's own window): the post's id.
    property string postRoot: ""
    /// In a window of its own (Find in post): the pane fills the window
    /// under its title bar, with a line under the header and room for the
    /// window's scroll bar.
    property bool windowed: false
    /// Wide (Find in post's window): the pills show their names.
    readonly property bool wide: width >= 480
    readonly property string place: postRoot ? "post" : isChannel ? "channel" : "chat"
    // Teams' per-place wording of the pane's texts.
    readonly property string findTitle: place === "post" ? qsTr("Find in post") : place === "channel" ? qsTr("Find in channel") : qsTr("Find in chat")
    readonly property string noResultsTitle: place === "post" ? qsTr("We couldn't find any results in this post") : place === "channel" ? qsTr("We couldn't find any results in this channel") : qsTr("We couldn't find any results in this chat")
    readonly property string idleTitle: place === "post" ? qsTr("Search in this post") : place === "channel" ? qsTr("Search in this channel") : qsTr("Search in this chat")
    readonly property string noResultsHint: place === "post" ? qsTr("Check for spelling, try another search keyword, or search in another post.") : place === "channel" ? qsTr("Check for spelling, try another search keyword, or search in another channel.") : qsTr("Check for spelling, try another search keyword, or search in another chat.")
    readonly property string idleHint: place === "post" ? qsTr("Find messages, files, and URLs shared in this post.") : place === "channel" ? qsTr("Find messages, files, and URLs shared in this channel.") : qsTr("Find messages, files, and URLs shared in this chat.")
    readonly property real headerHeight: 61
    readonly property real boxY: headerHeight + 8
    readonly property real listY: boxY + 44 + 40.4

    // The filters.
    property bool files: false
    property string dateKey: ""          // today | yesterday | week | month | custom
    property date customFrom: new Date()
    property date customTo: new Date()
    property var person: null             // {name, mail, mri}
    property bool attachment: false
    property bool mentions: false
    property string fileType: ""
    /// The filters on, in the order they were turned on (Teams lines them
    /// up after Messages that way).
    property var activeOrder: []
    function setActive(k, on) {
        const a = activeOrder.filter(x => x !== k)
        if (on) a.push(k)
        activeOrder = a
    }

    property string selectedId: ""
    property int generation: 0
    readonly property string key: chatId + "#" + generation
    readonly property var result: {
        try { const r = JSON.parse(Backends.chat.findJson || "{}"); return r.key === key ? r : null } catch (e) { return null }
    }
    readonly property string query: field.text.trim()
    readonly property bool hasFilters: !!dateKey || !!person || (files ? !!fileType : (attachment || mentions))
    readonly property bool idle: !query && !hasFilters
    readonly property var hits: result && result.hits ? result.hits : []
    /// The rows: each month's heading, then its results.
    readonly property var rows: {
        const out = []
        let last = ""
        for (const h of hits) {
            const g = group(h.time)
            if (g !== last) { out.push({ heading: g }); last = g }
            out.push(h)
        }
        return out
    }
    readonly property var terms: result && result.terms && result.terms.length ? result.terms : query.split(/\s+/).filter(t => !!t)

    function dayStart(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate()) }
    // The date range in local days, as UTC (Teams: the week from Sunday).
    function range() {
        const t = dayStart(new Date())
        const add = (d, n) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n)
        switch (dateKey) {
        case "today": return [t, add(t, 1)]
        case "yesterday": return [add(t, -1), t]
        case "week": { const s = add(t, -t.getDay()); return [s, add(s, 7)] }
        case "month": return [new Date(t.getFullYear(), t.getMonth(), 1), new Date(t.getFullYear(), t.getMonth() + 1, 1)]
        case "custom": return [dayStart(customFrom), add(dayStart(customTo), 1)]
        }
        return null
    }
    function filters() {
        const r = range()
        return {
            files: files,
            start: r ? r[0].toISOString() : "", end: r ? r[1].toISOString() : "",
            attachment: !files && attachment, mentions: !files && mentions,
            from_mail: person ? person.mail : "", from_oid: person ? String(person.mri).split(":").pop() : "",
            file_type: files ? fileType : "",
            channel_group: channelGroup, channel_path: channelPath, post_root: postRoot,
        }
    }
    function run() {
        selectedId = ""
        generation++
        if (!idle) Backends.chat.findInChat(key, chatId, query, JSON.stringify(filters()), 0)
        list.contentY = 0
    }
    function more() {
        if (result && result.more && !result.loading && !idle)
            Backends.chat.findInChat(key, chatId, query, JSON.stringify(filters()), hits.length)
    }
    function reset() {
        field.text = ""; files = false; dateKey = ""; person = null; attachment = false; mentions = false
        fileType = ""; activeOrder = []; selectedId = ""; generation++
    }
    /// The keyword box takes the keyboard; back from a message opened by
    /// keyboard over the pane (a window of its own), its result does.
    function focusField() {
        if (jumped && hits.length) CellRows.goTo(hitKeys, Math.min(hitKeys.atIndex, hitKeys.count - 1), 0)
        else field.forceActiveFocus()
        jumped = false
    }
    property bool jumped: false
    // (Closed with the keyboard in it: on to what comes after it.)
    onVisibleChanged: if (!visible && !jumped) Qt.callLater(() => FocusOnward.leave(pane, pane.Window.activeFocusItem))

    // ── the keyboard among the filters ──────────────────────────────
    // They are made anew, in another order, whenever one is turned on or
    // off: the keyboard goes back to its pill, or, if that's gone (Messages
    // and Files have others), to Messages / Files.
    readonly property Item focusedItem: Window.activeFocusItem
    property bool keysOnChips: false
    property Item keysItem: null
    property string keysChip: ""
    onFocusedItemChanged: {
        if (FocusWithin.within(focusedItem, chips)) { keysOnChips = true; keysItem = focusedItem }
        // (A pill that goes leaves the focus to nothing, or to what holds
        // the pane.)
        else if (focusedItem && !FocusWithin.within(pane, focusedItem) && !inPopup()) keysOnChips = false
        else Qt.callLater(keepKeys)
    }
    function inPopup() { return FocusWithin.within(focusedItem, pane.Overlay.overlay) }
    function keepKeys() {
        if (!keysOnChips || inPopup() || (keysItem && keysItem.visible)) return
        const to = (chipRep.itemAt(chipKeys.indexOf(keysChip)) as Chip) || modeChip
        to.face.forceActiveFocus(Qt.OtherFocusReason)
    }
    // A list by keyboard, round d's KeysRadioMenu (CaptionsSettingsMenu.qml):
    // RadioMenu draws its rows for the pointer; here they take the focus, the
    // outline on them, their keys read where they end up. Its two outside
    // names are the pane's: Tab leaves for the stop after the chip, and both
    // Left and Right close it (no row here opens a list with Right). Take it
    // out when RadioMenu.qml gets keys of its own.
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
            FocusScroll.reveal(contentItem, row, 0)
        }
        function tabOut(forward) {
            const w = contentItem.Window.window
            close()
            const on = forward && w && w.activeFocusItem ? w.activeFocusItem.nextItemInFocusChain(true) : null
            if (on) on.forceActiveFocus(Qt.TabFocusReason)
        }
        function keyPressed(e) {
            e.accepted = true
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
                if (!e.isAutoRepeat) { const i = at; close(); picked(i) }
            } else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) tabOut(e.key === Qt.Key_Tab)
            else if (e.key === Qt.Key_Left || e.key === Qt.Key_Right) close()
            else {
                const to = Roving.gridStep(e.key, at, items.length, 1)
                if (to >= 0) goTo(to)
                else e.accepted = false
            }
        }
        FocusOutline { id: listRing }
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: !!parent && parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: pane.th.focusRing(over)
    }
    onChatIdChanged: reset()

    // Times as Teams writes them in the results (contextual search, 252223
    // `tz`): the time today, "Yesterday, 3:05 PM", else M/d, with no weekday
    // and no year even before this one (its YQ format, no-year formatter;
    // TASK-0451).
    function when(iso) {
        const d = new Date(iso)
        if (isNaN(d)) return ""
        const days = Math.round((dayStart(new Date()) - dayStart(d)) / 86400000)
        const time = pane.th.time(d)
        if (days === 0) return time
        if (days === 1) return qsTr("Yesterday, %1").arg(time)
        return pane.th.dateNoYear(d)
    }
    function group(iso) {
        const d = new Date(iso), n = new Date()
        const months = (n.getFullYear() - d.getFullYear()) * 12 + n.getMonth() - d.getMonth()
        return months <= 0 ? qsTr("This month") : months === 1 ? qsTr("Last month") : qsTr("Older")
    }
    // Two lines of `text` at `width`, ellipsised, with the terms marked.
    function clamped(text, width) {
        const words = String(text || "").split(/\s+/).filter(w => !!w)
        const lines = []
        let cur = "", i = 0
        for (; i < words.length && lines.length < 2; i++) {
            const next = cur ? cur + " " + words[i] : words[i]
            if (rowMetrics.advanceWidth(next) <= width) { cur = next; continue }
            if (cur) { lines.push(cur); cur = "" }
            if (lines.length === 2) break
            cur = words[i]
            while (rowMetrics.advanceWidth(cur) > width && cur.length > 1) {
                let k = cur.length
                while (k > 1 && rowMetrics.advanceWidth(cur.slice(0, k)) > width) k--
                lines.push(cur.slice(0, k)); cur = cur.slice(k)
                if (lines.length === 2) break
            }
        }
        const cut = i < words.length || (lines.length === 2 && !!cur)
        if (lines.length < 2 && cur) { lines.push(cur); cur = "" }
        if (cut && lines.length) {
            let last = lines[lines.length - 1]
            while (last.length && rowMetrics.advanceWidth(last + "…") > width) last = last.slice(0, -1)
            lines[lines.length - 1] = last.replace(/\s+$/, "") + "…"
        }
        return lines.map(l => pane.th.markText(l, terms)).join("<br>")
    }
    // Bold the terms (a file row's second line).
    function bolded(text) { return pane.th.escMarked(text, pane.th.termPattern(terms), "$1<b>$2</b>") }
    FontMetrics { id: rowMetrics; font.family: pane.th.font; font.pixelSize: 14 }
    FontMetrics { id: chipMetrics; font.family: pane.th.font; font.pixelSize: 12; font.weight: Font.DemiBold }
    FontMetrics { id: plainChip; font.family: pane.th.font; font.pixelSize: 12 }

    Rectangle { z: 3; width: pane.th.tableBorder; height: parent.height; color: pane.th.pick("#E0E0E0", "#3D3D3D", "#000000") }

    // A header button.
    component PaneAction: Rectangle {
        id: pa
        property alias icon: paIcon.name
        signal clicked()
        width: 32; height: 31.3; radius: pane.th.radius
        color: paHover.hovered ? pane.th.hover : "transparent"
        HoverHandler { id: paHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: pa.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) pa.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) pa.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) pa.clicked() }
        FocusOutline {}
        Accessible.onPressAction: pa.clicked()
        FluentIcon { id: paIcon; anchors.centerIn: parent; size: 20; color: pane.th.onFill(pa, pane.th.textStrong) }
        Accessible.role: Accessible.Button
    }

    Item {
        id: head
        x: 0.67; width: parent.width - 0.67; height: pane.headerHeight
        Text {
            x: 20.7 - 0.67; anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: pane.findTitle
            font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.text
            Accessible.role: Accessible.Heading
        }
        PaneAction {
            x: pane.width - 48 - (pane.windowed ? 14 : 0) - 0.67; anchors.verticalCenter: parent.verticalCenter
            icon: "dismiss-20"; Accessible.name: qsTr("Close %1").arg(pane.findTitle)
            onClicked: pane.closed()
        }
    }

    // The keyword box.
    Rectangle {
        id: box
        x: 12.7; y: pane.boxY; width: pane.width - 24.7 - (pane.windowed ? 13.3 : 0); height: 32; radius: 4
        color: pane.th.surface
        border.color: boxHover.hovered ? pane.th.strokeHover : pane.th.stroke; border.width: 0.67
        HoverHandler { id: boxHover; cursorShape: Qt.IBeamCursor }
        Rectangle {
            anchors.bottom: parent.bottom; x: 1; width: parent.width - 2
            height: field.activeFocus ? 2 : pane.th.tableBorder
            color: field.activeFocus ? pane.th.brand : pane.th.textSecondary
        }
        TextInput {
            id: field
            x: 12; width: parent.width - 12 - 45
            anchors.verticalCenter: parent.verticalCenter
            font.family: pane.th.font; font.pixelSize: 14
            color: pane.th.text
            selectionColor: pane.th.selectionFill; selectedTextColor: pane.th.text
            clip: true
            onTextChanged: typing.restart()
            activeFocusOnTab: true
            Keys.onReturnPressed: { typing.stop(); pane.run() }
            Keys.onEnterPressed: { typing.stop(); pane.run() }
            Keys.onEscapePressed: pane.closed()
            Keys.onDownPressed: CellRows.goTo(hitKeys, 0, 0)
            Text {
                visible: !field.text
                text: qsTr("Enter a search keyword...")
                font: field.font; color: pane.th.textSecondary
            }
            Accessible.role: Accessible.EditableText
            Accessible.name: pane.findTitle
        }
        // Teams searches as you type, a moment after the last key.
        Timer { id: typing; interval: 400; onTriggered: pane.run() }
        FluentIcon {
            visible: !field.text
            anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter
            name: "search-20"; size: 20; color: pane.th.textStrong
        }
        Text {
            id: clearText
            visible: !!field.text
            anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
            text: qsTr("Clear")
            font.family: pane.th.font; font.pixelSize: 14; color: pane.th.brand
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            function press() { field.text = ""; typing.stop(); pane.run(); field.forceActiveFocus() }
            TapHandler { onTapped: clearText.press() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) clearText.press() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) clearText.press() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) clearText.press() }
            FocusOutline { anchors.margins: -4; over: null }
            Accessible.onPressAction: clearText.press()
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Clear")
        }
    }

    // A filter pill.
    component Chip: Rectangle {
        id: chip
        /// Off: its icon (16) and chevron, or (wide, or Type) its text and
        /// chevron; on: brand, its label (or type icon, or icon) and ×.
        property string icon: ""
        property string text: ""          // the name shown when wide (Type always)
        property string label: ""         // what it's set to, when on
        property string typeIcon: ""      // a coloured type icon when on
        property bool on: false
        property bool chevron: true
        property bool mode: false         // Messages / Files: brand, no ×
        property bool wide: false
        property string name: ""
        signal clicked()
        signal cleared()
        /// Which filter it is, "" Messages / Files.
        property string key: ""
        // keyboard-group: its two stops are items of the RovingRow the pills are in (chips)
        readonly property alias face: face
        readonly property alias clearer: clearer
        readonly property bool texted: (wide || !icon) && !!text
        readonly property real textWidth: Math.ceil((mode ? chipMetrics : plainChip).advanceWidth(text))
        // Teams' pills (measured): Messages 54 (wide: icon 10, text 30,
        // chevron 2 after, 10 right); Date / From 54 (wide: text 12,
        // chevron 2 after, 12 right); Attachment / Mentions 36 (wide: icon
        // 6, text 22, 10 right); on: the label 12 in with 4 after, or the
        // icon in 30, then × (18 / 16).
        readonly property real labelWidth: mode ? (wide ? 30 + textWidth + 2 + 12 + 10 : 54)
                                          : on && label ? 10 + 2 + Math.ceil(chipMetrics.advanceWidth(label)) + 2 + 4
                                          : on ? 30
                                          : texted ? (chevron ? 12 + textWidth + 2 + 12 + 12 : 22 + textWidth + 10)
                                          : chevron ? 54 : 36
        width: labelWidth + (on && !mode ? (label ? 18 : 16) : 0)
        height: 24; radius: 12
        color: on || mode ? (chipHover.hovered || dismissHover.hovered ? pane.th.brandHover : pane.th.brand) : chipHover.hovered ? pane.th.pick("#DCE0FA", "#3D3E66", "#1AEBFF") : pane.th.brandTint
        readonly property color ink: on || mode ? "#FFFFFF" : pane.th.text
        Item {
            id: face
            width: chip.labelWidth; height: parent.height
            HoverHandler { id: chipHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: chip.clicked() }
            onActiveFocusChanged: if (activeFocus) pane.keysChip = chip.key
            FocusOutline { radius: 12 }
            Accessible.role: Accessible.Button
            Accessible.name: chip.name
            Accessible.onPressAction: chip.clicked()
            // Off (or the mode pill).
            FluentIcon {
                visible: (!chip.on || chip.mode) && !!chip.icon && (chip.mode || !chip.texted || !chip.chevron)
                x: chip.mode ? 10 : chip.texted ? 6 : chip.chevron ? 12 : 10
                anchors.verticalCenter: parent.verticalCenter
                name: chip.icon; size: 16; color: pane.th.onFill(chip, chip.ink)
            }
            Text {
                visible: (!chip.on || chip.mode) && chip.texted && (chip.wide || !chip.mode)
                x: chip.mode ? 30 : chip.chevron ? 12 : 22
                anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: chip.text; font.family: pane.th.font; font.pixelSize: 12
                font.weight: chip.mode ? Font.DemiBold : Font.Normal; color: pane.th.onFill(chip, chip.ink)
            }
            FluentIcon {
                visible: (!chip.on || chip.mode) && chip.chevron
                x: chip.mode ? (chip.wide ? 30 + chip.textWidth + 2 : 32) : chip.texted ? 12 + chip.textWidth + 2 : 30
                anchors.verticalCenter: parent.verticalCenter
                name: "chevron-down-20"; size: 12; color: pane.th.onFill(chip, chip.ink)
            }
            // On: its label, type icon or icon.
            Text {
                visible: chip.on && !chip.mode && !!chip.label
                x: 12; anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: chip.label; font.family: pane.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: pane.th.onFill(chip, chip.ink)
            }
            FluentIcon {
                visible: chip.on && !chip.mode && !chip.label
                x: chip.typeIcon ? 6 : 10; anchors.verticalCenter: parent.verticalCenter
                name: chip.typeIcon || chip.icon; size: chip.typeIcon ? 20 : 16; color: pane.th.onFill(chip, chip.ink)
            }
        }
        Item {
            id: clearer
            visible: chip.on && !chip.mode
            x: chip.labelWidth; width: chip.width - chip.labelWidth; height: parent.height
            HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: chip.cleared() }
            onActiveFocusChanged: if (activeFocus) pane.keysChip = chip.key
            FocusOutline {}
            Accessible.onPressAction: chip.cleared()
            FluentIcon { x: 0; anchors.verticalCenter: parent.verticalCenter; name: "dismiss-20"; size: 12; color: pane.th.onFill(chip, "#FFFFFF") }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Clear")
        }
    }

    readonly property var typeNames: ({ excel: qsTr("Excel"), images: qsTr("Images"), loop: qsTr("Loop"), onenote: qsTr("OneNote"), pdf: qsTr("PDF"), powerpoint: qsTr("PowerPoint"), text: qsTr("Text file"), word: qsTr("Word") })
    readonly property var typeKeys: ["excel", "images", "loop", "onenote", "pdf", "powerpoint", "text", "word"]
    readonly property var typeIcons: ({ excel: "ft-xlsx-20", images: "ft-photo-20", loop: "ft-loop-20", onenote: "ft-one-20", pdf: "ft-pdf-20", powerpoint: "ft-pptx-20", text: "ft-txt-20", word: "ft-docx-20" })
    function dateLabel() {
        switch (dateKey) {
        case "today": return qsTr("Today")
        case "yesterday": return qsTr("Yesterday")
        case "week": return qsTr("This week")
        case "month": return qsTr("This month")
        case "custom": return pane.th.date(customFrom) + " - " + pane.th.date(customTo)
        }
        return ""
    }
    // The pills after Messages / Files: those on, in order, then the rest.
    readonly property var chipKeys: {
        const all = files ? ["date", "from", "type"] : ["date", "from", "attachment", "mentions"]
        const on = activeOrder.filter(k => all.indexOf(k) >= 0)
        return on.concat(all.filter(k => on.indexOf(k) < 0))
    }
    function isOn(k) {
        return k === "date" ? !!dateKey : k === "from" ? !!person : k === "type" ? !!fileType : k === "attachment" ? attachment : mentions
    }
    function clear(k) {
        if (k === "date") dateKey = ""
        else if (k === "from") person = null
        else if (k === "type") fileType = ""
        else if (k === "attachment") attachment = false
        else mentions = false
        setActive(k, false)
        run()
    }

    RovingRow {
        id: chips
        // (Each pill's face and its Clear, in the order they lie.)
        function gather() {
            const all = [modeChip.face]
            for (let i = 0; i < chipRep.count; i++) {
                const c = chipRep.itemAt(i) as Chip
                if (c) all.push(c.face, c.clearer)
            }
            items = all
        }
        Component.onCompleted: gather()
        x: 12.7; y: pane.boxY + 44; spacing: 8
        Chip {
            id: modeChip
            mode: true; on: true; wide: pane.wide
            icon: pane.files ? "document-20" : "chat-bubbles-20"
            text: pane.files ? qsTr("Files") : qsTr("Messages")
            name: pane.files ? qsTr("Files") : qsTr("Messages")
            onClicked: modeMenu.openList(face.activeFocus)
            KeysRadioMenu {
                id: modeMenu
                y: parent.height + 4
                items: [{ label: qsTr("Messages"), checked: !pane.files }, { label: qsTr("Files"), checked: pane.files }]
                onPicked: i => {
                    close()
                    if ((i === 1) === pane.files) return
                    pane.files = i === 1
                    pane.setActive(pane.files ? "attachment" : "type", false)
                    pane.setActive(pane.files ? "mentions" : "type", false)
                    pane.attachment = false; pane.mentions = false; pane.fileType = ""
                    pane.run()
                }
            }
        }
        Repeater {
            id: chipRep
            model: pane.chipKeys
            onItemAdded: Qt.callLater(chips.gather)
            Chip {
                id: fc
                required property string modelData
                key: modelData
                on: pane.isOn(modelData)
                wide: pane.wide
                chevron: modelData !== "attachment" && modelData !== "mentions"
                text: ({ date: qsTr("Date"), from: qsTr("From"), attachment: qsTr("Attachment"), mentions: qsTr("Mentions"), type: qsTr("Type") })[modelData]
                icon: ({ date: "calendar-ltr-20", from: "person-20", attachment: "attach-20", mentions: "mention-20", type: "" })[modelData]
                label: modelData === "date" ? (on ? pane.dateLabel() : "")
                     : modelData === "from" ? (on && pane.person ? pane.person.name : "")
                     : pane.wide && on && (modelData === "attachment" || modelData === "mentions") ? text : ""
                typeIcon: modelData === "type" && on ? pane.typeIcons[pane.fileType] : ""
                name: ({ date: on ? qsTr("Date %1.").arg(pane.dateLabel()) : qsTr("Date filter"), from: on && pane.person ? qsTr("From %1").arg(pane.person.name) : qsTr("From filter"),
                         attachment: qsTr("Attachment"), mentions: qsTr("Mentions"), type: on ? qsTr("File type %1 selected").arg(pane.typeNames[pane.fileType]) : qsTr("File Type filter") })[modelData]
                onClicked: {
                    if (modelData === "attachment") { pane.attachment = !pane.attachment; pane.setActive("attachment", pane.attachment); pane.run() }
                    else if (modelData === "mentions") { pane.mentions = !pane.mentions; pane.setActive("mentions", pane.mentions); pane.run() }
                    else if (modelData === "date") { datePop.anchorTo(fc); datePop.byKeys = face.activeFocus; datePop.open() }
                    else if (modelData === "from") { fromPop.anchorTo(fc); fromPop.open() }
                    else { const keys = face.activeFocus; typeMenu.x = fc.x + chips.x; typeMenu.open(); typeMenu.focusRing = keys }
                }
                onCleared: pane.clear(modelData)
            }
        }
    }
    MenuPopup {
        id: typeMenu
        y: chips.y + 24 + 4
        perItemIcons: true
        items: pane.typeKeys.map(k => ({ label: pane.typeNames[k], icon: pane.typeIcons[k] }))
        onPicked: i => { close(); pane.fileType = pane.typeKeys[i]; pane.setActive("type", true); pane.run() }
    }
    // The line under the pills, across the pane over whatever the list
    // shows (Teams desktop 26304/26334: 1 px at 153, #F0F0F0, Dark #3D3D3D,
    // High contrast white; TASK-0704).
    Rectangle { z: 2; x: 0.67; y: Math.round(pane.listY); width: parent.width - 0.67; height: 1; color: pane.th.pick("#F0F0F0", "#3D3D3D", "#FFFFFF") }
    Rectangle { visible: pane.windowed; x: 0.67; y: pane.headerHeight; width: parent.width - 0.67; height: pane.th.tableBorder; color: pane.th.pick("#E0E0E0", "#3D3D3D", "#000000") }

    // Date ▾ (254 x 336.7, under the pill, its right edge on the pill's):
    // Today, Yesterday, This week, This month (32 tall, 16 in), a line,
    // From / To (12) with their date fields (222.7 x 32, #F5F5F5), then
    // Clear and Apply.
    Popup {
        id: datePop
        /// Opened by a key it has the keyboard, by the mouse not.
        property bool byKeys: false
        focus: byKeys
        signal toPresets()
        onOpened: if (byKeys) toPresets()
        onClosed: byKeys = false
        function anchorTo(item) { const p = item.mapToItem(pane, 0, 0); x = p.x + item.width - width; y = p.y + item.height }
        width: 254; height: 336.7; padding: 0
        property bool fromSet: false
        property date fromDate: new Date()
        property date toDate: new Date()
        onAboutToShow: {
            datePopInside.active = true
            fromSet = pane.dateKey === "custom"
            fromDate = pane.dateKey === "custom" ? pane.customFrom : new Date()
            toDate = pane.dateKey === "custom" ? pane.customTo : new Date()
        }
        background: FluentSurface { depth: 16; radius: 4; color: pane.th.surface }
        // What it shows, made when it first opens (TASK-0492).
        Loader {
            id: datePopInside
            active: false
            width: datePop.availableWidth; height: datePop.availableHeight
            sourceComponent: Component {
                Item {
                    width: datePop.availableWidth; height: datePop.availableHeight
                RovingColumn {
                    id: presets
                    items: [presetRep]
                    Connections {
                        target: datePop
                        function onToPresets() {
                            // (On the choice made, or the first.)
                            presets.current = presetRep.itemAt(Math.max(0, ["today", "yesterday", "week", "month"].indexOf(pane.dateKey)))
                            presets.forceActiveFocus(Qt.TabFocusReason)
                        }
                    }
                    x: 0.67; y: 6.7; width: parent.width - 1.33
                    Repeater {
                        id: presetRep
                        model: [{ k: "today", l: qsTr("Today") }, { k: "yesterday", l: qsTr("Yesterday") }, { k: "week", l: qsTr("This week") }, { k: "month", l: qsTr("This month") }]
                        Rectangle {
                            id: hcFill1
                            required property var modelData
                            width: parent.width; height: 32
                            color: dh.hovered ? pane.th.pick("#F5F5F5", "#2E2E2E", "#1AEBFF") : pane.dateKey === modelData.k ? pane.th.pick("#EBEBEB", "#383838", "#000000") : "transparent"
                            Text { x: 16; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: parent.modelData.l; font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(hcFill1, pane.th.text) }
                            HoverHandler { id: dh; cursorShape: Qt.PointingHandCursor }
                            function press() { pane.dateKey = modelData.k; pane.setActive("date", true); datePop.close(); pane.run() }
                            TapHandler { onTapped: hcFill1.press() }
                            FocusOutline {}
                            Accessible.onPressAction: hcFill1.press()
                            Accessible.role: Accessible.ListItem
                            Accessible.selected: pane.dateKey === modelData.k
                            Accessible.name: modelData.l
                        }
                    }
                }
                Rectangle { x: 0.67; y: 144.7; width: parent.width - 1.33; height: pane.th.tableBorder; color: pane.th.pick("#E0E0E0", "#3D3D3D", "#000000") }
                Text { x: 15.7; y: 161.7; text: qsTr("From"); font.family: pane.th.font; font.pixelSize: 12; color: pane.th.text }
                DatePickerField {
                    x: 15.7; y: 181.7; width: 222.7
                    activeFocusOnTab: true
                    filled: true; format: "dddd, MMMM d, yyyy"; iconSize: 16; iconRight: 6
                    empty: !datePop.fromSet; placeholder: qsTr("Select a Date")
                    date: datePop.fromDate; maxDate: datePop.toDate
                    onPicked: d => { datePop.fromDate = d; datePop.fromSet = true }
                }
                Text { x: 15.7; y: 225; text: qsTr("To"); font.family: pane.th.font; font.pixelSize: 12; color: pane.th.text }
                DatePickerField {
                    x: 15.7; y: 245; width: 222.7
                    activeFocusOnTab: true
                    filled: true; format: "dddd, MMMM d, yyyy"; iconSize: 16; iconRight: 6
                    date: datePop.toDate; minDate: datePop.fromSet ? datePop.fromDate : new Date(1900, 0, 1); maxDate: new Date()
                    onPicked: d => datePop.toDate = d
                }
                Rectangle {
                    id: hcFill2
                    x: 79.6; y: 289; width: 54.7; height: 32; radius: 4
                    readonly property bool usable: datePop.fromSet || !!pane.dateKey
                    color: usable && clh.hovered ? pane.th.hover : "transparent"
                    Text { anchors.centerIn: parent; text: qsTr("Clear"); font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(hcFill2, parent.usable ? pane.th.text : pane.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                    HoverHandler { id: clh; cursorShape: parent.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    function press() { datePop.fromSet = false; datePop.toDate = new Date(); if (pane.dateKey) { datePop.close(); pane.clear("date") } }
                    TapHandler { enabled: parent.usable; onTapped: hcFill2.press() }
                    activeFocusOnTab: usable || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, hcFill2.usable)) hcFill2.press() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, hcFill2.usable)) hcFill2.press() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, hcFill2.usable)) hcFill2.press() }
                    FocusOutline {}
                    Accessible.onPressAction: if (hcFill2.usable) hcFill2.press()
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Clear the Selected Date Range")
                }
                Rectangle {
                    id: hcFill3
                    x: 142.3; y: 289; width: 96; height: 32; radius: 4
                    readonly property bool usable: datePop.fromSet
                    color: usable ? (aph.hovered ? pane.th.brandHover : pane.th.brandFill) : pane.th.pick("#F0F0F0", "#2E2E2E", "#000000")
                    Text { anchors.centerIn: parent; text: qsTr("Apply"); font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.onFill(hcFill3, parent.usable ? "#FFFFFF" : pane.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                    HoverHandler { id: aph; cursorShape: parent.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    function press() { pane.customFrom = datePop.fromDate; pane.customTo = datePop.toDate; pane.dateKey = "custom"; pane.setActive("date", true); datePop.close(); pane.run() }
                    TapHandler { enabled: parent.usable; onTapped: hcFill3.press() }
                    activeFocusOnTab: usable || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, hcFill3.usable)) hcFill3.press() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, hcFill3.usable)) hcFill3.press() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, hcFill3.usable)) hcFill3.press() }
                    FocusOutline {}
                    Accessible.onPressAction: if (hcFill3.usable) hcFill3.press()
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Apply the Selected Date Range")
                }
                }
            }
        }
    }

    // From ▾ (254 wide, padding 16 / 12): "Filter by person" (230 x 33.3,
    // #F5F5F5) and the people who match (50 tall: their 32 px picture at
    // 12, the name 14 and address 12, the match bold).
    Popup {
        id: fromPop
        // (No meeting's people: a filter from the directory; what is typed in it stays when a
        // meeting's masking tightens. TASK-0642.)
        property bool keepOnMasking: true
        function anchorTo(item) { const p = item.mapToItem(pane, 0, 0); x = p.x + item.width - width; y = p.y + item.height }
        focus: true
        /// The person Up and Down went to, by their MRI ("": none, and Enter
        /// takes the first who matches what was typed): a channel's answers
        /// come in after the typing, and Enter takes the one marked
        /// (mark_key.mjs, TASK-1272).
        property string marked: ""
        readonly property int current: MarkKey.at(people, marked, p => p.mri)
        function mark(i) {
            if (i < 0 || i >= people.length) return
            marked = people[i].mri
            fromList.positionViewAtIndex(i, ListView.Contain)
            who.Accessible.announce(people[i].name || "")
        }
        function takeMarked() {
            const e = MarkKey.enter(people, marked, p => p.mri, who.text.trim() !== "")
            if (e) { if (e.take !== undefined) pick(people[e.take]); else mark(e.mark) }
        }
        width: 254; padding: 0
        /// A big chat's people scroll inside the pane, as the Organizer list
        /// of a channel's Meetings pane does.
        readonly property real listHeight: Math.min(people.length * 50, Math.max(150, pane.height - y - 66.7 - 24))
        height: 66.7 + (people.length ? listHeight + 8 : 0)
        onOpened: { who.text = ""; who.forceActiveFocus() }
        readonly property var people: {
            const q = who.text.trim().toLowerCase()
            if (pane.isChannel) {
                if (!q) return []
                try {
                    const r = JSON.parse(Backends.chat.findPeopleJson || "{}")
                    return r.keyword && r.keyword.toLowerCase() === q ? r.people || [] : []
                } catch (e) { return [] }
            }
            // (Picked by name: nobody no lookup named, TASK-1350.)
            const named = pane.members.filter(m => m.me || !!m.name)
            return named.filter(m => !q || (m.name || "").toLowerCase().split(/\s+/).some(w => w.startsWith(q))
                                    || (m.name || "").toLowerCase().startsWith(q) || (m.mail || "").toLowerCase().startsWith(q))
        }
        background: FluentSurface { depth: 16; radius: 4; color: pane.th.surface }
        Rectangle {
            x: 12.7; y: 16.7; width: 230; height: 33.3; radius: 4
            color: pane.th.pick("#F5F5F5", "#141414", "#000000")
            Rectangle { anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: who.activeFocus ? 2 : pane.th.tableBorder; color: who.activeFocus ? pane.th.brand : pane.th.textSecondary }
            TextInput {
                id: who
                x: 14.6; width: parent.width - 26
                anchors.verticalCenter: parent.verticalCenter
                font.family: pane.th.font; font.pixelSize: 14; color: pane.th.text
                clip: true
                onTextChanged: { fromPop.marked = ""; if (pane.isChannel) peopleTimer.restart() }
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) fromPop.takeMarked() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) fromPop.takeMarked() }
                Keys.onDownPressed: fromPop.mark(fromPop.current + 1)
                Keys.onUpPressed: fromPop.mark(Math.max(0, fromPop.current - 1))
                Keys.onTabPressed: fromPop.close()
                Keys.onBacktabPressed: fromPop.close()
                Keys.onEscapePressed: fromPop.close()
                Text { visible: !who.text; text: qsTr("Filter by person"); font: who.font; color: pane.th.textSecondary }
                Accessible.role: Accessible.EditableText
                Accessible.name: qsTr("Filter by person")
            }
            Timer { id: peopleTimer; interval: 250; onTriggered: Backends.chat.findPeople(pane.chatId, who.text) }
        }
        function pick(p) { pane.person = { name: p.name, mail: p.mail, mri: p.mri }; pane.setActive("from", true); close(); pane.run() }
        ListView {
            id: fromList
            x: 16.7; y: 54; width: 222; height: fromPop.listHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            // keyboard-group: the field above keeps the keyboard; Up and Down mark a row there, Enter takes it
            model: fromPop.people
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                    id: prow
                    required property var modelData
                    required property int index
                    readonly property bool me: (modelData.mri || "").toLowerCase() === (Backends.core.userMri || "").toLowerCase()
                    width: 222; height: 50; radius: 4
                    color: ph.hovered || fromPop.current === index ? pane.th.pick("#F5F5F5", "#2E2E2E", "#1AEBFF") : "transparent"
                    Avatar { x: 12; anchors.verticalCenter: parent.verticalCenter; size: 32; name: prow.modelData.name || ""; photoId: prow.modelData.mri || "" }
                    Text {
                        x: 60; y: 7; width: parent.width - 68
                        textFormat: Text.StyledText; elide: Text.ElideRight
                        text: prow.me ? ("%1 " + qsTr("(You)", "autosuggest:k9m83y7y2")).arg(pane.boldPrefix(prow.modelData.name || "", who.text)) : pane.boldPrefix(prow.modelData.name || "", who.text)
                        font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(prow, pane.th.textStrong)
                    }
                    Text {
                        x: 60; y: 27.5; width: parent.width - 68
                        textFormat: Text.StyledText; elide: Text.ElideRight
                        text: pane.boldPrefix(prow.modelData.mail || "", who.text)
                        font.family: pane.th.font; font.pixelSize: 12; color: pane.th.onFill(prow, pane.th.textSecondary)
                    }
                    HoverHandler { id: ph; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: fromPop.pick(prow.modelData) }
                    Accessible.role: Accessible.ListItem
                    Accessible.name: (modelData.name || "") + " " + (modelData.mail || "")
                    Accessible.selected: fromPop.current === index
                    Accessible.onPressAction: fromPop.pick(prow.modelData)
                }
        }
    }
    // The typed start of each word in bold.
    function boldPrefix(t, q) {
        q = String(q || "").trim()
        if (!q) return pane.th.esc(t)
        const re = new RegExp("(^|[\\s.@-])(" + q.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + ")", "gi")
        return pane.th.escMarked(t, re, "$1<b>$2</b>")
    }

    // Results.
    ListView {
        id: list
        x: 0.67; y: pane.listY; width: parent.width - 0.67; height: parent.height - y - feedbackBar.height
        clip: true
        visible: !pane.idle && pane.hits.length > 0
        model: pane.rows
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { id: bar; policy: ScrollBar.AsNeeded }
        readonly property real rowWidth: width - 4 * 2 - (bar.visible && !pane.files ? 14 : 0)
        onContentYChanged: if (contentY + height > contentHeight - 200) pane.more()
        // One Tab stop (cell_rows.mjs), its rows the results alone, not the
        // months' headings.
        QtObject {
            id: hitKeys
            /// The keyboard's result, its place among them, and what it is on
            /// there.
            property string at: ""
            property int atIndex: 0
            property int col: 0
            readonly property var places: pane.rows.map((r, i) => r.heading ? -1 : i).filter(i => i >= 0)
            readonly property int count: places.length
            function keyOf(i) { const h = pane.rows[places[i]]; return [h.id, h.file_url || h.url, h.time].join("|") }
            function rowAt(i) {
                list.forceLayout()
                // (The current row stays made while it's scrolled away.)
                list.currentIndex = places[i]
                // (The first with its month above it.)
                if (i === 0) list.positionViewAtBeginning()
                else list.positionViewAtIndex(places[i], ListView.Contain)
                return list.itemAtIndex(places[i])
            }
            function emptied() { field.forceActiveFocus(Qt.OtherFocusReason) }
        }
        function settle() { if (CellRows.unsettled(list, focusedItem)) CellRows.settled(hitKeys, hitKeys) }
        readonly property Item focusedItem: Window.activeFocusItem
        onFocusedItemChanged: if (CellRows.unsettled(list, focusedItem)) Qt.callLater(list.settle)
        activeFocusOnTab: count > 0 || activeFocus
        keyNavigationEnabled: false
        highlightMoveDuration: 0
        // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
        Keys.onPressed: e => {
            if (CellRows.unsettled(list, focusedItem)) return
            if (e.key === Qt.Key_Up && hitKeys.atIndex === 0) { field.forceActiveFocus(Qt.BacktabFocusReason); e.accepted = true; return }
            e.accepted = CellRows.keyPressed(hitKeys, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction())
        }
        Keys.onEscapePressed: field.forceActiveFocus()
        delegate: Item {
            id: hitRow
            required property var modelData
            required property int index
            readonly property bool heading: !!modelData.heading
            readonly property bool isFile: !!modelData.file_name
            readonly property bool picked: !heading && pane.selectedId === modelData.id
            readonly property bool me: (modelData.sender_mri || "").toLowerCase() === (Backends.core.userMri || "").toLowerCase()
            // A channel post (not a reply): "{who} posted" with the post
            // icon, its subject in bold, then the subject and text.
            readonly property bool posted: !heading && !isFile && pane.isChannel && (!modelData.parent_id || modelData.parent_id === modelData.id)
            readonly property bool hasSubject: posted && !!modelData.subject
            readonly property var member: pane.members.find(m => (m.mri || "").toLowerCase() === (modelData.sender_mri || "").toLowerCase()) || null
            /// What the keyboard stops on.
            readonly property var cells: heading ? [] : [hcFill4, moreBtn]
            width: list.width
            height: heading ? 17.1 + 16 : isFile ? 54 : 12 + textBlock.y + textBlock.height + 8
            function open() {
                if (heading) return
                if (isFile) { Backends.core.openExternal(modelData.url); return }
                pane.selectedId = modelData.id
                // (The host may hide the pane for it: focusField.)
                pane.jumped = list.activeFocus
                pane.jumpTo(modelData, pane.terms)
                if (pane.visible) pane.jumped = false
            }
            Text {
                visible: hitRow.heading
                x: 12; y: 8; textFormat: Text.PlainText; text: hitRow.modelData.heading || ""
                font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textSecondary
                lineHeight: 17.1; lineHeightMode: Text.FixedHeight
                Accessible.role: Accessible.Heading
            }
            Rectangle {
                id: hcFill4
                visible: !hitRow.heading
                x: 4; width: list.rowWidth; height: parent.height; radius: 3
                color: hitRow.picked ? pane.th.pick("#EBEBEB", "#3D3D3D", "#000000") : rowHover.hovered || (list.activeFocus && list.currentIndex === hitRow.index) ? pane.th.pick("#FAFAFA", "#2E2E2E", "#1AEBFF") : "transparent"
                HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { list.currentIndex = hitRow.index; hitRow.open() } }
                FocusOutline { radius: 3; z: 1 }
                Accessible.role: Accessible.ListItem
                Accessible.name: hitRow.isFile ? qsTr("%1 by %2").arg(hitRow.modelData.file_name || "").arg(hitRow.modelData.sender_name || "")
                                    : (hitRow.me ? qsTr("You") : hitRow.modelData.sender_name || "") + ", " + pane.when(hitRow.modelData.time) + ", " + (hitRow.modelData.text || "")
                Accessible.description: qsTr("Press enter to open message, then Escape to return back to the search results")
                Accessible.onPressAction: hitRow.open()

                // A message.
                Item {
                    visible: !hitRow.isFile
                    x: 8; y: 12; width: parent.width - 16; height: parent.height - 12
                    Avatar {
                        size: 28
                        name: hitRow.modelData.sender_name || ""
                        photoId: hitRow.modelData.sender_mri || ""
                        presence: hitRow.member ? hitRow.member.presence || "" : ""
                    }
                    FluentIcon {
                        visible: hitRow.posted
                        x: 41; y: 1; size: 16; name: "textbox-20"; color: pane.th.onFill(hcFill4, pane.th.textStrong)
                    }
                    Text {
                        x: hitRow.posted ? 59.1 : 40; width: parent.width - x - timeText.width - 8; height: 16
                        textFormat: Text.PlainText
                        text: hitRow.posted ? qsTr("%1 posted").arg(hitRow.me ? qsTr("You") : hitRow.modelData.sender_name || "") : (hitRow.me ? qsTr("You") : hitRow.modelData.sender_name || "")
                        elide: Text.ElideRight
                        font.family: pane.th.font; font.pixelSize: 12; color: pane.th.onFill(hcFill4, pane.th.textSecondary)
                    }
                    Text {
                        visible: hitRow.hasSubject
                        x: 41; y: 24.2; width: parent.width - 41
                        textFormat: Text.RichText
                        text: hitRow.hasSubject ? pane.th.markText(hitRow.modelData.subject, pane.terms) : ""
                        elide: Text.ElideRight; maximumLineCount: 1
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.onFill(hcFill4, pane.th.text)
                    }
                    Text {
                        id: timeText
                        anchors.right: parent.right; height: 16
                        textFormat: Text.PlainText
                        text: pane.when(hitRow.modelData.time)
                        font.family: pane.th.font; font.pixelSize: 12; color: pane.th.onFill(hcFill4, pane.th.textSecondary)
                    }
                    Text {
                        id: textBlock
                        x: hitRow.posted ? 41 : 40; y: hitRow.hasSubject ? 48.2 : hitRow.posted ? 24.2 : 18.7; width: parent.width - x
                        textFormat: Text.RichText
                        text: pane.clamped(hitRow.modelData.text, width)
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(hcFill4, pane.th.text)
                    }
                    Rectangle { y: parent.height - 0.67; width: parent.width; height: pane.th.tableBorder; color: pane.th.pick("#D1D1D1", "#525252", "#000000") }
                }

                // A file.
                Item {
                    visible: hitRow.isFile
                    anchors.fill: parent
                    FluentIcon {
                        x: 8; y: 11; size: 32
                        name: pane.fileIcon(hitRow.modelData.file_type, hitRow.modelData.file_name, 32)
                    }
                    Text {
                        x: 55; y: 8; width: parent.width - 55 - 48; height: 20
                        textFormat: Text.PlainText
                        text: hitRow.modelData.file_name || ""
                        elide: Text.ElideRight
                        font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(hcFill4, pane.th.text)
                    }
                    Text {
                        x: 55; y: 30; width: parent.width - 55 - 48; height: 16
                        textFormat: Text.StyledText; elide: Text.ElideRight
                        text: pane.bolded((hitRow.modelData.sender_name || "") + ", " + pane.when(hitRow.modelData.time))
                        font.family: pane.th.font; font.pixelSize: 12; color: pane.th.onFill(hcFill4, pane.th.textSecondary)
                    }
                    Rectangle {
                        id: moreBtn
                        x: parent.width - 8 - 32; y: 11; width: 32; height: 32; radius: 4
                        color: mh.hovered ? pane.th.hover : "transparent"
                        FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 20; color: pane.th.onFill([moreBtn, hcFill4], pane.th.textStrong) }
                        HoverHandler { id: mh; cursorShape: Qt.PointingHandCursor }
                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: fileMenu.open() }
                        FocusOutline {}
                        // (The menu's own outline shows when a key opened it.)
                        Accessible.onPressAction: { fileMenu.open(); fileMenu.focusRing = true }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("More options")
                        MenuPopup {
                            id: fileMenu
                            // (Its row goes while it is open when the results are made again: no parent then.)
                            x: parent ? parent.width - width : 0; y: parent ? parent.height + 4 : 0; width: 180
                            readonly property bool loop: /\.(loop|fluid)$/i.test(hitRow.modelData.file_name || "")
                            items: [{ key: "browser", label: qsTr("Open in Browser"), icon: "globe-20" }]
                                .concat(loop ? [] : [{ key: "download", label: qsTr("Download"), icon: "arrow-download-20" }])
                                .concat([{ key: "link", label: qsTr("Copy link"), icon: "link-20" }, { key: "favorite", label: qsTr("Favorite"), icon: "star-20" }])
                            onPicked: i => {
                                close()
                                const key = items[i].key
                                if (key === "browser") Backends.core.openExternal(hitRow.modelData.url)
                                else if (key === "download") Backends.chat.findFileAction("download", hitRow.modelData.file_url || hitRow.modelData.url)
                                else if (key === "link") { Backends.core.copyText(hitRow.modelData.url); Backends.core.statusText = qsTr("Link copied") }
                                else Backends.chat.findFileAction("favorite", hitRow.modelData.file_url || hitRow.modelData.url)
                            }
                        }
                    }
                }
            }
        }
        footer: Item {
            width: list.width; height: pane.result && pane.result.loading && pane.hits.length ? 40 : 8
            BusyIndicator { anchors.centerIn: parent; width: 24; height: 24; running: parent.height > 8; visible: running }
        }
    }
    BusyIndicator {
        anchors.horizontalCenter: parent.horizontalCenter; y: 200
        width: 32; height: 32
        running: !pane.idle && !!pane.result && pane.result.loading && !pane.hits.length
        visible: running
    }

    // Before a search, and when nothing is found.
    Item {
        id: emptyState
        readonly property bool none: !pane.idle && !!pane.result && !pane.result.loading && !pane.hits.length
        visible: pane.idle || none
        x: 0.67; width: parent.width - 0.67; y: pane.listY; height: parent.height - y - feedbackBar.height
        Image {
            asynchronous: true
            id: art
            anchors.horizontalCenter: parent.horizontalCenter; y: 12.3; width: 220; height: 220
            sourceSize: Qt.size(440, 440)
            source: visible ? emptyState.none ? "../assets/illustrations/search-exclamation-l-standard.svg" : "../assets/illustrations/search-keywords-l-standard.svg" : ""
        }
        Text {
            id: emptyTitle
            anchors.horizontalCenter: parent.horizontalCenter; y: art.y + art.height + 10; width: 220
            horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            lineHeight: 25.7; lineHeightMode: Text.FixedHeight
            textFormat: Text.PlainText
            text: emptyState.none ? (pane.result && pane.result.error ? qsTr("Something went wrong") : pane.noResultsTitle) : pane.idleTitle
            font.family: pane.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: pane.th.text
        }
        Text {
            // 208 wide, as Teams desktop 26304's (TASK-0704): the idle hint
            // breaks after "shared".
            anchors.horizontalCenter: parent.horizontalCenter; y: emptyTitle.y + emptyTitle.height + 10; width: 208
            horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            lineHeight: 16; lineHeightMode: Text.FixedHeight
            textFormat: Text.PlainText
            text: emptyState.none ? (pane.result && pane.result.error ? pane.result.error : pane.noResultsHint)
                                  : pane.idleHint
            font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textSecondary
        }
    }

    // Teams' "Send feedback 👍 👎" footer (36 tall, #FAFAFA, padding 8 12
    // 8 0, at the right: "Send feedback" 12 #616161, then This was helpful
    // and Didn't help, 16 px, 8 apart). They open OST's feedback form
    // (Give a compliment / Report a problem) with the search filled in.
    Rectangle {
        id: feedbackBar
        x: 0.67; width: parent.width - 0.67; height: 36
        anchors.bottom: parent.bottom
        color: pane.th.pick("#FAFAFA", "#1A1A1A", "#000000")
        function context() {
            const bits = [pane.files ? "Files" : "Messages"]
            if (pane.dateKey) bits.push(Backends.core.englishText(pane.dateLabel()))
            if (pane.person) bits.push("From " + pane.person.name)
            if (pane.attachment) bits.push("Attachment")
            if (pane.mentions) bits.push("Mentions")
            if (pane.fileType) bits.push(Backends.core.englishText(pane.typeNames[pane.fileType]))
            const n = pane.result ? pane.result.total : 0
            return "Find in " + pane.place + (pane.query ? ": \u201c" + pane.query + "\u201d" : "") + " (" + bits.join(", ") + "), " + n + (n === 1 ? " result" : " results")
        }
        RovingRow {
            items: [thumbs]
            anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
            spacing: 8
            Text { height: 20; verticalAlignment: Text.AlignVCenter; text: qsTr("Send feedback"); font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textSecondary }
            Repeater {
                id: thumbs
                model: [{ icon: "thumb-like-20", name: qsTr("This was helpful"), kind: "compliment", ink: pane.th.pick("#BDBDBD", "#5C5C5C") },
                        { icon: "thumb-dislike-20", name: qsTr("Didn't help"), kind: "problem"
, ink: pane.th.textStrong }]
                Item {
                    id: thumb
                    required property var modelData
                    function press() { Backends.core.requestFeedback(modelData.kind, "Find in " + pane.place, feedbackBar.context()) }
                    width: 16; height: 20
                    FluentIcon { y: 2; size: 16; name: parent.modelData.icon; color: thh.hovered ? pane.th.brand : parent.modelData.ink }
                    HoverHandler { id: thh; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: thumb.press() }
                    FocusOutline { anchors.margins: -3; over: null }
                    Accessible.onPressAction: thumb.press()
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.name
                }
            }
        }
    }

    // A file's type icon (Fluent's file type icons).
    function fileIcon(type, name, size) {
        const t = String(type || String(name || "").split(".").pop()).toLowerCase()
        const kind = t === "doc" || t === "docx" ? "docx" : t === "xls" || t === "xlsx" ? "xlsx" : t === "ppt" || t === "pptx" ? "pptx"
                   : t === "pdf" ? "pdf" : t === "one" || t === "onepart" || t === "onetoc2" ? "one" : t === "loop" || t === "fluid" ? "loop"
                   : t === "txt" ? "txt" : ["png", "jpg", "jpeg", "gif", "bmp", "webp"].indexOf(t) >= 0 ? "photo" : "genericfile"
        return "ft-" + kind + "-" + size
    }

    function runForTest(q) { field.text = q; typing.stop(); run() }
    function datePopForTest() { const c = chips.children.find(c => c.name && c.name.startsWith("Date")); if (c) { datePop.anchorTo(c); datePop.open() } }
    function pickDateForTest(k) { datePop.close(); dateKey = k; setActive("date", true); run() }
    function fromPopForTest() { const c = chips.children.find(c => c.name && c.name.startsWith("From")); if (c) { fromPop.anchorTo(c); fromPop.open() } }
    function closePopsForTest() { datePop.close(); fromPop.close() }
    function fromPeopleForTest() { return fromPop.people }
    function toggleForTest(k) { if (k === "attachment") attachment = !attachment; else mentions = !mentions; setActive(k, k === "attachment" ? attachment : mentions); run() }
    function chipKeysForTest() { return chipKeys }
}
