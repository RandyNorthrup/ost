// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "date_grid.mjs" as DateGrid
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Fluent's DatePicker as Teams uses it (Pause notifications until, measured
// on winpc 2026-11-09):
// - the field: an outline input, 32 tall, radius 4, the date as M/d/yy
//   (14 px, 12 in) and calendar-ltr (20, #616161) 10 from the right;
// - its popup, left-aligned under the field: white, radius 4, shadow16,
//   440 x 241: the day picker (the month 14/28 semibold at 22, 16.7;
//   previous / next month 28 x 28 at 152 and 180; weekday letters 12/20 in
//   28 x 24 cells from 12, 44; days 24 x 24 from 14, 70 every 28; today a
//   20 px brand circle with white semibold digits; the chosen day #DCE0FA
//   with a brand 0.67 border, radius 4; other months' days #707070; days
//   outside min / max #BDBDBD and inert), a divider, and the month picker
//   (the year 14 semibold in a 140 x 28 button at 232.7, 12 that switches
//   to the years; previous / next year at 372.7 and 400.7; months 40 x 40
//   from 232.7, 44 every 52 across and 56 down; "Go to today" 12 px at
//   353.6, 211, greyed while today's month is shown).
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property date date: new Date()
    property date minDate: new Date(1900, 0, 1)
    property date maxDate: new Date(2999, 11, 31)
    activeFocusOnTab: !root.bare || root.activeFocus
    // (Bare, its owner's control has the name and the keys.)
    Accessible.ignored: root.bare
    Accessible.role: Accessible.ComboBox
    Accessible.name: root.bare ? "" : root.empty ? root.placeholder : qsTr("Date, %1").arg(root.th.fmtDate(root.date, root.format))
    // A form that names the field itself ("Start date", as Teams' form):
    // its date apart from that name (TASK-1161).
    Accessible.description: root.bare || root.empty ? "" : root.th.fmtDate(root.date, root.format)
    Accessible.focusable: !root.bare
    Accessible.onPressAction: if (!root.bare) root.openByKey()
    signal picked(date date)
    /// How the field writes the date, and Fluent's filled-darker look
    /// (Schedule message: #F5F5F5, the underline only).
    property string format: root.th.shortYearPattern
    property bool filled: false
    /// No date chosen yet: the placeholder shows (Find in chat's From).
    property bool empty: false
    property string placeholder: ""
    /// The calendar icon's size and its gap from the right.
    property int iconSize: 20
    property real iconRight: 10
    /// No field of its own: the owner draws it and calls openPicker()
    /// (OneDrive's share dialog's expiration date).
    property bool bare: false
    /// The month picker beside the days (Teams' custom reminder has none).
    property bool monthPicker: true
    /// The calendar stays inside the window (Duration ▸ Custom, at the
    /// window's right edge).
    property bool keepInWindow: false
    function openPicker() { popup.open() }
    /// Open as by the keyboard: the picker takes the focus, its day keys
    /// work, and closed it gives the focus back (an owner's own field, as
    /// the recurrence dialog's End date, TASK-0857.01).
    function openByKey() {
        popup.returnFocus = root.Window.activeFocusItem
        popup.keyOpened = true
        popup.open()
    }
    implicitWidth: 277.3; implicitHeight: 32

    function dayStart(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate()) }
    function sameDay(a, b) { return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate() }
    function inRange(d) { return dayStart(d) >= dayStart(minDate) && dayStart(d) <= dayStart(maxDate) }
    function monthInRange(y, m) { return new Date(y, m + 1, 0) >= dayStart(minDate) && new Date(y, m, 1) <= dayStart(maxDate) }
    /// The day `d`, or the nearest one that can be picked.
    function nearest(d) {
        const lo = dayStart(minDate), hi = dayStart(maxDate), day = dayStart(d)
        return day < lo ? lo : day > hi ? hi : day
    }
    readonly property var monthNames: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].map(m => Qt.locale().standaloneMonthName(m, Locale.LongFormat))
    readonly property var shortMonthNames: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11].map(m => Qt.locale().standaloneMonthName(m, Locale.ShortFormat))

    Rectangle {
        id: field
        visible: !root.bare
        anchors.fill: parent; radius: 4
        color: root.filled ? root.th.pick("#F5F5F5", "#141414", "#000000") : root.th.surface
        border.color: root.filled ? "transparent" : fieldHover.hovered ? root.th.strokeHover : root.th.stroke; border.width: 0.67
        Rectangle { anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: popup.opened ? 2 : root.th.tableBorder; color: popup.opened ? root.th.brand : root.th.textSecondary }
        Text {
            x: 12; anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: root.empty ? root.placeholder : root.th.fmtDate(root.date, root.format)
            font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(field, root.empty ? root.th.textSecondary : root.th.text)
        }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: root.iconRight; anchors.verticalCenter: parent.verticalCenter; name: "calendar-ltr-20"; size: root.iconSize; color: root.th.onFill(field, root.th.textSecondary) }
    }
    HoverHandler { id: fieldHover; enabled: !root.bare; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: !root.bare; onTapped: popup.opened ? popup.close() : popup.open() }
    FocusRing { th: root.th; visible: !root.bare && root.activeFocus }

    // The keyboard (TASK-1095, TASK-1162): with the focus on the field, Enter,
    // Space or Alt+Down opens the picker on the chosen day (or today); Esc
    // closes it and the focus goes back to the field.
    Keys.onPressed: e => {
        if (root.bare) return
        const plain = !(e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.ShiftModifier))
        const altDown = e.key === Qt.Key_Down && (e.modifiers & Qt.AltModifier) && !(e.modifiers & (Qt.ControlModifier | Qt.ShiftModifier))
        if (altDown || (plain && (e.key === Qt.Key_Space || e.key === Qt.Key_Return || e.key === Qt.Key_Enter))) {
            e.accepted = true
            if (KeyPress.acts(e)) root.openByKey()
        }
    }
    Popup {
        id: popup
        // (Opened by a click, it leaves the focus where it is.)
        property bool keyOpened: false
        property Item returnFocus: null
        focus: keyOpened
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        onClosed: { keyOpened = false; returnFocus = null }
        y: root.height + 0.67
        // (Shifted to stay in the window when asked: a field near its edge.)
        margins: root.keepInWindow ? 8 : -1
        padding: 0
        width: root.monthPicker ? 441.3 : 221.3; height: 242.3
        // What the pickers show (not the chosen date until a day is picked).
        property int year: root.date.getFullYear()
        property int month: root.date.getMonth()
        /// The first day of the month shown.
        readonly property date first: new Date(year, month, 1)
        /// The month picker's years, ten from this one.
        readonly property int decade: yearCursor - yearCursor % 10
        property bool years: false
        /// The keyboard's day, month and year.
        property date cursor: root.date
        property int monthCursor: root.date.getMonth()
        property int yearCursor: root.date.getFullYear()
        onAboutToShow: { years = false; show(root.nearest(root.empty ? new Date() : root.date)) }
        onOpened: if (keyOpened) focusCursor()
        readonly property PickerBody body: pickerLoader.item as PickerBody
        function focusCursor() { if (body) body.focusDay() }
        function focusCell() { if (body) body.focusCell() }
        function onDays() { return !!body && FocusWithin.within(body.Window.activeFocusItem, body.daysItem) }
        /// Closed from the keyboard: the focus is on the opener again before
        /// `picked` tells its owner, who may move it on (MeetingForm's
        /// "Choose an end date" gives it to the Until box).
        function closeToOpener() {
            const back = keyOpened ? returnFocus : null
            close()
            if (back && back.visible) back.forceActiveFocus(Qt.TabFocusReason)
        }
        function pick(d) {
            if (!root.inRange(d)) return
            closeToOpener()
            root.picked(d)
        }
        /// The month `m` of year `y`, or the year's nearest one with a day
        /// that can be picked.
        function clampMonth(y, m) {
            const lo = root.minDate, hi = root.maxDate
            return y === lo.getFullYear() && m < lo.getMonth() ? lo.getMonth() : y === hi.getFullYear() && m > hi.getMonth() ? hi.getMonth() : m
        }
        /// Show the day `d`'s month, with the keyboard's day on it.
        function show(d) {
            year = d.getFullYear(); month = d.getMonth()
            monthCursor = month; yearCursor = year
            cursor = d
        }
        /// Show another month. The keyboard's day follows it: the same day
        /// number there, else its last, and none that can't be picked. (Codex
        /// on #1043: the next arrow or Enter acted on a day not shown.) The
        /// focus goes along when it was on a day, or when asked.
        function showMonth(y, m, focusIt) {
            if (!root.monthInRange(y, m)) return
            const moves = focusIt || onDays()
            show(root.nearest(new Date(y, m, Math.min(cursor.getDate(), new Date(y, m + 1, 0).getDate()))))
            if (moves) focusCursor()
        }
        function stepMonth(by) { const d = new Date(year, month + by, 1); showMonth(d.getFullYear(), d.getMonth(), false) }
        function stepYear(by) { showMonth(year + by, clampMonth(year + by, month), false) }
        function clampYear(y) { return Math.max(root.minDate.getFullYear(), Math.min(root.maxDate.getFullYear(), y)) }
        function stepDecade(by) { yearCursor = clampYear(yearCursor + 10 * by) }
        function goToday(byKeys) {
            const moves = byKeys || onDays()
            const t = new Date()
            years = false
            show(root.monthInRange(t.getFullYear(), t.getMonth()) ? root.nearest(t) : root.dayStart(t))
            if (moves) focusCursor()
        }
        /// A key on a day (date_grid.mjs).
        function dayKey(e) {
            const d = DateGrid.dayFor(e, cursor, first, root.dayStart(root.minDate), root.dayStart(root.maxDate), Application.layoutDirection === Qt.RightToLeft)
            if (!d) return false
            if (DateGrid.slot(first, d) >= 0) cursor = d
            else show(d)
            focusCursor()
            return true
        }
        function cellUsable(i) { return years ? decade + i === clampYear(decade + i) : root.monthInRange(year, i) }
        // On a month or a year: the arrows stop at the row's ends, Home and
        // End go to them, Page Up and Page Down to the column's.
        function cellKey(e, i) {
            if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return false
            const rtl = Application.layoutDirection === Qt.RightToLeft, col = i % 4
            let lo = 0, hi = years ? 9 : 11, next = i
            while (lo < hi && !cellUsable(lo)) lo++
            while (hi > lo && !cellUsable(hi)) hi--
            if (e.key === (rtl ? Qt.Key_Right : Qt.Key_Left)) next = col > 0 ? i - 1 : i
            else if (e.key === (rtl ? Qt.Key_Left : Qt.Key_Right)) next = col < 3 ? i + 1 : i
            else if (e.key === Qt.Key_Up) next = i - 4
            else if (e.key === Qt.Key_Down) next = i + 4
            else if (e.key === Qt.Key_Home) next = Math.max(lo, i - col)
            else if (e.key === Qt.Key_End) next = Math.min(hi, i - col + 3)
            else if (e.key === Qt.Key_PageUp) next = Math.max(lo, lo - lo % 4 + col)
            else if (e.key === Qt.Key_PageDown) next = Math.min(hi, hi - hi % 4 + col)
            else return false
            if (next < lo || next > hi) return true
            if (years) yearCursor = decade + next
            else monthCursor = next
            focusCell()
            return true
        }
        // Page Up and Page Down elsewhere in the popup turn the month (up is
        // on, down is back: Fluent's order), with Ctrl the year, there from a
        // day or a month too.
        function pageKey(e) {
            if ((e.key !== Qt.Key_PageUp && e.key !== Qt.Key_PageDown) || (e.modifiers & (Qt.AltModifier | Qt.MetaModifier | Qt.ShiftModifier))) return false
            const by = e.key === Qt.Key_PageUp ? 1 : -1
            if (e.modifiers & Qt.ControlModifier) stepYear(by)
            else stepMonth(by)
            return true
        }
        function openYears(byKeys) {
            if (years) return
            yearCursor = clampYear(year)
            years = true
            if (byKeys) focusCell()
        }
        function pickCell(i, byKeys) {
            if (!cellUsable(i)) return
            if (!years) { showMonth(year, i, byKeys); return }
            const y = decade + i
            years = false
            showMonth(y, clampMonth(y, month), false)
            if (byKeys) focusCell()
        }
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }

        // The pickers are made while the popup shows (TASK-0484: ~200 of
        // these fields, each with a month of day cells, slowed start-up).
        Loader {
            id: pickerLoader
            anchors.fill: parent
            active: popup.visible
            sourceComponent: PickerBody {}
        }
    }
    function openForTest() { popup.open() }

    component PickerBody: Item {
        id: body
        readonly property alias daysItem: daysBox
        Keys.onEscapePressed: e => { e.accepted = true; popup.closeToOpener() }
        Keys.onPressed: e => { e.accepted = popup.pageKey(e) }
        function focusDay() {
            const c = dayRep.itemAt(DateGrid.slot(popup.first, popup.cursor))
            if (c) c.forceActiveFocus(Qt.TabFocusReason)
        }
        function focusCell() {
            const c = monthRep.itemAt(popup.years ? popup.yearCursor - popup.decade : popup.monthCursor)
            if (c) c.forceActiveFocus(Qt.TabFocusReason)
        }
        // Day picker.
        Item {
            x: 0.67; y: 0.67; width: 220; height: 241
            Text { x: 22; y: 16.7; height: 18.7; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: root.monthNames[popup.month] + " " + popup.year; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
            NavButton { x: 152; y: 12; icon: "arrow-up-16"; enabledState: root.monthInRange(popup.month === 0 ? popup.year - 1 : popup.year, (popup.month + 11) % 12); label: qsTr("Go to previous month")
                onClicked: popup.stepMonth(-1) }
            NavButton { x: 180; y: 12; icon: "arrow-down-16"; enabledState: root.monthInRange(popup.month === 11 ? popup.year + 1 : popup.year, (popup.month + 1) % 12); label: qsTr("Go to next month")
                onClicked: popup.stepMonth(1) }
            Repeater {
                model: [0, 1, 2, 3, 4, 5, 6].map(d => Qt.locale().standaloneDayName(d, Locale.NarrowFormat))
                Text { required property string modelData; required property int index; x: 12 + 28 * index; y: 44; width: 28; height: 24; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: modelData; font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
            }
            Item {
                id: daysBox
                Repeater {
                    id: dayRep
                    // (Six weeks, always: a month turned keeps the day with the focus.)
                    model: 42
                    Rectangle {
                        id: day
                        required property int index
                        readonly property date modelData: DateGrid.shown(popup.first, index)
                        readonly property bool usable: root.inRange(modelData)
                        readonly property bool today: root.sameDay(modelData, new Date())
                        readonly property bool chosen: root.sameDay(modelData, root.empty ? new Date() : root.date)
                        visible: index < 7 * DateGrid.weeks(popup.first)
                        x: 14 + 28 * (index % 7); y: 70 + 28 * Math.floor(index / 7); width: 24; height: 24; radius: 4
                        color: chosen ? root.th.pick("#DCE0FA", "#2F2F4A", "#000000") : dayHover.hovered && usable ? root.th.menuHover : "transparent"
                        border.color: chosen ? root.th.brand : "transparent"; border.width: chosen ? 0.67 : 0
                        Rectangle { id: hcFill1; visible: day.today; anchors.centerIn: parent; width: 20; height: 20; radius: 10; color: root.th.brand }
                        Text {
                            anchors.centerIn: parent
                            textFormat: Text.PlainText
                            text: day.modelData.getDate()
                            font.family: root.th.font; font.pixelSize: 12; font.weight: day.today ? Font.DemiBold : Font.Normal
                            color: root.th.onFill([hcFill1, day], day.today ? "white" : !day.usable ? root.th.disabled : day.modelData.getMonth() !== popup.month ? root.th.pick("#707070", "#ADADAD", "#FFFFFF") : root.th.text)
                        }
                        activeFocusOnTab: root.sameDay(day.modelData, popup.cursor) || day.activeFocus
                        Keys.onPressed: e => { e.accepted = popup.dayKey(e) }
                        Keys.onReturnPressed: e => { e.accepted = true; if (KeyPress.acts(e, day.usable)) popup.pick(day.modelData) }
                        Keys.onEnterPressed: e => { e.accepted = true; if (KeyPress.acts(e, day.usable)) popup.pick(day.modelData) }
                        Keys.onSpacePressed: e => { e.accepted = true; if (KeyPress.acts(e, day.usable)) popup.pick(day.modelData) }
                        FocusRing { th: root.th }
                        HoverHandler { id: dayHover; cursorShape: day.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                        TapHandler { enabled: day.usable; onTapped: popup.pick(day.modelData) }
                        Accessible.role: Accessible.Button
                        Accessible.name: day.modelData.getDate() + ", " + root.monthNames[day.modelData.getMonth()] + ", " + day.modelData.getFullYear()
                        Accessible.focusable: day.usable
                        Accessible.onPressAction: if (day.usable) popup.pick(day.modelData)
                    }
                }
            }
        }
        Rectangle { visible: root.monthPicker; x: 220.67; y: 0.67; width: 1; height: 241; color: root.th.dividerSoft }

        // Month picker (or the years).
        Item {
            visible: root.monthPicker
            x: 0.67; y: 0.67; width: 440; height: 241
            Rectangle {
                id: hcFill2
                x: 232.7; y: 12; width: 140; height: 28; radius: 4
                color: yearHover.hovered && !popup.years ? root.th.menuHover : "transparent"
                Text { x: 10; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: popup.years ? popup.decade + " - " + (popup.decade + 9) : popup.year; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill2, root.th.text) }
                HoverHandler { id: yearHover; cursorShape: popup.years ? Qt.ArrowCursor : Qt.PointingHandCursor }
                TapHandler { enabled: !popup.years; onTapped: popup.openYears(false) }
                activeFocusOnTab: !popup.years || hcFill2.activeFocus
                Keys.onReturnPressed: e => { if (KeyPress.acts(e, !popup.years)) popup.openYears(true) }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e, !popup.years)) popup.openYears(true) }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e, !popup.years)) popup.openYears(true) }
                FocusRing { th: root.th }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("%1, change year").arg(popup.year)
                Accessible.focusable: !popup.years
                Accessible.onPressAction: popup.openYears(true)
            }
            NavButton { x: 372.7; y: 12; icon: "arrow-up-16"; label: popup.years ? qsTr("Previous decade") : qsTr("Go to previous year")
                enabledState: popup.years ? popup.decade - 1 >= root.minDate.getFullYear() : popup.year - 1 >= root.minDate.getFullYear()
                onClicked: if (popup.years) popup.stepDecade(-1); else popup.stepYear(-1) }
            NavButton { x: 400.7; y: 12; icon: "arrow-down-16"; label: popup.years ? qsTr("Next decade") : qsTr("Go to next year")
                enabledState: popup.years ? popup.decade + 10 <= root.maxDate.getFullYear() : popup.year + 1 <= root.maxDate.getFullYear()
                onClicked: if (popup.years) popup.stepDecade(1); else popup.stepYear(1) }
            Repeater {
                id: monthRep
                model: 12
                Rectangle {
                    id: cell
                    required property int index
                    readonly property int yearShown: popup.decade + index
                    readonly property bool usable: popup.cellUsable(index)
                    visible: !popup.years || index < 10
                    x: 232.7 + 52 * (index % 4); y: 44 + 56 * Math.floor(index / 4); width: 40; height: 40; radius: 4
                    color: cellHover.hovered && usable ? root.th.menuHover : "transparent"
                    Text {
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        text: popup.years ? cell.yearShown : root.shortMonthNames[cell.index]
                        font.family: root.th.font; font.pixelSize: 12
                        color: root.th.onFill(cell, cell.usable ? root.th.textStrong : root.th.disabled)
                    }
                    activeFocusOnTab: (popup.years ? cell.yearShown === popup.yearCursor : cell.index === popup.monthCursor) || cell.activeFocus
                    Keys.onPressed: e => { e.accepted = popup.cellKey(e, cell.index) }
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, cell.usable)) popup.pickCell(cell.index, true) }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, cell.usable)) popup.pickCell(cell.index, true) }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, cell.usable)) popup.pickCell(cell.index, true) }
                    FocusRing { th: root.th }
                    HoverHandler { id: cellHover; cursorShape: cell.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    TapHandler { enabled: cell.usable; onTapped: popup.pickCell(cell.index, false) }
                    Accessible.role: Accessible.Button
                    Accessible.name: popup.years ? String(cell.yearShown) : root.monthNames[cell.index]
                    Accessible.focusable: cell.usable
                    Accessible.onPressAction: if (cell.usable) popup.pickCell(cell.index, true)
                }
            }
            Rectangle {
                id: goToday
                readonly property bool usable: !(popup.year === new Date().getFullYear() && popup.month === new Date().getMonth()) || popup.years
                x: 353.6; y: 211; width: goTodayText.implicitWidth; height: 30; radius: 4
                color: "transparent"
                Text {
                    id: goTodayText
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("Go to today")
                    font.family: root.th.font; font.pixelSize: 12
                    color: goToday.usable ? root.th.text : root.th.disabled
                }
                HoverHandler { cursorShape: goToday.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: goToday.usable; onTapped: popup.goToday(false) }
                activeFocusOnTab: goToday.usable || goToday.activeFocus
                Keys.onReturnPressed: e => { if (KeyPress.acts(e, goToday.usable)) popup.goToday(true) }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e, goToday.usable)) popup.goToday(true) }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e, goToday.usable)) popup.goToday(true) }
                FocusRing { th: root.th }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Go to today")
                Accessible.focusable: goToday.usable
                Accessible.onPressAction: if (goToday.usable) popup.goToday(true)
            }
        }
    }

    component NavButton: Rectangle {
        id: nb
        property string icon
        property string label
        property bool enabledState: true
        signal clicked()
        width: 28; height: 28; radius: 4
        color: nbHover.hovered && nb.enabledState ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: nb.icon; size: 16; color: root.th.onFill(nb, nb.enabledState ? root.th.textSecondary : root.th.disabled) }
        HoverHandler { id: nbHover; cursorShape: nb.enabledState ? Qt.PointingHandCursor : Qt.ArrowCursor }
        TapHandler { enabled: nb.enabledState; onTapped: nb.clicked() }
        activeFocusOnTab: nb.enabledState || nb.activeFocus
        Keys.onReturnPressed: e => { if (KeyPress.acts(e, nb.enabledState)) nb.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e, nb.enabledState)) nb.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e, nb.enabledState)) nb.clicked() }
        FocusRing { th: root.th }
        Accessible.role: Accessible.Button
        Accessible.name: nb.label
        Accessible.focusable: nb.enabledState
        Accessible.onPressAction: if (nb.enabledState) nb.clicked()
    }
}
