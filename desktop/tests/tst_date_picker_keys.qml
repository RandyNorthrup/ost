// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "../qml" as Ost

// Date popups by keyboard (TASK-1162): DatePickerField (with and without its
// month picker, empty, bounded by min/max, inside a dialog, and bare behind
// SharedLinkPage, OneDriveShare and MeetingForm's Until) and
// OutlookEmailReminder's date popup. Focus opens on the chosen day (or today)
// with the shared FocusRing outline and its accessible name; arrows move by
// day and week across month edges; Home/End move to the week's ends; Page
// Up/Down to the first and last week shown; Enter and Space pick; Escape
// closes; Tab cycles in
// Fluent's order; disabled days cannot be focused or picked; focus returns to
// the field or button that opened the popup. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1584
    height: 900

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({
            regionalFormatsJson: JSON.stringify({
                shortTime: "h:mm AP",
                longTime: "h:mm:ss AP",
                shortDate: "M/d/yyyy",
                shortDateNoYear: "M/d",
                longDate: "dddd, MMMM d, yyyy",
                longDateNoYear: "dddd, MMMM d"
            })
        })
    }
    FilesBackend { id: filesBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.files = filesBackend
        Backends.calendar = calendarBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
        Backends.chat = chatBackend
        Backends.call = callBackend
    }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Item { id: stage; y: 40; width: 1500; height: 800 }
    Rectangle { id: after; objectName: "after"; y: 860; width: 20; height: 20; activeFocusOnTab: true }

    Component {
        id: fieldHostC
        Item {
            width: 600; height: 400
            property alias picker: picker
            property var pickedDates: []
            property date chosen: new Date(2026, 11, 31)
            property date minD: new Date(1900, 0, 1)
            property date maxD: new Date(2999, 11, 31)
            property bool emptyField: false
            property bool withMonths: true
            Ost.DatePickerField {
                id: picker
                x: 20; y: 20; width: 240; height: 32
                date: parent.chosen
                minDate: parent.minD
                maxDate: parent.maxD
                empty: parent.emptyField
                placeholder: qsTr("Select a date")
                monthPicker: parent.withMonths
                onPicked: d => {
                    parent.chosen = d
                    parent.emptyField = false
                    parent.pickedDates = parent.pickedDates.concat([[d.getFullYear(), d.getMonth() + 1, d.getDate()]])
                }
            }
        }
    }

    Component {
        id: dialogHostC
        Popup {
            id: dlg
            parent: Overlay.overlay
            modal: true; focus: true
            width: 400; height: 300
            x: 100; y: 100
            background: Ost.FluentSurface { depth: 16; radius: 8; color: theme.surface }
            property alias picker: innerPicker
            property date chosen: new Date(2026, 11, 15)
            Ost.DatePickerField {
                id: innerPicker
                x: 20; y: 20; width: 240; height: 32
                date: dlg.chosen
                onPicked: d => dlg.chosen = d
            }
        }
    }

    Component { id: shareDlgC; Ost.OneDriveShare {} }
    Component { id: calViewC; Ost.CalendarView { width: 1584; height: 900 } }
    Component {
        id: reminderDlgC
        Ost.OutlookEmailReminder {
            meeting: true
            eventStart: new Date(new Date().getFullYear() + 1, 2, 10, 10, 0)
        }
    }

    KeyTestCase {
        id: t
        name: "DatePickerKeys"
        scene: top

        function init() {
            guard()
            before.forceActiveFocus()
        }

        function ymd(d) { return [d.getFullYear(), d.getMonth() + 1, d.getDate()] }
        function dayLabel(d) {
            return d.getDate() + ", " + Qt.locale().standaloneMonthName(d.getMonth(), Locale.LongFormat) + ", " + d.getFullYear()
        }
        function remDayLabel(d) { return theme.fmtDate(d, "d, MMMM, yyyy") }
        function monthLabel(m) { return Qt.locale().standaloneMonthName(m, Locale.LongFormat) }
        function makeHost(props) {
            const h = createTemporaryObject(fieldHostC, stage, props || {})
            verify(h)
            waitForRendering(stage)
            return h
        }
        function focusedIsRingedByFocusRing(item) {
            const r = outline(item)
            return !!r && r.visible && r.th !== undefined
        }

        // Standard DatePickerField: Tab reaches the field with FocusRing;
        // Return/Space/Alt+Down open it with focus on the chosen day; arrows
        // move by day and week across month boundaries; Return and Space pick;
        // Escape closes without picking; focus returns to the field.
        function test_date_picker_field_arrows_pick_and_escape() {
            const h = makeHost({ chosen: new Date(2026, 11, 31) })
            const f = h.picker
            before.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            compare(focused(), f, "Tab reaches DatePickerField")
            verify(focusedIsRingedByFocusRing(f), "field uses shared FocusRing")
            on("Date, " + theme.fmtDate(h.chosen, f.format), "field accessible name")

            // Return opens on chosen day with FocusRing and accessible name.
            keyClick(Qt.Key_Return)
            on("31, December, 2026", "opens on chosen day")
            verify(focusedIsRingedByFocusRing(focused()), "day uses shared FocusRing")

            // Right crosses month & year edge to Jan 1, 2027.
            keyClick(Qt.Key_Right)
            on("1, January, 2027", "Right crosses month edge")
            verify(focusedIsRingedByFocusRing(focused()), "moved day uses shared FocusRing")

            // Left crosses back to Dec 31, 2026.
            keyClick(Qt.Key_Left)
            on("31, December, 2026", "Left crosses back")

            // Up moves 1 week back.
            keyClick(Qt.Key_Up)
            on("24, December, 2026", "Up moves a week back")

            // Down moves 1 week forward, then across month edge.
            keyClick(Qt.Key_Down)
            on("31, December, 2026", "Down moves a week forward")
            keyClick(Qt.Key_Down)
            on("7, January, 2027", "Down crosses month edge")

            // Return picks 2027-01-07 and returns focus to field.
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === f)
            compare(h.pickedDates, [[2027, 1, 7]], "Return picks focused day")

            // Space opens, Right moves, Space picks and returns focus to field.
            keyClick(Qt.Key_Space)
            on("7, January, 2027", "Space opens on new chosen day")
            keyClick(Qt.Key_Right)
            on("8, January, 2027")
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() === f)
            compare(h.pickedDates, [[2027, 1, 7], [2027, 1, 8]], "Space picks focused day")

            // Alt+Down opens, Right moves, Escape closes without picking and returns focus.
            keyClick(Qt.Key_Down, Qt.AltModifier)
            on("8, January, 2027", "Alt+Down opens")
            keyClick(Qt.Key_Right)
            on("9, January, 2027")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === f)
            compare(h.pickedDates.length, 2, "Escape does not pick")
            compare(ymd(h.chosen), [2027, 1, 8], "date unchanged after Escape")
        }

        // The grid's name for the month shown ("December 2026").
        function monthShown(f, text) {
            const popup = f.resources.concat(f.data).find(o => o && o.monthCursor !== undefined)
            verify(popup)
            return Qt.locale().standaloneMonthName(popup.month, Locale.LongFormat) + " " + popup.year === text
        }

        // Home and End go to the week's ends, Page Up and Page Down to the
        // same weekday in the first and last week shown; the month turns only
        // when an arrow leaves the weeks shown.
        function test_date_picker_field_home_end_and_page_keys() {
            const h = makeHost({ chosen: new Date(2026, 11, 16) }) // Wed Dec 16, 2026
            const f = h.picker
            f.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("16, December, 2026")

            keyClick(Qt.Key_Home)
            on("13, December, 2026", "Home: Sunday of this week")
            keyClick(Qt.Key_End)
            on("19, December, 2026", "End: Saturday of this week")
            keyClick(Qt.Key_Left)
            on("18, December, 2026")
            keyClick(Qt.Key_PageUp)
            on("4, December, 2026", "Page Up: Friday of the first week shown")
            keyClick(Qt.Key_Home)
            on("29, November, 2026", "Home onto a day of the month before")
            verify(monthShown(f, "December 2026"), "still December")
            keyClick(Qt.Key_PageDown)
            on("27, December, 2026", "Page Down: Sunday of the last week shown")
            keyClick(Qt.Key_End)
            on("2, January, 2027", "End onto a day of the month after")
            verify(monthShown(f, "December 2026"), "still December")
            keyClick(Qt.Key_Right)
            on("3, January, 2027", "Right leaves the weeks shown")
            verify(monthShown(f, "January 2027"), "now January")
            keyClick(Qt.Key_Up)
            on("27, December, 2026", "a day of the first week shown")
            verify(monthShown(f, "January 2027"), "still January")
            keyClick(Qt.Key_Up)
            on("20, December, 2026")
            verify(monthShown(f, "December 2026"), "now December")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === f)
        }

        // With Ctrl, Page Up is a year on and Page Down a year back; on the
        // buttons above the days they turn the month the same way.
        function test_date_picker_field_page_keys_turn_month_and_year() {
            const h = makeHost({ chosen: new Date(2028, 1, 29) })
            const f = h.picker
            f.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("29, February, 2028")
            keyClick(Qt.Key_PageUp, Qt.ControlModifier)
            on("28, February, 2029", "Ctrl+Page Up: a year on, its last day")
            keyClick(Qt.Key_PageDown, Qt.ControlModifier)
            on("28, February, 2028", "Ctrl+Page Down: a year back")
            keyClick(Qt.Key_Backtab)
            on("Go to next month")
            keyClick(Qt.Key_PageUp)
            on("Go to next month", "the button keeps the focus")
            verify(monthShown(f, "March 2028"))
            keyClick(Qt.Key_PageDown)
            keyClick(Qt.Key_PageDown)
            verify(monthShown(f, "January 2028"))
            keyClick(Qt.Key_Tab)
            on("28, January, 2028")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === f)
        }

        // Empty DatePickerField opens with focus on today.
        function test_date_picker_field_empty_opens_on_today() {
            const today = new Date()
            const h = makeHost({ chosen: new Date(2020, 0, 15), emptyField: true })
            h.picker.forceActiveFocus()
            on("Select a date", "empty field uses placeholder as accessible name")
            keyClick(Qt.Key_Return)
            on(dayLabel(today), "empty field opens focused on today")
            keyClick(Qt.Key_Escape)
            compare(focused(), h.picker)
        }

        // Days outside minDate..maxDate cannot be reached or picked.
        function test_date_picker_field_min_max_bounds() {
            // minDate Tue Dec 12, 2028; maxDate Fri Jan 12, 2029; chosen Thu Dec 14, 2028.
            const h = makeHost({
                chosen: new Date(2028, 11, 14),
                minD: new Date(2028, 11, 12),
                maxD: new Date(2029, 0, 12)
            })
            h.picker.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("14, December, 2028")

            // Home clamps to minDate (Tue Dec 12), never Sun Dec 10.
            keyClick(Qt.Key_Home)
            on("12, December, 2028", "Home stops at minDate")
            // Left, Up and Ctrl+Page Down cannot leave minDate.
            keyClick(Qt.Key_Left)
            on("12, December, 2028", "Left refuses before minDate")
            keyClick(Qt.Key_Up)
            on("12, December, 2028", "Up refuses before minDate")
            keyClick(Qt.Key_PageDown, Qt.ControlModifier)
            on("12, December, 2028", "no year back before minDate")

            // Page Up from a Monday: the first day that can be picked.
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Right)
            on("18, December, 2028")
            keyClick(Qt.Key_PageUp)
            on("12, December, 2028", "Page Up stops at minDate")

            // Into January: Right, Down, Ctrl+Page Up cannot pass maxDate.
            for (let i = 0; i < 4; i++) keyClick(Qt.Key_Down)
            on("9, January, 2029")
            keyClick(Qt.Key_End)
            on("12, January, 2029", "End stops at maxDate")
            keyClick(Qt.Key_Right)
            on("12, January, 2029", "Right refuses past maxDate")
            keyClick(Qt.Key_Down)
            on("12, January, 2029", "Down refuses past maxDate")
            keyClick(Qt.Key_PageUp, Qt.ControlModifier)
            on("12, January, 2029", "no year on past maxDate")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Right)
            on("6, January, 2029")
            keyClick(Qt.Key_PageDown)
            on("12, January, 2029", "Page Down stops at maxDate")

            // Back in December by its button: no day before minDate.
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            on("29, December, 2028")
            keyClick(Qt.Key_PageUp)
            on("15, December, 2028", "Page Up: Friday of the first week with a day to pick")

            // A month turned by its button: the day follows, inside the range.
            keyClick(Qt.Key_Backtab)
            on("Go to next month")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Tab)
            on("12, January, 2029", "no day past maxDate")
            keyClick(Qt.Key_Backtab)
            on("Go to previous month", "Go to next month is off")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Tab)
            on("Go to next month")
            keyClick(Qt.Key_Tab)
            on("12, December, 2028")

            // Tab skips disabled "Go to previous month" at minDate month.
            keyClick(Qt.Key_Backtab)
            on("Go to next month")
            keyClick(Qt.Key_Backtab)
            on("Go to today", "disabled Go to previous month skipped")

            // Today is outside the range: shown, but Enter and Space pick
            // nothing there, and the picker stays.
            const now = new Date(), today = now.getDate() + ", " + Qt.locale().standaloneMonthName(now.getMonth(), Locale.LongFormat) + ", " + now.getFullYear()
            keyClick(Qt.Key_Return)
            on(today, "Go to today")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(h.pickedDates, [], "nothing picked")
            on(today, "the picker stays")
            keyClick(Qt.Key_Escape)
        }

        // Tab/Shift+Tab cycle in Fluent's order and stay trapped inside the popup;
        // Month grid, Year grid, Nav buttons, and Go to today work from keyboard.
        function test_date_picker_field_tab_and_month_year_picker() {
            const h = makeHost({ chosen: new Date(2028, 5, 15) }) // Jun 15, 2028 (not today's month)
            h.picker.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("15, June, 2028")

            tabs([
                "2028, change year",
                "Go to previous year",
                "Go to next year",
                monthLabel(5),
                "Go to today",
                "Go to previous month",
                "Go to next month",
                "15, June, 2028"
            ])

            // Shift+Tab wraps backwards without leaving popup.
            keyClick(Qt.Key_Backtab)
            on("Go to next month")
            keyClick(Qt.Key_Backtab)
            on("Go to previous month")
            keyClick(Qt.Key_Space)
            on("Go to previous month", "nav button keeps focus when stepped")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            on("15, May, 2028", "day grid moved to May")

            // Month grid: arrows move months, Enter picks and focuses day grid.
            tabs(["2028, change year", "Go to previous year", "Go to next year", monthLabel(4)])
            keyClick(Qt.Key_Left)
            on(monthLabel(4), "Left stops at the row's start")
            keyClick(Qt.Key_End)
            on(monthLabel(7), "End: the row's last month")
            keyClick(Qt.Key_Right)
            on(monthLabel(7), "Right stops at the row's end")
            keyClick(Qt.Key_PageUp)
            on(monthLabel(3), "Page Up: the column's first month")
            keyClick(Qt.Key_PageDown)
            on(monthLabel(11), "Page Down: the column's last month")
            keyClick(Qt.Key_Home)
            on(monthLabel(8), "Home: the row's first month")
            keyClick(Qt.Key_Up)
            on(monthLabel(4))
            keyClick(Qt.Key_Right)
            on(monthLabel(5))
            keyClick(Qt.Key_Down)
            on(monthLabel(9))
            keyClick(Qt.Key_Return)
            on("15, October, 2028", "picking month focuses day grid")

            // Year header switches to decade grid; arrow + Enter picks year -> month grid.
            tabs(["2028, change year"])
            keyClick(Qt.Key_Return)
            on("2028", "decade picker focuses current year")
            keyClick(Qt.Key_PageUp)
            on("2020", "Page Up: the column's first year")
            keyClick(Qt.Key_End)
            on("2023")
            keyClick(Qt.Key_PageDown)
            on("2029", "Page Down: the last year, the column has none so low")
            keyClick(Qt.Key_Left)
            on("2028")
            keyClick(Qt.Key_Right)
            on("2029")
            keyClick(Qt.Key_Return)
            on(monthLabel(9), "picking year focuses month grid")
            keyClick(Qt.Key_Return)
            on("15, October, 2029")

            // Go to today jumps to today and focuses today's day cell.
            tabs(["2029, change year", "Go to previous year", "Go to next year", monthLabel(9), "Go to today"])
            keyClick(Qt.Key_Return)
            on(dayLabel(new Date()), "Go to today focuses today")

            keyClick(Qt.Key_Escape)
            compare(focused(), h.picker, "Escape returns focus to field")
        }

        // DatePickerField with monthPicker: false (CustomReminderDialog).
        function test_date_picker_field_without_month_picker() {
            const h = makeHost({ chosen: new Date(2027, 2, 15), withMonths: false })
            h.picker.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("15, March, 2027")

            // Tab cycles only day grid + prev/next month buttons.
            tabs(["Go to previous month", "Go to next month", "15, March, 2027"])
            keyClick(Qt.Key_Right)
            on("16, March, 2027")
            keyClick(Qt.Key_Home)
            on("14, March, 2027")
            keyClick(Qt.Key_End)
            on("20, March, 2027")
            keyClick(Qt.Key_PageDown)
            on("3, April, 2027", "Saturday of the last week shown")
            keyClick(Qt.Key_PageUp)
            on("6, March, 2027", "Saturday of the first week shown")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            on("20, March, 2027")
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() === h.picker)
            compare(h.pickedDates, [[2027, 3, 20]])

            keyClick(Qt.Key_Return)
            on("20, March, 2027")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === h.picker)
        }

        // Escape inside a DatePickerField inside a modal dialog closes only the picker.
        function test_escape_inside_dialog_closes_picker_only() {
            const dlg = createTemporaryObject(dialogHostC, top)
            verify(dlg)
            dlg.open()
            tryVerify(() => dlg.opened)
            dlg.picker.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("15, December, 2026")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === dlg.picker)
            verify(dlg.opened, "enclosing modal dialog stays open")
            dlg.close()
        }

        // Bare DatePickerField behind OneDriveShare's "Set expiration date" and
        // SharedLinkPage's "Set expiration date".
        function test_bare_shared_link_and_onedrive_share() {
            const dlg = createTemporaryObject(shareDlgC, top)
            verify(dlg)
            const now = new Date()
            const exp0 = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 30)
            const exp1 = new Date(exp0.getFullYear(), exp0.getMonth(), exp0.getDate() + 1)
            const exp7 = new Date(exp0.getFullYear(), exp0.getMonth(), exp0.getDate() + 7)
            const ends = new Date(exp0.getFullYear(), exp0.getMonth(), exp0.getDate(), 23, 59, 59).toISOString()
            const infoPayload = JSON.stringify({
                tenant: "Contoso", default_scope: 0, default_edit: false, default_existing: false,
                direct_url: "https://files.example.test/x",
                people: [{ name: "Me", login: "me", role: 3 }],
                links: [{ share_id: "s1", url: "https://files.example.test/s1", kind: 6, scope: 0,
                          edit: true, role: 2, expiration: ends, requires_password: false,
                          password_by: "", sign_in: false, description: "", members: [] }]
            })

            // 1. OneDriveShare's link settings view ("Set expiration date").
            dlg.openLinkSettings({ site: "s", list: "l", item: "i" }, "Doc.docx", "docx", 0, true, ends, "", [])
            tryVerify(() => dlg.opened)
            filesBackend.shareDone("info", infoPayload, "")
            waitForRendering(dlg.contentItem)
            const odExp = named(dlg.contentItem, "Set expiration date")[0]
            verify(!!odExp, "OneDriveShare expiration field found")
            odExp.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on(dayLabel(exp0), "OneDriveShare opens on chosen expiration")
            keyClick(Qt.Key_Right)
            on(dayLabel(exp1))
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === odExp)
            compare(ymd(new Date(dlg.pendExpiration)), ymd(exp1), "OneDriveShare picked exp0+1")
            keyClick(Qt.Key_Space)
            on(dayLabel(exp1))
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === odExp)
            verify(dlg.opened, "OneDriveShare stays open after Escape")
            compare(odExp.Accessible.description, theme.fmtDate(exp1, "MM/dd/yyyy"), "OneDriveShare says the date picked")
            tabs(["Remove expiration date"])
            keyClick(Qt.Key_Return)
            compare(dlg.pendExpiration, "", "the cross takes the date away")
            on("Remove expiration date", "and keeps the focus")
            dlg.close()
            tryVerify(() => !dlg.visible)

            // 2. SharedLinkPage's "Set expiration date" (Manage Access -> Links -> gear).
            dlg.openManage({ site: "s", list: "l", item: "i" }, "Doc.docx", "docx")
            tryVerify(() => dlg.opened)
            filesBackend.shareDone("info", infoPayload, "")
            dlg.tab = "links"
            waitForRendering(top)
            const gear = named(dlg.contentItem, "More link options")[0]
            verify(!!gear, "link gear button found")
            mouseClick(gear)
            tryCompare(dlg, "view", "link")
            waitForRendering(top)
            const slExp = named(dlg.contentItem, "Set expiration date")[0]
            verify(!!slExp, "SharedLinkPage expiration field found")
            slExp.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on(dayLabel(exp0), "SharedLinkPage opens on chosen expiration")
            keyClick(Qt.Key_Down)
            on(dayLabel(exp7))
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() === slExp)
            compare(slExp.Accessible.description, theme.fmtDate(exp7, "MM/dd/yyyy"), "SharedLinkPage picked exp0+7")
            keyClick(Qt.Key_Down, Qt.AltModifier)
            on(dayLabel(exp7))
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === slExp)
            verify(dlg.opened, "SharedLinkPage dialog stays open after Escape")
            dlg.close()
        }

        // Bare DatePickerField behind MeetingForm's Until calendar (TASK-1162's
        // motivating popup: Choose an end date and Until box) and Outlook time
        // panel Start date (otpDate).
        function test_bare_meeting_form_until_calendar() {
            const view = createTemporaryObject(calViewC, top)
            verify(view)
            const form = view.needForm()
            view.formOpen = true
            form.openEvent({
                id: "AAMkUntil=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                start_utc: "2026-12-25T12:00:00Z", end_utc: "2026-12-25T12:30:00Z"
            }, true)
            waitForRendering(form)
            // Outlook time panel's Start date (otpDate).
            form.timeOpen = true
            let otpStart = null
            tryVerify(() => (otpStart = named(form, "Start date")[0]) !== undefined, 2000)
            otpStart.forceActiveFocus()
            keyClick(Qt.Key_Return)
            on("25, December, 2026", "otpDate opens on startAt")
            keyClick(Qt.Key_Right)
            on("26, December, 2026")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === otpStart)
            form.timeOpen = false

            // Switch to Series (weekly with default end), then remove end date.
            const seriesBtn = named(form, "Series")[0]
            verify(!!seriesBtn)
            for (let p = seriesBtn.parent; p; p = p.parent)
                if (p.spacing !== undefined) { waitForItemPolished(p); break }
            mouseClick(seriesBtn)
            tryVerify(() => named(form, "Remove end date").length > 0, 2000)
            const rm = named(form, "Remove end date")[0]
            rm.forceActiveFocus()
            keyClick(Qt.Key_Return)
            let choose = null
            tryVerify(() => (choose = named(form, "Occurs every Friday. Choose an end date.")[0]) !== undefined, 2000)
            compare(focused(), choose, "focus on Choose an end date")

            // Return opens Until calendar with focus on Dec 25, 2026 (startAt).
            keyClick(Qt.Key_Return)
            on("25, December, 2026", "Until opens on start day")
            keyClick(Qt.Key_Right)
            on("26, December, 2026")
            keyClick(Qt.Key_End)
            on("26, December, 2026", "Sat Dec 26 is week end")
            keyClick(Qt.Key_Right)
            on("27, December, 2026")
            keyClick(Qt.Key_Return)
            let until = null
            tryVerify(() => (until = named(form, "Occurs every Friday until Dec 27, 2026")[0]) !== undefined, 2000)
            tryVerify(() => focused() === until)

            // Reopen from Until box, Down, Escape returns focus to Until box.
            keyClick(Qt.Key_Space)
            on("27, December, 2026")
            keyClick(Qt.Key_Down)
            on("3, January, 2027")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === until)
            compare(ymd(form.recurrence.end), [2026, 12, 27], "Escape leaves Until unchanged")
            view.formOpen = false
        }

        // OutlookEmailReminder's custom date popup: Home/End, PageUp clamping to
        // today, arrows, PageDown, Enter/Space, Escape, Tab, shared FocusRing.
        function test_outlook_email_reminder_date_popup() {
            const dlg = createTemporaryObject(reminderDlgC, top)
            verify(dlg)
            const yr = new Date().getFullYear() + 1
            dlg.eventStart = new Date(yr, 2, 10, 10, 0) // March 10 of next year
            dlg.openFor([])
            tryVerify(() => dlg.opened)
            waitForRendering(dlg.contentItem)
            dlg.add()
            dlg.pickCustom()
            waitForRendering(dlg.contentItem)
            const dateBtn = named(dlg.contentItem, "Select a date")[0]
            verify(!!dateBtn)
            dateBtn.forceActiveFocus()

            keyClick(Qt.Key_Return)
            const startDay = new Date(yr, 2, 10)
            on(remDayLabel(startDay), "opens on chosen custom date")
            verify(focusedIsRingedByFocusRing(focused()), "email reminder day uses shared FocusRing")

            // Home / End move to Sunday / Saturday of the week.
            const sun = new Date(yr, 2, 10 - startDay.getDay())
            const sat = new Date(yr, 2, 10 + (6 - startDay.getDay()))
            keyClick(Qt.Key_Home)
            on(remDayLabel(sun), "Home: week start")
            keyClick(Qt.Key_End)
            on(remDayLabel(sat), "End: week end")

            // Jump to today via Tab + Go to today; test Home clamping & PageUp clamping.
            tabs(["Go to today"])
            keyClick(Qt.Key_Return)
            const now = new Date()
            const today = new Date(now.getFullYear(), now.getMonth(), now.getDate())
            tabs(["Go to next month", remDayLabel(today)])
            keyClick(Qt.Key_Home)
            on(remDayLabel(today), "Home never goes before today")

            // Page Down and Page Up go to the last and the first week shown,
            // here not before today.
            const lastShown = new Date(today.getFullYear(), today.getMonth() + 1, 0)
            lastShown.setDate(lastShown.getDate() + 6 - lastShown.getDay())
            keyClick(Qt.Key_PageDown)
            on(remDayLabel(new Date(lastShown.getFullYear(), lastShown.getMonth(), lastShown.getDate() - 6 + today.getDay())), "Page Down: the last week shown")
            keyClick(Qt.Key_PageUp)
            on(remDayLabel(today), "Page Up: today's week is the first with a day to pick")

            // Space picks today + 1, returns focus to Select a date.
            keyClick(Qt.Key_Right)
            const tomorrow = new Date(today.getFullYear(), today.getMonth(), today.getDate() + 1)
            on(remDayLabel(tomorrow))
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() === dateBtn)
            compare(ymd(dlg.customAt), ymd(tomorrow))

            // Escape closes popup only and returns focus to Select a date.
            keyClick(Qt.Key_Return)
            on(remDayLabel(tomorrow))
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === dateBtn)
            verify(dlg.opened, "reminder dialog stays open after Escape")
            dlg.close()
        }
    }
}
