// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "cell_rows.mjs" as CellRows
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress
import "roving.mjs" as Roving

// Reminder ▸ Add email reminder: Outlook's "Email reminder" dialog (Teams
// desktop on winpc, 2026-11-24, CSS px): 660 x 600, white, radius 2, over a
// 40 % black veil; "Email reminder" 21/600 #616161 at 30, 30 (50 tall),
// Close (a 16 px brand ✕ in 32 x 32) at 598, 30; "Add an email reminder to
// stay on top of this event." 14 px at 30, 80 over a #F0F0F0 line; each
// reminder "Remind me: 15 minutes before" (a custom time "Remind me: Wed
// 11/25/2026 at 9:15 AM") 14 px at 60 with its message under it (#8A8A8A,
// "(No Message)" when none) and Edit / Remove (16 px brand) at 574 and 606;
// "+ Add email reminder" (brand) under them. Adding or editing one: the
// mail glyph at 30, "Remind me:" and its dropdown, underlined together
// (0.67 #F0F0F0, 39.67 down, 1 px past the dropdown) (a list 129.73 wide 5
// under it, rows 36 tall, the text 7.67 in, the picked one #DCDFFA: At time
// of event, 5, 15, 30 minutes, 1, 2, 12 hours, 1 day, 1 week before, a 1 px
// #F0F0F0 divider, Custom); Custom adds a date (157 x 32 at 30, 58.17, a
// calendar glyph at its end, Outlook's month under it: 220 x 296, today
// brand, past days #D1D1D1, the picked day on #F0F0F0) and a time (157 x
// 31 at 217, typed or picked from a list of half hours 120 x 180), both
// starting at the event's start and underlined #F0F0F0, and moves the rest
// 54 down; "Enter a reminder message here (optional)" (570 x 61.33, a 0.67
// #F0F0F0 edge), a meeting's "Send to attendees", Save (80 x 32 brand) and
// Discard (87.13 x 32, #F5F5F5). Each Save and Remove is saved at once
// (InboxReminders; a custom time as its minutes before the event).
// By keyboard (TASK-0857): Close, the reminders (one Tab stop: Up and Down from
// one to the next, Left and Right between its Edit and Remove), then the one
// being edited, field by field, or Add. A list opens on what is chosen, the
// arrows only moving in it; the month takes the arrows by day and week, Page Up
// and Page Down by month. Edited, saved or discarded, the keyboard is back on
// the reminder's Edit, or on Add; after a Remove, which is saved at once, on
// the next one's Edit, never on its Remove.
Popup {
    id: dlg
    // (No meeting's people: an email reminder; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// A meeting (it has attendees): Send to attendees.
    property bool meeting: false
    /// The event's start (Custom's times are from it).
    property date eventStart: new Date()
    signal saved(var list)
    parent: Overlay.overlay
    modal: true; focus: true; padding: 0
    x: (parent.width - width) / 2; y: Math.max(16, (parent.height - height) / 2)
    width: 660; height: 600
    closePolicy: Popup.CloseOnEscape
    background: Rectangle { radius: 2; color: dlg.th.surface; PopupStart {} }
    Overlay.modal: Rectangle { color: dlg.th.dialogScrim }
    property var list: []
    /// The row being edited (-1 a new one, -2 none).
    property int editing: -2
    property int offset: 15
    /// Custom picked: the reminder's date and time.
    property bool custom: false
    property date customAt: new Date()
    function openFor(l) { list = (l || []).slice(); editing = -2; offset = 15; custom = false; message.text = ""; toAll = false; reminders.at = ""; open() }
    function finish() { close() }
    property bool toAll: false
    readonly property var offsets: [0, 5, 15, 30, 60, 120, 720, 1440, 10080]
    function presetLabel(m) {
        // Outlook's list words them as its Reminder menu does ("1 hour
        // before", not "1 hours before").
        const l = { "0": qsTr("At time of event"), "5": qsTr("5 minutes before"), "15": qsTr("15 minutes before"), "30": qsTr("30 minutes before"),
            "60": qsTr("1 hour before"), "120": qsTr("2 hours before"), "720": qsTr("12 hours before"), "1440": qsTr("1 day before"),
            "10080": qsTr("1 week before") }[String(m)]
        if (l) return l
        if (m === 0) return qsTr("At time of event")
        if (m < 60) return qsTr("%n minutes before", "", m)
        if (m < 1440) return qsTr("%n hours before", "", m / 60)
        if (m < 10080) return qsTr("%n days before", "", m / 1440)
        return qsTr("%n weeks before", "", m / 10080)
    }
    /// A reminder's time: a preset's words, else the day and time it
    /// goes ("Wed 11/25/2026 at 9:15 AM").
    function offsetLabel(m) {
        if (offsets.indexOf(m) >= 0) return presetLabel(m)
        const d = new Date(eventStart.getTime() - m * 60000)
        return qsTr("%1 at %2").arg(dlg.th.fmtDate(d, "ddd M/d/yyyy")).arg(dlg.th.fmtTime(d, "h:mm AP"))
    }
    function edit(i) {
        const keys = keysIn(reminders) ? contentItem.Window.activeFocusItem : null
        editing = i; const r = list[i]; offset = r.offset; message.text = r.message || ""; toAll = r.sendOption === "AllAttendees"
        custom = offsets.indexOf(r.offset) < 0
        if (custom) customAt = new Date(eventStart.getTime() - r.offset * 60000)
        if (!keys) return
        offsetBox.forceActiveFocus(Qt.TabFocusReason)
        // (Hidden now: Shift+Tab back in mustn't land on it.)
        keys.focus = false
    }
    function add() {
        const keys = addButton.activeFocus
        editing = -1; offset = 15; custom = false; message.text = ""; toAll = false
        if (keys) offsetBox.forceActiveFocus(Qt.TabFocusReason)
    }
    function keysIn(it) { return FocusWithin.within(contentItem.Window.activeFocusItem, it) }
    /// The fields are gone: the keyboard, if it was in them, to where they came
    /// from (Edit of reminder `was`, or Add).
    function editDone(keys, was) {
        if (!keys) return
        if (was >= 0) CellRows.goTo(reminders, was, 0)
        else addButton.forceActiveFocus(Qt.TabFocusReason)
    }
    function discard() {
        const keys = keysIn(editRow), was = editing
        editing = -2; custom = false; message.text = ""
        editDone(keys, was)
    }
    function pickCustom() { custom = true; customAt = new Date(eventStart) }
    function saveRow() {
        const keys = keysIn(editRow), was = editing
        const m = custom ? Math.round((eventStart.getTime() - customAt.getTime()) / 60000) : offset
        const r = { id: editing >= 0 ? (list[editing].id || "") : "", offset: m, message: message.text.trim(), sendOption: toAll ? "AllAttendees" : "User" }
        const l = list.slice()
        if (editing >= 0) l[editing] = r; else l.push(r)
        list = l; editing = -2; custom = false; message.text = ""
        editDone(keys, was)
        saved(list)
    }
    // (The keyboard's reminder is the one that goes: no other is it. One
    // above the reminder being edited moves that one's row up: `editing` is
    // its row, and Save would write over the one after it.)
    function removeRow(i) {
        reminders.at = "-"
        if (editing >= 0 && i < editing) editing--
        list = list.filter((_, j) => j !== i)
        saved(list)
    }
    /// A typed time ("9:15 AM", "21:15") on Custom's day.
    function setTyped(t) {
        const m = /^\s*(\d{1,2})(?::(\d{2}))?\s*([ap])?\.?\s*m?\.?\s*$/i.exec(t)
        if (!m) return false
        let h = +m[1], mi = +(m[2] || 0)
        if (m[3]) { h = h % 12 + (m[3].toLowerCase() === "p" ? 12 : 0) }
        if (h > 23 || mi > 59) return false
        const d = new Date(customAt); d.setHours(h, mi, 0, 0); customAt = d
        return true
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: dlg.th.focusRing(over)
    }
    // A list under its field: opened by a key it has the keyboard, by the
    // mouse not. Esc, Tab and a pick close it, and the focus is back on the
    // field (Qt's Popup sees to that).
    component PickPopup: Popup {
        property bool byKeys: false
        focus: byKeys
        function openByKeys() { byKeys = true; open() }
        onClosed: byKeys = false
    }
    component ReminderRow: Item {
        required property var modelData
        required property int index
        /// What the keyboard stops on: Edit, Remove.
        property var cells: []
    }
    readonly property color underline: dlg.th.pick("#F0F0F0", "#3D3D3D", "#FFFFFF")

    Text { x: 30; y: 30; width: 568; height: 50; verticalAlignment: Text.AlignTop; text: qsTr("Email reminder"); font.family: dlg.th.font; font.pixelSize: 21; font.weight: Font.DemiBold; color: dlg.th.textSecondary; Accessible.role: Accessible.Heading }
    KeyStop {
        th: dlg.th; label: qsTr("Close"); radius: 4
        x: 598; y: 30; width: 32; height: 32
        onClicked: dlg.finish()
        FluentIcon { anchors.centerIn: parent; name: "dismiss-16"; size: 16; color: dlg.th.brand }
    }
    Text { x: 30; y: 80; width: 600; height: 40; text: qsTr("Add an email reminder to stay on top of this event."); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary }
    Rectangle { x: 30; y: 138.67; width: 600; height: dlg.th.tableBorder; color: dlg.underline }
    Column {
        x: 30; y: 139.33; width: 600; spacing: 0
        FocusScope {
            id: reminders
            width: 600; height: remindersInner.height
            // One Tab stop (cell_rows.mjs): the keyboard's reminder, its place
            // among those shown, and what it is on there. Only this dialog
            // changes the list, so a reminder's number tells it.
            property string at: ""
            property int atIndex: 0
            property int col: 0
            /// (The one being edited isn't shown.)
            readonly property var shown: dlg.list.map((_, i) => i).filter(i => i !== dlg.editing)
            readonly property int count: shown.length
            function keyOf(i) { return String(shown[i]) }
            function rowAt(i) { remindersInner.forceLayout(); return remindersRep.itemAt(shown[i]) as ReminderRow }
            function emptied() { (dlg.editing === -2 ? addButton : offsetBox).forceActiveFocus(Qt.OtherFocusReason) }
            function settle() { CellRows.settled(reminders, focusedItem) }
            readonly property Item focusedItem: Window.activeFocusItem
            onFocusedItemChanged: if (CellRows.unsettled(reminders, focusedItem)) Qt.callLater(reminders.settle)
            activeFocusOnTab: count > 0 || activeFocus
            // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
            Keys.onPressed: e => { e.accepted = CellRows.keyPressed(reminders, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
        Column {
        id: remindersInner
        width: 600
        Repeater {
            id: remindersRep
            model: dlg.list
            ReminderRow {
                id: rrow
                cells: rbtns.count === 2 ? [rbtns.itemAt(0), rbtns.itemAt(1)] : []
                visible: dlg.editing !== index
                width: 600; height: visible ? 69.34 : 0
                FluentIcon { x: 0; y: 17.34; name: "mail-20"; size: 17; color: dlg.th.textSecondary }
                Text { x: 30; y: 15.67; width: 506; height: 18.67; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: qsTr("Remind me: %1").arg(dlg.offsetLabel(rrow.modelData.offset)); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary }
                Text { x: 30; y: 40; width: 506; height: 18.67; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; textFormat: Text.PlainText; text: rrow.modelData.message || qsTr("(No Message)"); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.pick("#8A8A8A", "#ADADAD", "#FFFFFF") }
                Repeater {
                    id: rbtns
                    model: [["edit-16", qsTr("Edit email reminder"), 544], ["delete-16", qsTr("Remove email reminder"), 576]]
                    Item {
                        id: rbtn
                        signal clicked()
                        required property var modelData
                        x: modelData[2] - 8; y: 9; width: 32; height: 32
                        FluentIcon { anchors.centerIn: parent; name: rbtn.modelData[0]; size: 16; color: dlg.th.brand }
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        onClicked: if (rbtn.modelData[0] === "edit-16") dlg.edit(rrow.index); else dlg.removeRow(rrow.index)
                        TapHandler { onTapped: rbtn.clicked() }
                        FocusOutline {}
                        Accessible.role: Accessible.Button
                        Accessible.name: rbtn.modelData[1]
                        // (Which one: every row has the same two.)
                        Accessible.description: qsTr("Remind me: %1").arg(dlg.offsetLabel(rrow.modelData.offset))
                        Accessible.onPressAction: rbtn.clicked()
                    }
                }
            }
        }
        }
        }
        // Adding or editing one.
        Item {
            id: editRow
            visible: dlg.editing !== -2
            readonly property real shift: dlg.custom ? 54 : 0
            width: 600; height: visible ? (dlg.meeting ? 199.33 : 163.33) + shift : 0
            FluentIcon { x: 0; y: 16.34; name: "mail-20"; size: 17; color: dlg.th.textSecondary; Accessible.name: qsTr("Email reminder") }
            Text { id: remindLabel; x: 30; y: 14.67; height: 20; verticalAlignment: Text.AlignVCenter; text: qsTr("Remind me:"); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary }
            // Outlook's underline under "Remind me:" and its dropdown (the
            // pair's 0.67 #F0F0F0 bottom edge, 1 px past the dropdown; the
            // same while hovered, focused or open).
            Rectangle { x: remindLabel.x; y: 39.67; width: remindLabel.implicitWidth + offsetBox.width + 1; height: dlg.th.tableBorder; color: dlg.underline }
            KeyStop {
                id: offsetBox
                th: dlg.th; label: qsTr("Remind me:") + " " + offsetText.text; radius: 4
                onClicked: if (byMouse) offsetList.open(); else offsetList.openByKeys()
                x: remindLabel.x + remindLabel.implicitWidth; y: 14.67; width: offsetText.implicitWidth + 34; height: 20
                color: dlg.th.surface
                Text { id: offsetText; x: 6; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: dlg.custom ? qsTr("Custom") : dlg.presetLabel(dlg.offset); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary }
                // Fabric's thin ChevronDown (12 px, in a box 20 from the
                // end): a 45° chevron 10.8 wide and 5.4 deep, 0.77 thick
                // (measured on winpc).
                Canvas {
                    x: parent.width - 20; y: 5; width: 12; height: 9
                    readonly property color ink: dlg.th.textSecondary
                    onInkChanged: requestPaint()
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        ctx.strokeStyle = ink
                        ctx.lineWidth = 0.77
                        ctx.beginPath()
                        ctx.moveTo(1.05, 1.93); ctx.lineTo(6.45, 7.33); ctx.lineTo(11.85, 1.93)
                        ctx.stroke()
                    }
                }
                Keys.onDownPressed: e => { e.accepted = !!(e.modifiers & Qt.AltModifier); if (e.accepted) offsetList.openByKeys() }
                Accessible.role: Accessible.ComboBox
                // Outlook's (Fabric) dropdown list.
                PickPopup {
                    id: offsetList
                    /// The options the keyboard stops on (not the divider).
                    readonly property var stops: dlg.offsets.map((_, i) => i).concat([dlg.offsets.length + 1])
                    property int at: 0
                    function goTo(i) { at = i; const o = optRep.itemAt(stops[i]); if (o) o.forceActiveFocus(Qt.TabFocusReason) }
                    onOpened: if (byKeys) goTo(dlg.custom ? stops.length - 1 : Math.max(0, dlg.offsets.indexOf(dlg.offset)))
                    function pick(m) { if (m === -2) dlg.pickCustom(); else { dlg.custom = false; dlg.offset = m } close() }
                    y: offsetBox.height + 5; padding: 0
                    width: 129.73; height: optCol.height
                    background: FluentSurface { depth: 8; radius: 0; color: dlg.th.surface }
                    Column {
                        id: optCol
                        width: 129.73
                        // keyboard-group: Up and Down go round the options, Home and End, Enter or Space picks
                        Keys.onPressed: e => {
                            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { if (KeyPress.acts(e)) offsetList.pick(offsetList.at < dlg.offsets.length ? dlg.offsets[offsetList.at] : -2) }
                            else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) offsetList.close()
                            else {
                                const to = Roving.gridStep(e.key, offsetList.at, offsetList.stops.length, 1)
                                if (to < 0) return
                                offsetList.goTo(to)
                            }
                            e.accepted = true
                        }
                        Repeater {
                            id: optRep
                            model: dlg.offsets.map(m => [m, dlg.presetLabel(m)]).concat([[-1, ""], [-2, qsTr("Custom")]])
                            Item {
                                id: opt
                                required property var modelData
                                readonly property bool divider: modelData[0] === -1
                                readonly property bool picked: modelData[0] === -2 ? dlg.custom : !dlg.custom && dlg.offset === modelData[0]
                                width: 129.73; height: divider ? 1 : 36
                                Rectangle { anchors.fill: parent; visible: !opt.divider; color: opt.picked ? dlg.th.pick("#DCDFFA", "#2F2F4A", "#1AEBFF") : optHover.hovered ? dlg.th.rowHover : "transparent" }
                                Rectangle { anchors.fill: parent; visible: opt.divider; color: dlg.underline }
                                Text { visible: !opt.divider; x: 7.67; height: 36; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: opt.modelData[1]; font.family: dlg.th.font; font.pixelSize: 14; color: opt.picked ? dlg.th.text : dlg.th.textSecondary }
                                HoverHandler { id: optHover; enabled: !opt.divider; cursorShape: Qt.PointingHandCursor }
                                TapHandler {
                                    enabled: !opt.divider
                                    onTapped: offsetList.pick(opt.modelData[0])
                                }
                                FocusOutline {}
                                Accessible.onPressAction: if (!opt.divider) offsetList.pick(opt.modelData[0])
                                Accessible.role: opt.divider ? Accessible.Separator : Accessible.ListItem
                                Accessible.name: opt.modelData[1]
                                Accessible.selected: opt.picked
                            }
                        }
                    }
                }
            }
            // Custom's date and time.
            KeyStop {
                th: dlg.th; label: qsTr("Select a date"); radius: 4
                visible: dlg.custom
                onClicked: if (byMouse) datePop.open(); else datePop.openByKeys()
                Accessible.description: dateText.text
                x: 30; y: 58.17; width: 157; height: 32
                Text { id: dateText; x: 8; height: 32; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: dlg.th.fmtDate(dlg.customAt, "M/d/yyyy"); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary }
                FluentIcon { x: 133; y: 7; name: "calendar-20"; size: 18; color: dlg.th.pick("#8A8A8A", "#ADADAD", "#FFFFFF") }
                Rectangle { y: 31; width: 157; height: 1; color: dlg.underline }
                Keys.onDownPressed: e => { e.accepted = !!(e.modifiers & Qt.AltModifier); if (e.accepted) datePop.openByKeys() }
                Accessible.role: Accessible.ComboBox
                PickPopup {
                    id: datePop
                    onAboutToShow: { cursor = dlg.customAt; month = monthOf(dlg.customAt) }
                    onOpened: if (byKeys) focusCursor()
                    function monthOf(d) { return new Date(d.getFullYear(), d.getMonth(), 1) }
                    /// The keyboard's day; it follows the month shown (the same
                    /// day of it, its last, or today where that has gone by).
                    property date cursor: new Date()
                    onMonthChanged: {
                        const onDay = FocusWithin.within(contentItem.Window.activeFocusItem, days)
                        if (monthOf(cursor).getTime() !== month.getTime()) {
                            const d = new Date(month.getFullYear(), month.getMonth(), Math.min(cursor.getDate(), new Date(month.getFullYear(), month.getMonth() + 1, 0).getDate()))
                            // (thisMonth isn't told yet, here.)
                            cursor = d < today && monthOf(today).getTime() === month.getTime() ? today : d
                        }
                        if (onDay) focusCursor()
                    }
                    function focusCursor() { const c = dayRep.itemAt(month.getDay() + cursor.getDate() - 1); if (c) c.forceActiveFocus(Qt.TabFocusReason) }
                    function goTo(d) { cursor = d; month = monthOf(d); focusCursor() }
                    function pick(day) { const d = new Date(day); d.setHours(dlg.customAt.getHours(), dlg.customAt.getMinutes(), 0, 0); dlg.customAt = d; close() }
                    /// An arrow (a day, a week), Page Up or Page Down (a month)
                    /// on the day `c`; not from a day still to come to one gone by.
                    function dayKey(e, c) {
                        if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return false
                        const by = e.key === Qt.Key_Left ? -1 : e.key === Qt.Key_Right ? 1 : e.key === Qt.Key_Up ? -7 : e.key === Qt.Key_Down ? 7 : 0
                        const months = e.key === Qt.Key_PageUp ? -1 : e.key === Qt.Key_PageDown ? 1 : 0
                        if (!by && !months) return false
                        const y = c.getFullYear(), m = c.getMonth()
                        const d = by ? new Date(y, m, c.getDate() + by) : new Date(y, m + months, Math.min(c.getDate(), new Date(y, m + months + 1, 0).getDate()))
                        if (d >= today || c < today) goTo(d)
                        return true
                    }
                    y: 37; padding: 0; width: 220; height: 296
                    background: FluentSurface { depth: 8; radius: 0; color: dlg.th.surface }
                    property date month: new Date()
                    readonly property date today: { const t = new Date(); t.setHours(0, 0, 0, 0); return t }
                    readonly property bool thisMonth: month.getFullYear() === today.getFullYear() && month.getMonth() === today.getMonth()
                    Text { x: 22; y: 16.67; height: 18.67; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: dlg.th.fmtDate(datePop.month, "MMMM yyyy"); font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: dlg.th.textSecondary }
                    Repeater {
                        model: [["arrow-up-16", -1, 160, qsTr("Go to previous month")], ["arrow-down-16", 1, 188, qsTr("Go to next month")]]
                        KeyStop {
                            id: mnav
                            required property var modelData
                            readonly property bool off: modelData[1] < 0 && datePop.thisMonth
                            th: dlg.th; label: modelData[3]; radius: 4; enabledState: !off
                            onClicked: datePop.month = new Date(datePop.month.getFullYear(), datePop.month.getMonth() + modelData[1], 1)
                            x: modelData[2] - 6; y: 12; width: 24; height: 28
                            FluentIcon { anchors.centerIn: parent; name: mnav.modelData[0]; size: 12; color: mnav.off ? dlg.th.pick("#D1D1D1", "#5C5C5C", "#3FF23F") : dlg.th.textSecondary }
                        }
                    }
                    Repeater {
                        model: 7
                        Text {
                            required property int index
                            x: 12 + index * 28; y: 44; width: 28; height: 28
                            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                            textFormat: Text.PlainText
                            text: Qt.locale().dayName(index, Locale.NarrowFormat); font.family: dlg.th.font; font.pixelSize: 12; color: dlg.th.textSecondary
                        }
                    }
                    Item {
                    id: days
                    Repeater {
                        id: dayRep
                        model: 42
                        Item {
                            id: dcell
                            required property int index
                            readonly property date day: { const f = new Date(datePop.month); f.setDate(1 - f.getDay() + index); return f }
                            readonly property bool past: day < datePop.today
                            readonly property bool isToday: day.getTime() === datePop.today.getTime()
                            readonly property bool picked: day.toDateString() === dlg.customAt.toDateString()
                            visible: Math.floor(index / 7) < Math.ceil((datePop.month.getDay() + new Date(datePop.month.getFullYear(), datePop.month.getMonth() + 1, 0).getDate()) / 7)
                            x: 12 + (index % 7) * 28; y: 72 + Math.floor(index / 7) * 28; width: 28; height: 28
                            Rectangle { visible: dcell.picked && !dcell.isToday; anchors.fill: parent; radius: 2; color: dlg.underline }
                            Rectangle { id: todayFill; visible: dcell.isToday; x: 2; y: 2; width: 24; height: 24; radius: 12; color: dlg.th.brand }
                            Text {
                                anchors.centerIn: parent; textFormat: Text.PlainText; text: dcell.day.getDate()
                                font.family: dlg.th.font; font.pixelSize: 12; font.weight: dcell.isToday ? Font.DemiBold : Font.Normal
                                color: dlg.th.onFill(todayFill, dcell.isToday ? "white" : dcell.past ? dlg.th.pick("#D1D1D1", "#5C5C5C", "#3FF23F") : dlg.th.textSecondary)
                            }
                            TapHandler {
                                enabled: !dcell.past
                                onTapped: datePop.pick(dcell.day)
                            }
                            activeFocusOnTab: day.toDateString() === datePop.cursor.toDateString() || activeFocus
                            Keys.onPressed: e => { e.accepted = datePop.dayKey(e, dcell.day) }
                            Keys.onReturnPressed: e => { if (KeyPress.acts(e, !dcell.past)) datePop.pick(dcell.day) }
                            Keys.onEnterPressed: e => { if (KeyPress.acts(e, !dcell.past)) datePop.pick(dcell.day) }
                            Keys.onSpacePressed: e => { if (KeyPress.acts(e, !dcell.past)) datePop.pick(dcell.day) }
                            FocusOutline {}
                            Accessible.role: Accessible.Button
                            Accessible.name: dlg.th.fmtDate(dcell.day, "d, MMMM, yyyy")
                            Accessible.onPressAction: if (!dcell.past) datePop.pick(dcell.day)
                        }
                    }
                    }
                    KeyStop {
                        th: dlg.th; label: qsTr("Go to today"); radius: 4; enabledState: !datePop.thisMonth
                        x: 164.88; y: 265; width: 39.13; height: 30
                        onClicked: { datePop.cursor = datePop.today; datePop.month = datePop.monthOf(datePop.today) }
                        Text { anchors.centerIn: parent; text: qsTr("Today"); font.family: dlg.th.font; font.pixelSize: 12; color: datePop.thisMonth ? dlg.th.pick("#D1D1D1", "#5C5C5C", "#3FF23F") : dlg.th.textSecondary }
                    }
                }
            }
            Item {
                visible: dlg.custom
                x: 217; y: 59.17; width: 157; height: 31
                TextInput {
                    id: timeInput
                    x: 8; width: 124; height: 31; verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                    font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary
                    text: dlg.th.fmtTime(dlg.customAt, "h:mm AP")
                    onEditingFinished: { if (!dlg.setTyped(text)) text = dlg.th.fmtTime(dlg.customAt, "h:mm AP") }
                    activeFocusOnTab: true
                    Keys.onDownPressed: timeList.openByKeys()
                    Accessible.role: Accessible.ComboBox
                    Accessible.name: qsTr("Select a time")
                    Accessible.onPressAction: timeList.openByKeys()
                }
                Item {
                    x: 132; width: 22; height: 30
                    FluentIcon { x: 5; y: 9; name: "chevron-down-12"; size: 12; color: dlg.th.textSecondary }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    // keyboard: Down in the field opens the list; the chevron is the field's own, no Tab stop
                    TapHandler { onTapped: timeList.open() }
                }
                Rectangle { y: 30; width: 157; height: 1; color: dlg.underline }
                PickPopup {
                    id: timeList
                    function pick(i) { const d = new Date(dlg.customAt); d.setHours(Math.floor(i / 2), i % 2 * 30, 0, 0); dlg.customAt = d; close() }
                    function goTo(i) {
                        // (The current row stays made while it's scrolled away.)
                        times.currentIndex = i
                        times.positionViewAtIndex(i, ListView.Contain)
                        if (times.currentItem) times.currentItem.forceActiveFocus(Qt.TabFocusReason)
                    }
                    y: 31; padding: 0; width: 120; height: 180
                    background: FluentSurface { depth: 8; radius: 0; color: dlg.th.surface }
                    onOpened: {
                        const now = Math.min(47, Math.floor((dlg.customAt.getHours() * 60 + dlg.customAt.getMinutes()) / 30))
                        times.positionViewAtIndex(now, ListView.Beginning)
                        if (byKeys) goTo(now)
                    }
                    ListView {
                        id: times
                        anchors.fill: parent; clip: true; boundsBehavior: Flickable.StopAtBounds
                        model: 48
                        keyNavigationEnabled: false
                        highlightMoveDuration: 0
                        // keyboard-group: Up and Down go round the times, Home and End, Enter or Space picks
                        Keys.onPressed: e => {
                            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { if (KeyPress.acts(e)) timeList.pick(times.currentIndex) }
                            else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) timeList.close()
                            else {
                                const to = Roving.gridStep(e.key, times.currentIndex, 48, 1)
                                if (to < 0) return
                                timeList.goTo(to)
                            }
                            e.accepted = true
                        }
                        ScrollBar.vertical: ScrollBar {}
                        delegate: Item {
                            id: trow
                            required property int index
                            readonly property bool picked: dlg.customAt.getHours() * 60 + dlg.customAt.getMinutes() === index * 30
                            width: 104.67; height: 36
                            Rectangle { anchors.fill: parent; color: trow.picked ? dlg.th.pick("#DCDFFA", "#2F2F4A", "#1AEBFF") : trowHover.hovered ? dlg.th.rowHover : "transparent" }
                            Text { id: trowText; x: 10.67; height: 36; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: dlg.th.fmtTime(new Date(2000, 0, 1, Math.floor(trow.index / 2), trow.index % 2 * 30), "h:mm AP"); font.family: dlg.th.font; font.pixelSize: 14; color: trow.picked ? dlg.th.text : dlg.th.textSecondary }
                            HoverHandler { id: trowHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: timeList.pick(trow.index) }
                            FocusOutline {}
                            Accessible.role: Accessible.ListItem; Accessible.selected: trow.picked
                            Accessible.name: trowText.text
                            Accessible.onPressAction: timeList.pick(trow.index)
                        }
                    }
                }
            }
            Rectangle {
                x: 30; y: 60 + editRow.shift; width: 570; height: 61.33; radius: 2
                color: dlg.th.surface; border.width: 0.67; border.color: message.activeFocus ? dlg.th.brand : dlg.underline
                TextEdit {
                    id: message
                    x: 8; y: 6; width: 554; height: 50
                    wrapMode: TextEdit.Wrap; clip: true; selectByMouse: true
                    font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary
                    activeFocusOnTab: true
                    // (Tab goes on, or back with Shift; it types no tab.)
                    Keys.onTabPressed: e => {
                        const on = !(e.modifiers & Qt.ShiftModifier)
                        message.nextItemInFocusChain(on).forceActiveFocus(on ? Qt.TabFocusReason : Qt.BacktabFocusReason)
                    }
                    Accessible.name: qsTr("Enter a reminder message here (optional)")
                    Text { visible: !message.text; text: qsTr("Enter a reminder message here (optional)"); font: message.font; color: dlg.th.pick("#8A8A8A", "#ADADAD", "#FFFFFF") }
                }
            }
            KeyStop {
                th: dlg.th; label: qsTr("Send to attendees"); radius: 2
                visible: dlg.meeting
                x: 30; y: 131.33 + editRow.shift; width: 24 + toAllText.implicitWidth; height: 24
                onClicked: dlg.toAll = !dlg.toAll
                Rectangle {
                    id: toAllBox
                    anchors.verticalCenter: parent.verticalCenter; width: 16; height: 16; radius: 2
                    color: dlg.toAll ? dlg.th.checkedFill : "transparent"; border.width: 0.67; border.color: dlg.toAll ? dlg.th.checkedFill : dlg.th.textSecondary
                    FluentIcon { visible: dlg.toAll; anchors.centerIn: parent; name: "checkmark-12"; size: 12; color: dlg.th.onFill(toAllBox, "white") }
                }
                Text { id: toAllText; x: 24; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Send to attendees"); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.textSecondary }
                Accessible.role: Accessible.CheckBox
                Accessible.checkable: true
                Accessible.checked: dlg.toAll
                Accessible.onToggleAction: dlg.toAll = !dlg.toAll
            }
            Row {
                x: 30; y: (dlg.meeting ? 167.33 : 131.33) + editRow.shift; spacing: 10
                KeyStop {
                    id: saveButton
                    th: dlg.th; label: qsTr("Save")
                    width: 80; height: 32; radius: 2; color: dlg.th.brandFill
                    onClicked: dlg.saveRow()
                    Text { anchors.centerIn: parent; text: qsTr("Save"); font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: dlg.th.onFill(saveButton, "white") }
                }
                KeyStop {
                    th: dlg.th; label: qsTr("Discard")
                    width: 87.13; height: 32; radius: 2; color: dlg.th.pick("#F5F5F5", "#2E2E2E", "#000000")
                    onClicked: dlg.discard()
                    Text { anchors.centerIn: parent; text: qsTr("Discard"); font.family: dlg.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: dlg.th.textSecondary }
                }
            }
        }
        KeyStop {
            id: addButton
            th: dlg.th; label: qsTr("Add email reminder"); radius: 4
            visible: dlg.editing === -2
            width: 600; height: 40
            onClicked: dlg.add()
            FluentIcon { x: 0.67; y: 22; name: "add-16"; size: 16; color: dlg.th.brand }
            Text { x: 24.67; y: 23; height: 14; verticalAlignment: Text.AlignVCenter; text: qsTr("Add email reminder"); font.family: dlg.th.font; font.pixelSize: 14; color: dlg.th.brand }
        }
    }
}
