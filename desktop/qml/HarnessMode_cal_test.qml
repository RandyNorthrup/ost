// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --cal-test --cal-watch
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
import "overlap_check.mjs" as OverlapCheck
import "cal_test_events.mjs" as CalTestEvents
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --cal-test (docs/desktop.md): the calendar as Teams lays it out, its
    // card, event page, form and dialogs, and the calendar's actions on
    // test events. Pictures cal-*.png in --shots=<dir>; CALTEST lines.
    Timer {
        id: calTest
        readonly property var args: Qt.application.arguments
        // "~" stands for a space (handy over ssh).
        function arg(k, d) { const a = args.find(x => x.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3).replace(/~/g, " ") : (d === undefined ? "" : d) }
        readonly property string dir: arg("shots", "/tmp/act") + "/"
        running: args.indexOf("--cal-test") >= 0 && backend.signedIn && (step > 0 || calendarBackend.calendarJson.length >= 2)
        interval: 3000; repeat: true
        property int step: 0
        property var cardSeen: []
        onRunningChanged: console.warn("CALTEST running", running)
        Component.onCompleted: if (args.indexOf("--cal-test") >= 0) {
            console.warn("CALTEST ready", args.indexOf("--cal-test"), backend.signedIn, calendarBackend.calendarJson.length)
            // A picture path as the first argument makes other harness runs take their picture
            // after ~30 s and quit. A --cal-test run quits by itself, and quitting under it cut a
            // schedule-and-cancel run short after it had sent (TASK-0835, 2026-12-19): ignored
            // here (HarnessMode_see_more_test.qml leaves --cal-test runs alone). Pictures: --shots=<dir>.
            if (window.shotPath.length > 0) console.warn("CALTEST picture-and-quit ignored: --cal-test quits by itself; use --shots=<dir> for pictures (got", window.shotPath + ")")
        }
        property string done: ""
        // --cal-cancel: the id of the event whose page it opened (TASK-0835).
        property string cancelId: ""
        // (Its iCalUId, and the events with the --cal-schedule subject before the schedule.)
        property string cancelUid: ""
        property var scheduledBefore: []
        property int cancelWaits: 0
        property bool cancelNextWeek: false
        property int deletedAt: 0
        property bool liveDialogShot: false
        property int liveOpenedAt: 0
        property string splitSaved: ""
        function cap(tag) { window.contentItem.grabToImage(r => r.saveToFile(dir + "cal-" + tag + ".png")); console.warn("CALTEST shot", tag) }
        function ev(subject) { return JSON.parse(calendarBackend.calendarJson).find(e => e.subject === subject) }
        // --cal-overlaps: what's drawn over what under an item, by
        // overlap_check.mjs's findOverlaps (the one detector, with the chat's
        // --chat-overlap-test): text over text (with the glyphs from
        // TextMetrics, so a date's box touching its weekday's isn't one),
        // text over a picture, a picture over a picture, a fill over a text
        // or a picture, text past its box, a list's side or the window.
        // Popups aren't under the view: their contentItem is checked on its
        // own.
        property TextMetrics inkMetrics: TextMetrics {}
        readonly property var textEnums: ({ ElideNone: Text.ElideNone, NoWrap: Text.NoWrap, AlignRight: Text.AlignRight, AlignHCenter: Text.AlignHCenter, AlignBottom: Text.AlignBottom, AlignVCenter: Text.AlignVCenter })
        // A single line's glyphs in the window (null for more lines).
        function inkOf(t) {
            if (t.lineCount !== undefined && t.lineCount !== 1) return null
            inkMetrics.font = t.font
            inkMetrics.text = t.text
            var r = inkMetrics.tightBoundingRect, p = t.mapToItem(null, 0, 0)
            var cw = Math.min(t.contentWidth, t.width), ha = t.horizontalAlignment
            var dx = ha === Text.AlignRight ? t.width - cw : ha === Text.AlignHCenter ? (t.width - cw) / 2 : 0
            return { x: p.x + dx + r.x, y: p.y + t.baselineOffset + r.y, w: r.width, h: r.height }
        }
        function logOverlaps(tag, top) {
            var f = top ? OverlapCheck.findOverlaps(top, window.contentItem.width, textEnums, 80, { inkOf: inkOf }) : []
            console.warn("CALTEST overlaps", tag, root_size(), "items", top ? 1 : 0, "overlaps", f.length, "cut", 0)
            for (var i = 0; i < Math.min(f.length, 60); i++) console.warn("CALTEST overlap", tag, JSON.stringify(f[i]))
        }
        function root_size() { return window.width + "x" + window.height }
        property var conn: Connections {
            target: calendarBackend
            // (Only for --cal-test: a calendar action's reply holds
            // people's addresses and events.)
            enabled: Qt.application.arguments.indexOf("--cal-test") >= 0
            function onCalendarActionDone(op, result, error) { calTest.done = op + (error ? " ERROR " + error : " ok"); console.warn("CALTEST action", op, error ? "ERROR " + error : "ok", (result || "").slice(0, 400)) }
        }
        // --cal-watch=<subject>: when the calendar's events gain or lose
        // that subject (live sync: TASK-0636), the time (ms since the epoch).
        property var watchConn: Connections {
            target: calendarBackend
            enabled: Qt.application.arguments.some(a => a.startsWith("--cal-watch=")) && !!calTest.arg("cal-watch")
            function onCalendarJsonChanged() { console.warn("CALTEST watch", calTest.arg("cal-watch"), calendarBackend.calendarJson.indexOf(calTest.arg("cal-watch")) >= 0 ? "present" : "absent", Date.now()) }
        }
        // --cal-week: your week as Outlook keeps it (first day, work days,
        // working hours, week numbers) in Work week, Week and Month.
        function weekState(tag) {
            const c = needCalendar()
            console.warn("CALTEST week", tag, JSON.stringify({ view: c.view, weekStart: c.weekStart, workDays: c.workDays, work: [c.workStartMin, c.workEndMin], weekNumbers: c.weekNumbers,
                days: c.dayList.map(x => x.toDateString()), range: c.rangeLabel + c.rangeWeek, monthWeeks: c.monthWeeks, picker: c.pickerMonthForTest().toDateString() }))
        }
        onTriggered: {
            const d = arg("cal-date")
            if (step === 0) {
                rail.current = "calendar"
                // --cal-theme=dark|contrast: this window only (the theme
                // setting itself is left alone: it roams to the account).
                if (arg("cal-theme") === "dark") root.th.dark = true
                else if (arg("cal-theme") === "contrast") { root.th.dark = true; root.th.highContrast = true }
                if (arg("cal-view")) needCalendar().view = arg("cal-view")
                // --cal-cancel looks in the whole week: a weekend meeting isn't in the work week
                // view, the default (live 2026-12-19: Sunday's meetings were never found).
                else if (arg("cal-cancel")) needCalendar().view = CalTestEvents.LOOKUP_VIEW
                if (d) needCalendar().start = needCalendar().startFor(new Date(d + "T12:00:00"))
            } else if (args.indexOf("--cal-card-test") >= 0 && arg("cal-card-join") && step >= 7 && step <= 16) {
                // --cal-card-join=<subject> (with --cal-card-test): that
                // Teams meeting's card, its Join (pre-join, closed again),
                // then its Chat (the meeting's chat). CALTEST card-join /
                // card-chat.
                const c = needCalendar(), e = c.eventBySubject(arg("cal-card-join"))
                if (!e) { console.warn("CALTEST card-join no event", arg("cal-card-join")); Qt.quit(); return }
                if (step === 7) c.detailsForTest.show(e, null)
                else if (step === 8) c.detailsForTest.joinRef.clicked()
                else if (step === 10) { console.warn("CALTEST card-join", needPreJoin().visible, JSON.stringify(needPreJoin().subject), !!needPreJoin().joinUrl); needPreJoin().contentItem.grabToImage(r => r.saveToFile(calTest.dir + "cal-card-join.png")) }
                else if (step === 11) needPreJoin().close()
                else if (step === 12) c.detailsForTest.show(e, null)
                else if (step === 13) c.detailsForTest.chatRef.clicked()
                else if (step === 16) { console.warn("CALTEST card-chat", rail.current, JSON.stringify(chatBackend.currentChatName), chatBackend.currentChatId.indexOf("19:meeting_") === 0); cap("card-chat"); Qt.quit() }
            } else if (args.indexOf("--cal-card-test") >= 0 && step >= 2 && step <= 6) {
                // --cal-card-test (TASK-0742): a Teams meeting's card, then a
                // card without buttons, then the meeting's again; the button
                // row and Join must show both times (the row used to stay
                // hidden from the first card without buttons on). Then a
                // canceled invitation's: its row (Remove event) without Join,
                // as Teams 26334. Made-up events, never sent anywhere.
                // CALTEST card-buttons PASS/FAIL.
                const c = needCalendar(), t0 = Date.now() + 86400000
                const at = ms => new Date(ms).toISOString().replace(/\.\d+Z$/, "Z")
                const meeting = { id: "ost-card-test-meeting", subject: "OST card test meeting", start_utc: at(t0), end_utc: at(t0 + 1800000), is_organizer: true, attendees: [],
                    join_url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_ostcardtest%40thread.v2/0" }
                const plain = { id: "ost-card-test-plain", subject: "OST card test plain", start_utc: at(t0), end_utc: at(t0 + 1800000), is_organizer: false, response_requested: false, attendees: [] }
                const canceled = Object.assign({}, meeting, { id: "ost-card-test-canceled", subject: "Canceled: OST card test", is_organizer: false, is_cancelled: true })
                if (step > 2) calTest.cardSeen.push(c.cardButtonsForTest())
                if (step === 2 || step === 4) c.detailsForTest.show(meeting, null)
                else if (step === 3) c.detailsForTest.show(plain, null)
                else if (step === 5) c.detailsForTest.show(canceled, null)
                else {
                    const s = calTest.cardSeen, ok = s.length === 4 && s[0].row && s[0].join && !s[1].row && s[2].row && s[2].join && s[3].row && !s[3].join
                    console.warn("CALTEST card-buttons", ok ? "PASS" : "FAIL", JSON.stringify(s))
                    c.detailsForTest.close(); cap("card-buttons"); if (!arg("cal-card-join")) Qt.quit()
                }
            } else if (arg("cal-drag") && step >= 2 && step <= 6) {
                // --cal-drag=<subject>|<columns>|<dy px>[|top|bottom]: drag
                // the event (TASK-0637), then what the calendar has.
                const p = arg("cal-drag").split("|")
                if (step === 2) console.warn("CALTEST drag", needCalendar().dragForTest(p[0], parseInt(p[1] || "0"), parseFloat(p[2] || "0"), p[3] || ""))
                else if (step === 3) cap("drag")
                else if (step === 6) { const e = ev(p[0]); console.warn("CALTEST dragged", JSON.stringify(e ? [e.start_utc, e.end_utc] : null)); cap("dragged"); Qt.quit() }
            } else if (arg("cal-cards") && step >= 2) {
                // --cal-cards=<subject>|<subject>…: each event's card, a step
                // to open and one to capture (TASK-0636).
                // (Each held open for --cal-hold steps, for a screen grab:
                // the window's own grab leaves popups out.)
                const hold = parseInt(arg("cal-hold", "2")), list = arg("cal-cards").split("|"), k = Math.floor((step - 2) / hold), sub = list[k]
                if (!sub) { Qt.quit(); return }
                if ((step - 2) % hold === 0) console.warn("CALTEST card", sub, needCalendar().cardForTest(sub), Date.now())
                else if ((step - 2) % hold === 1) {
                    // (And where the keyboard focus is, with its ring or not: TASK-0777.)
                    const f = window.activeFocusItem
                    console.warn("CALTEST card layout", sub, JSON.stringify(needCalendar().cardLayoutForTest()), "focus", f ? String(f.Accessible.name) : "", f && f.ringOff !== undefined ? "ring " + !f.ringOff : "")
                    cap("card-" + k)
                }
                else if ((step - 2) % hold === hold - 1) needCalendar().detailsForTest.close()
            } else if (arg("cal-oof") && step >= 2) {
                // --cal-oof=<title> --cal-start=<ISO day>: the work plan's Set
                // out of office for that day, then the day's plan.
                const c = needCalendar()
                if (step === 4) console.warn("CALTEST oof", c.outOfOfficeForTest(new Date(arg("cal-start")), arg("cal-oof")))
                else if (step === 9) { console.warn("CALTEST oof plan", JSON.stringify(c.workPlan.map(p => [p.type, p.start]))); Qt.quit() }
            } else if (arg("cal-setup") && step >= 2) {
                // --cal-setup=<act>|<act>…: the work plan set-up, an act
                // each --cal-hold steps (planSetupForTest's), logging it.
                const c = needCalendar(), hold = parseInt(arg("cal-hold", "2")), plan = arg("cal-setup").split("|"), k = Math.floor((step - 2) / hold), it = plan[k]
                if (!it) { console.warn("CALTEST setup end", c.planSetupForTest("state")); Qt.quit(); return }
                if ((step - 2) % hold === 0) console.warn("CALTEST setup", it, c.planSetupForTest(it), Date.now())
            } else if (arg("cal-plan") && step >= 2) {
                // --cal-plan=<act>|<act>…: the work plan card
                // (planCardForTest's acts), held as --cal-setup.
                const c = needCalendar(), hold = parseInt(arg("cal-hold", "2")), plan = arg("cal-plan").split("|"), k = Math.floor((step - 2) / hold), it = plan[k]
                if (!it) { console.warn("CALTEST plan end", c.planCardForTest("state")); Qt.quit(); return }
                if ((step - 2) % hold === 0) console.warn("CALTEST plan", it, c.planCardForTest(it), Date.now())
                else console.warn("CALTEST plan state", c.planCardForTest("state"))
            } else if (arg("cal-groups") && step >= 2) {
                // --cal-groups=<plan>: the pane's group menus, one step at a
                // time ("name:act" or "name:act:new name", "|" apart; acts
                // as groupMenuAct's), logging the groups after each.
                const c = needCalendar(), plan = arg("cal-groups").split("|"), k = Math.floor((step - 2) / 3), it = plan[k]
                const log = n => console.warn("CALTEST groups", n, JSON.stringify(c.calendarGroups.map(g => [g.name, g.kind, g.order])), JSON.stringify(c.paneGroups.map(g => [g.key, g.calendars.map(x => x.name + "@" + x.order)])))
                if (!it) { log("end"); Qt.quit(); return }
                if ((step - 2) % 3 === 0) {
                    const [name, act, text] = it.split(":").map(x => x.replace(/~/g, " "))
                    if (act === "list") log("list")
                    else {
                    const g = c.paneGroups.find(x => (x.outlook && x.outlook.name === name) || (name === "mine" && x.kind === "mine"))
                    console.warn("CALTEST group act", name, act, !!g, g ? JSON.stringify(c.groupMenuItems(g).map(i => i.label + (i.enabled === false ? "(off)" : ""))) : "")
                    if (g) c.groupMenuAct(g, act)
                    if (text !== undefined) c.finishGroupEdit(text)
                    if (act === "delete") console.warn("CALTEST group delete", c.confirmGroupDeleteForTest())
                    }
                } else if ((step - 2) % 3 === 2) log(it)
            } else if (arg("cal-keys") && step >= 2) {
                // --cal-keys=<key>,<key>…: Teams' calendar keys ("Alt+Shift+1",
                // "Ctrl+Alt+Left", "Home"…) one a step, each one's range.
                const keys = arg("cal-keys").split(","), k = keys[step - 2]
                // (--cal-hold=<steps>: stay up that long after, for a screen grab.)
                if (!k) { if (step - 2 < keys.length + parseInt(arg("cal-hold", "0"))) return; Qt.quit(); return }
                const parts = k.split("+"), name = parts[parts.length - 1]
                needCalendar().keyForTest(name, parts.indexOf("Alt") >= 0, parts.indexOf("Ctrl") >= 0, parts.indexOf("Shift") >= 0)
                Qt.callLater(() => { weekState(k); console.warn("CALTEST focus", needCalendar().focusForTest()) })
                // (The pane over a narrow calendar, and the focused item's name, once it settles.)
                Qt.callLater(() => Qt.callLater(() => { var c = needCalendar(), f = window.activeFocusItem
                    console.warn("CALTEST pane", JSON.stringify({ overlay: c.paneOverlay, open: c.paneOverlayOpen, focus: f ? String(f.Accessible.name) : "" })) }))
            } else if (args.indexOf("--cal-week") >= 0 && step >= 2 && step <= 9) {
                const c = needCalendar()
                if (step === 2) { weekState("workweek"); cap("week-workweek") }
                else if (step === 3) c.view = "week"
                else if (step === 4) { weekState("week"); cap("week-week") }
                else if (step === 5) c.view = "month"
                else if (step === 6) { weekState("month"); cap("week-month") }
                else if (step === 7) c.view = "workweek"
                else if (step === 8) { weekState("back"); cap("week-back") }
                else if (step === 9 && !arg("cal-watch")) Qt.quit()
            } else if (arg("cal-respond") && step === 2) {
                // --cal-respond=<subject>|<Accept|Tentative|Decline|Follow>|<series 0/1>|<note>
                const p = arg("cal-respond").split("|"), e = ev(p[0])
                console.warn("CALTEST respond", p[0], !!e, e ? e.response : "")
                if (e) { needCalendar().cardForTest(p[0]); needCalendar().respondForTest(p[1], p[2] === "1", p[3] || "") }
            } else if (arg("cal-respond") && step === 8) {
                const p = arg("cal-respond").split("|"), e = ev(p[0])
                console.warn("CALTEST answered", p[0], e ? e.response : "gone"); needCalendar().cardForTest(p[0])
            } else if (arg("cal-respond") && step === 9) cap("answered")
            else if (arg("cal-respond") && step === 10) Qt.quit()
            // --cal-delete=<subject>: deletes your events with that subject
            // (a series as a whole) once the calendar has loaded them (up to
            // a minute), then reports what is left (test clean-up).
            else if (arg("cal-delete") && step >= 2 && !calTest.deletedAt) {
                const mine = JSON.parse(calendarBackend.calendarJson).filter(e => e.subject === arg("cal-delete"))
                if (!mine.length && step < 20) return void step++
                const ids = [...new Set(mine.map(e => e.series_master_id || e.id))]
                console.warn("CALTEST delete", mine.length, ids.length); for (const id of ids) backend.deleteEvent(id)
                calTest.deletedAt = step
            } else if (arg("cal-delete") && step === calTest.deletedAt + 6) { console.warn("CALTEST deleted, left", JSON.parse(calendarBackend.calendarJson).filter(e => e.subject === arg("cal-delete")).length); Qt.quit() }
            else if (arg("cal-schedule") && step === 2) {
                // --cal-schedule=<title> with --cal-attendee, --cal-channel=Team/Channel,
                // --cal-start=<ISO>, --cal-minutes, --cal-repeat=<index> --cal-until=<date>,
                // --cal-location, --cal-body; --cal-save-only captures without sending.
                const ch = arg("cal-channel").split("/")
                const s = new Date(arg("cal-start", new Date(Date.now() + 86400000).toISOString()))
                if (ch.length === 2) { const t = (JSON.parse(chatBackend.teamsJson || "[]")).find(t => t.name === ch[0]); const c = t ? t.channels.find(c => c.name === ch[1]) : null; needCalendar().newChannelMeeting(t ? t.id : "", ch[0], c ? c.id : "", ch[1]) }
                else needCalendar().newMeeting()
                const f = needCalendar().pageFormForTest()
                f.typeTitleForTest(arg("cal-schedule"))
                f.setTimesForTest(s, new Date(s.getTime() + parseInt(arg("cal-minutes", "30")) * 60000))
                // (OST test accounts only: in a harness run the backend refuses
                // anyone else, OST_HARNESS_ACCOUNTS's addresses aside, and
                // logs "Refused in a test run"; nothing is sent. TASK-0841.)
                const att = arg("cal-attendee").trim()
                if (att) f.addAttendeeForTest(att, att)
                if (arg("cal-location")) f.setLocationForTest(arg("cal-location"))
                if (arg("cal-body")) f.typeBodyForTest(arg("cal-body"))
                // --cal-category=<name>, --cal-reminder=<minutes>, --cal-private:
                // the New event's Categories ▾, Reminder ▾ and Private ▾.
                if (arg("cal-category")) f.eventCategories = [arg("cal-category").replace(/~/g, " ")]
                if (arg("cal-reminder")) f.reminder = parseInt(arg("cal-reminder"))
                if (args.indexOf("--cal-private") >= 0) f.sensitivity = "private"
                // --cal-target=<calendar name>: the form's calendar picker.
                if (arg("cal-target")) { const t = needCalendar().calendarList.find(c => c.name === arg("cal-target").replace(/~/g, " ")); console.warn("CALTEST target", !!t); if (t) f.targetCalendar = t.id }
            } else if (arg("cal-schedule") && step === 3 && arg("cal-repeat")) {
                needCalendar().pageFormForTest().pickRepeatForTest(parseInt(arg("cal-repeat")))
            } else if (arg("cal-schedule") && step === 4 && arg("cal-repeat")) {
                cap("recurrence"); needCalendar().pageFormForTest().saveRecurrenceForTest(arg("cal-until") ? new Date(arg("cal-until") + "T00:00:00") : null)
            } else if (arg("cal-schedule") && step === 5) { calTest.scheduledBefore = JSON.parse(calendarBackend.calendarJson || "[]").filter(e => e.subject === arg("cal-schedule")); cap("form-filled") }
            else if (arg("cal-schedule") && step === 6) { if (args.indexOf("--cal-save-only") < 0) needCalendar().pageFormForTest().submitForTest(); else Qt.quit() }
            else if (arg("cal-schedule") && step === 12) { const e = ev(arg("cal-schedule")); console.warn("CALTEST scheduled", arg("cal-schedule"), !!e, e ? JSON.stringify({ join: !!e.join_url, channel: e.channel_id, attendees: e.attendees.length, type: e.event_type, categories: e.categories, sensitivity: e.sensitivity, calendar: e.calendar_id || "" }) : ""); if (e) needCalendar().cardForTest(e.subject) }
            else if (arg("cal-schedule") && step === 13) cap("scheduled")
            else if (arg("cal-schedule") && step === 14 && args.indexOf("--cal-schedule-cancel") < 0) Qt.quit()
            // --cal-schedule-cancel: cancel the meeting just made, from its event page, under the id
            // OST holds for it now (the schedule result's REST id when its immutable id wasn't found
            // yet; TASK-0869), then check it's gone or cancelled. The meeting is the one with that
            // subject that wasn't there before the schedule (a rerun's older one is never taken), and
            // the check follows its id, then its iCalUId (its id can change form). In a test run the
            // guard reads its people first; a refusal shows as "Refused in a test run" and false.
            else if (arg("cal-schedule") && step === 14) {
                const m = CalTestEvents.madeSince(calTest.scheduledBefore, JSON.parse(calendarBackend.calendarJson || "[]"), arg("cal-schedule"))
                if (m.ambiguous) console.warn("CALTEST schedule-cancel ambiguous: more than one new event with that subject")
                const e = m.event
                calTest.cancelId = e ? e.id : ""; calTest.cancelUid = e ? (e.ical_uid || "") : ""
                console.warn("CALTEST schedule-cancel id", calTest.cancelId, "form", calTest.cancelId.length > 100 ? "rest" : "immutable", "page", !!e && needCalendar().pageByIdForTest(calTest.cancelId))
                if (!e) Qt.quit()
            } else if (arg("cal-schedule") && step === 15) needCalendar().pageFormForTest().openCancelForTest()
            else if (arg("cal-schedule") && step === 16) needCalendar().pageFormForTest().confirmCancelForTest("")
            else if (arg("cal-schedule") && step === 21) {
                console.warn("CALTEST schedule-cancel cancelled", CalTestEvents.cancelledEvent(JSON.parse(calendarBackend.calendarJson || "[]"), { id: calTest.cancelId, ical_uid: calTest.cancelUid }), "id", calTest.cancelId)
                Qt.quit()
            }
            // --cal-card-cancel=<subject>|<single|occurrence|following|series>|<message>:
            // the card's Cancel (a series' ▾ menu), the cancel message, Send.
            else if (arg("cal-card-cancel") && step === 5) {
                const p = arg("cal-card-cancel").split("|")
                console.warn("CALTEST card-cancel card", needCalendar().cardForTest(p[0]), JSON.stringify(needCalendar().cancelScopeItemsForTest()))
                console.warn("CALTEST card-cancel layout", JSON.stringify(needCalendar().cardLayoutForTest()))
                cap("cardcancel-card")
            } else if (arg("cal-card-cancel") && step === 6) { if (needCalendar().detailsForTest.series) needCalendar().cancelMenuForTest() }
            else if (arg("cal-card-cancel") && step === 7) { console.warn("CALTEST card-cancel menu", needCalendar().cancelScopeMenuForTest.opened); cap("cardcancel-menu") }
            else if (arg("cal-card-cancel") && step === 8) { const p = arg("cal-card-cancel").split("|"); needCalendar().cancelScopeMenuForTest.close(); needCalendar().cancelForTest(p[1], p[2] || "") }
            else if (arg("cal-card-cancel") && step === 9) {
                const d = needCalendar().detailsForTest
                console.warn("CALTEST card-cancel compose", d.cancelScope, "card", d.x, d.y, d.width, d.height)
                console.warn("CALTEST card-cancel compose layout", JSON.stringify(needCalendar().cardLayoutForTest()))
                cap("cardcancel-compose")
            } else if (arg("cal-card-cancel") && step === 10) { if (args.indexOf("--cal-no-send") < 0) needCalendar().sendCancelForTest(); else needCalendar().detailsForTest.close() }
            else if (arg("cal-card-cancel") && step === 15) { const s = arg("cal-card-cancel").split("|")[0]; console.warn("CALTEST card-cancel done", calTest.done, JSON.stringify(JSON.parse(calendarBackend.calendarJson).filter(e => e.subject === s).map(e => e.start_utc + (e.is_cancelled ? " cancelled" : "")))); Qt.quit() }
            // --cal-page-cancel=<subject>|<scope>|<message>: the event page's
            // Cancel meeting (a series' ▾), Outlook's dialog, Send.
            // --cal-page=<subject>|<scope>: your event's or an invitation's
            // page (Outlook's form): its layout and shots, the time panel,
            // then it quits.
            else if (arg("cal-page") && step === 5) console.warn("CALTEST page", needCalendar().pageForTest(arg("cal-page").split("|")[0], arg("cal-page").split("|")[1] || ""))
            else if (arg("cal-page") && step === 7) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST page charm", f.charm, JSON.stringify(f.event.charm || ""), f.reminder, f.sentAt, f.showAs, f.sensitivity, JSON.stringify(f.eventCategories)); console.warn("CALTEST page layout", f.outlookPage, f.mode, f.scope, JSON.stringify(needCalendar().layoutForTest(f, f))); cap("page") }
            else if (arg("cal-page") && step === 8) { const f = needCalendar().pageFormForTest(); if (f.outlookEdit) f.timeOpen = true; f.moreSuggestions = true }
            else if (arg("cal-page") && step === 9) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST page open layout", JSON.stringify(needCalendar().layoutForTest(f, f))); cap("page-open") }
            // --cal-page-menus=share,busy,…: each of the page's menus, opened
            // and captured in turn (cal-page-menu-<name>.png).
            else if (arg("cal-page") && arg("cal-page-menus") && step >= 10 && step < 10 + arg("cal-page-menus").split(",").length * 2) {
                const f = needCalendar().pageFormForTest(), names = arg("cal-page-menus").split(","), k = Math.floor((step - 10) / 2), m = f.pageMenuForTest(names[k])
                f.timeOpen = false
                if ((step - 10) % 2 === 0) { const prev = k > 0 ? f.pageMenuForTest(names[k - 1]) : null; if (prev) prev.close(); f.moreSuggestions = false; if (m) m.open(); console.warn("CALTEST page menu", names[k], !!m) }
                else { if (m) console.warn("CALTEST page menu geometry", names[k], JSON.stringify(m.contentItem.mapToItem(f, 0, 0)), m.width, m.height); cap("page-menu-" + names[k]) }
            }
            // --cal-page-set=reminder:<min>|showAs:<Free…>: saved as Outlook's
            // form does (Graph PATCH), then the page reopened from the
            // refreshed calendar.
            else if (arg("cal-page") && arg("cal-page-set") && step === 10) {
                const f = needCalendar().pageFormForTest(), p = arg("cal-page-set").split(":")
                if (p[0] === "reminder") f.pickReminderForTest(parseInt(p[1])); else if (p[0] === "showAs") f.pickShowAsForTest(p[1])
            }
            else if (arg("cal-page") && arg("cal-page-set") && step === 13) console.warn("CALTEST page set done", calTest.done)
            // --cal-page-popout: Open in new window, captured, closed again.
            else if (arg("cal-page") && args.indexOf("--cal-page-popout") >= 0 && step === 10) needCalendar().pageFormForTest().command("popout")
            else if (arg("cal-page") && args.indexOf("--cal-page-popout") >= 0 && step === 11) { const w = needCalendar().popoutForTest; console.warn("CALTEST page popout", !!w, w ? w.visible + " " + w.width + "x" + w.height : "", needCalendar().pageFormForTest().poppedOut, needCalendar().formOpen); if (w) w.contentItem.grabToImage(r => r.saveToFile(dir + "cal-page-popout.png")) }
            else if (arg("cal-page") && args.indexOf("--cal-page-popout") >= 0 && step === 12) { const w = needCalendar().popoutForTest; if (w) w.close() }
            else if (arg("cal-page") && args.indexOf("--cal-page-popout") >= 0 && step === 13) console.warn("CALTEST page popin", needCalendar().pageFormForTest().poppedOut, needCalendar().pageFormForTest().parent === null ? "none" : "back")
            // --cal-page-steps=<step>;;<step>…: from step 10, one a tick:
            // "cap:<name>" captures, "log:<expression>" logs it, "wait"
            // waits, anything else runs with f (the page) and cv (the
            // calendar) (Outlook's form's parts, TASK-0274..0276).
            else if (arg("cal-page") && arg("cal-page-steps") && step >= 10 && step < 10 + arg("cal-page-steps").split(";;").length) {
                const f = needCalendar().pageFormForTest(), s = arg("cal-page-steps").split(";;")[step - 10]
                const hs = harnessScript.item
                if (!hs) return
                try {
                    if (s.startsWith("cap:")) cap(s.slice(4))
                    else if (s.startsWith("log:")) console.warn("CALTEST page log", s.slice(4), JSON.stringify(hs.value(s.slice(4), f, needCalendar())))
                    else if (s !== "wait") hs.run(s, f, needCalendar())
                } catch (e) { console.warn("CALTEST page step failed", s, e) }
            }
            else if (arg("cal-page") && step === Math.max(10, arg("cal-page-menus") ? 10 + arg("cal-page-menus").split(",").length * 2 : 0, arg("cal-page-set") || args.indexOf("--cal-page-popout") >= 0 ? 14 : 0,
                                                        arg("cal-page-steps") ? 10 + arg("cal-page-steps").split(";;").length : 0)) Qt.quit()
            else if (arg("cal-page-cancel") && step === 5) console.warn("CALTEST page-cancel page", needCalendar().pageForTest(arg("cal-page-cancel").split("|")[0]))
            else if (arg("cal-page-cancel") && step === 6) { console.warn("CALTEST page-cancel layout", JSON.stringify(needCalendar().layoutForTest(needCalendar().pageFormForTest(), needCalendar().pageFormForTest()).slice(0, 160))); cap("pagecancel-page") }
            else if (arg("cal-page-cancel") && step === 7) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST page-cancel menu", f.seriesScoped, JSON.stringify(f.pageCancelItemsForTest())); f.openCancelForTest(arg("cal-page-cancel").split("|")[1]) }
            else if (arg("cal-page-cancel") && step === 8) { console.warn("CALTEST page-cancel dialog", needCalendar().pageFormForTest().cancelOpenForTest); cap("pagecancel-dialog") }
            else if (arg("cal-page-cancel") && step === 9) { if (args.indexOf("--cal-no-send") < 0) needCalendar().pageFormForTest().confirmCancelForTest(arg("cal-page-cancel").split("|")[2] || ""); else Qt.quit() }
            else if (arg("cal-page-cancel") && step === 14) { const s = arg("cal-page-cancel").split("|")[0]; console.warn("CALTEST page-cancel done", calTest.done, JSON.stringify(JSON.parse(calendarBackend.calendarJson).filter(e => e.subject === s).map(e => e.start_utc))); Qt.quit() }
            // --cal-outlook-language=1: Outlook's language and time zone post on
            // its own (TASK-0809: a test mailbox whose language was never saved);
            // --cal-mailbox-settings=1: the mailbox's settings (Graph). Test
            // builds only (the backend's actions are behind test-harness).
            else if ((arg("cal-outlook-language") || arg("cal-mailbox-settings")) && step === 3) calendarBackend.calendarAction(arg("cal-outlook-language") ? "outlookLanguage" : "mailboxSettings", "{}")
            else if (arg("cal-outlook-language") && arg("cal-mailbox-settings") && step === 6) calendarBackend.calendarAction("mailboxSettings", "{}")
            else if ((arg("cal-outlook-language") || arg("cal-mailbox-settings")) && step === 9) Qt.quit()
            // --cal-slot-new=<YYYY-MM-DDTHH:MM> (local): a 30-minute slot
            // selected there and opened as its double click does (New event
            // at that slot's times, TASK-0740); its compose link logged.
            else if (arg("cal-slot-new") && step === 4) {
                const c = needCalendar(), d = new Date(arg("cal-slot-new"))
                c.selDate = d; c.selStart = d.getHours() * 60 + d.getMinutes(); c.selEnd = c.selStart + 30
                c.openFormAtSelection()
                console.warn("CALTEST slot-new", c.selCol, decodeURIComponent(c.composeUrl))
            } else if (arg("cal-slot-new") && step === 12) { cap("slot-new"); Qt.quit() }
            // --cal-window-close=<subject>: the event's window shut by Esc's
            // action and by its Close, untouched (shuts at once) and after a
            // change (Discard event first; its OK shuts it), TASK-0739.
            else if (arg("cal-window-close") && [2, 8, 14].indexOf(step) >= 0) console.warn("CALTEST window-close open", step, needCalendar().pageForTest(arg("cal-window-close")), needCalendar().formShownForTest())
            else if (arg("cal-window-close") && step === 5) { needCalendar().pageFormForTest().requestClose(); Qt.callLater(() => console.warn("CALTEST window-close esc untouched shown", needCalendar().formShownForTest())) }
            else if (arg("cal-window-close") && step === 11) { needCalendar().pageFormForTest().stripCloseForTest(); Qt.callLater(() => console.warn("CALTEST window-close close untouched shown", needCalendar().formShownForTest())) }
            else if (arg("cal-window-close") && step === 17) { const f = needCalendar().pageFormForTest(); f.dirty = true; f.stripCloseForTest(); Qt.callLater(() => console.warn("CALTEST window-close close changed discard", f.discardShownForTest(), "shown", needCalendar().formShownForTest())) }
            else if (arg("cal-window-close") && step === 19) { cap("window-discard"); needCalendar().pageFormForTest().discardOkForTest(); Qt.callLater(() => console.warn("CALTEST window-close discard ok shown", needCalendar().formShownForTest())) }
            else if (arg("cal-window-close") && step === 21) Qt.quit()
            else if (arg("cal-cancel") && step === 2) {
                // --cal-cancel=<subject> [--cal-cancel-id=<id>] [--cal-cancel-note=<text>]: the
                // event page's Cancel meeting, for the event with that id, else the only one with
                // that subject. Two or more with the subject and no id: it names them and stops
                // rather than pick one (TASK-0835). The check after follows the opened event's id.
                // An event in another week needs --cal-date=<its day>; that week's events load a few
                // seconds after the switch, so it waits up to 30 s for the event to show.
                const evs = JSON.parse(calendarBackend.calendarJson || "[]")
                const want = arg("cal-cancel-id"), subj = arg("cal-cancel"), ch = subj.endsWith("#channel")
                const found = want ? { event: evs.find(e => e.id === want) || null, ids: [want], ambiguous: false }
                    : CalTestEvents.bySubject(ch ? evs.filter(e => !!e.channel_id) : evs, ch ? subj.slice(0, -8) : subj)
                if (found.ambiguous) { console.warn("CALTEST cancel ambiguous", found.ids.length, found.ids.join(" ")); Qt.quit() }
                else if (!found.event && calTest.cancelWaits < 10) { calTest.cancelWaits++; return }
                // Not in this week and no --cal-date: the next week once (a meeting made for
                // "tomorrow" on a Saturday is there; live 2026-12-19, the check missed it).
                else if (!found.event && !calTest.cancelNextWeek && !arg("cal-date")) {
                    calTest.cancelNextWeek = true; calTest.cancelWaits = 0
                    const c = needCalendar(), n = new Date(c.start); n.setDate(n.getDate() + 7); c.start = n
                    console.warn("CALTEST cancel next week", c.start.toISOString().slice(0, 10)); return
                }
                else {
                    calTest.cancelId = found.event ? found.event.id : ""; calTest.cancelUid = found.event ? (found.event.ical_uid || "") : ""
                    console.warn("CALTEST cancel page", !!calTest.cancelId && needCalendar().pageByIdForTest(calTest.cancelId), "id", calTest.cancelId)
                    if (!calTest.cancelId) Qt.quit()
                }
            } else if (arg("cal-cancel") && step === 3 && calTest.cancelId) { needCalendar().pageFormForTest().openCancelForTest(); }
            else if (arg("cal-cancel") && step === 4 && calTest.cancelId) { cap("cancel"); needCalendar().pageFormForTest().confirmCancelForTest(arg("cal-cancel-note")) }
            else if (arg("cal-cancel") && step === 9 && calTest.cancelId) { console.warn("CALTEST cancelled", CalTestEvents.cancelledEvent(JSON.parse(calendarBackend.calendarJson || "[]"), { id: calTest.cancelId, ical_uid: calTest.cancelUid }), "id", calTest.cancelId); Qt.quit() }
            // --cal-joinid=<meeting ID>|<passcode>: Join with an ID, its
            // pre-join captured, then cancelled (never joined).
            else if (arg("cal-joinid") && step === 2) { const p = arg("cal-joinid").split("|"); needCalendar().joinIdForTest.openFresh(); needCalendar().joinIdForTest.close(); needCalendar().joinWithId(p[0], p[1] || "") }
            else if (arg("cal-joinid") && step === 9) { console.warn("CALTEST joinid prejoin", needPreJoin().visible, needPreJoin().subject, needPreJoin().joinUrl.slice(0, 60)); if (needPreJoin().visible) needPreJoin().contentItem.grabToImage(r => r.saveToFile(dir + "cal-joinid-prejoin.png")) }
            else if (arg("cal-joinid") && step === 11) { if (needPreJoin().visible) needPreJoin().close() }
            else if (arg("cal-joinid") && step === 14) Qt.quit()
            // --cal-rsvp-note=<subject>|<Accept|Tentative|Decline|Follow>|<note>:
            // the invitation's page ▸ RSVP with note ▸ Confirm.
            else if (arg("cal-rsvp-note") && step === 2) console.warn("CALTEST rsvp page", needCalendar().pageForTest(arg("cal-rsvp-note").split("|")[0]))
            else if (arg("cal-rsvp-note") && step === 4) needCalendar().pageFormForTest().openRsvpNoteForTest()
            else if (arg("cal-rsvp-note") && step === 5) { console.warn("CALTEST rsvp-note open", needCalendar().pageFormForTest().rsvpNoteOpen); cap("rsvp-note-open") }
            else if (arg("cal-rsvp-note") && step === 6) { const p = arg("cal-rsvp-note").split("|"); needCalendar().pageFormForTest().confirmRsvpNoteForTest(p[1], p[2] || "") }
            else if (arg("cal-rsvp-note") && step === 11) { const s = arg("cal-rsvp-note").split("|")[0], e = ev(s) || ev("Following: " + s); console.warn("CALTEST rsvp-note answered", e ? e.response : "gone", e ? e.show_as : "") }
            else if (arg("cal-rsvp-note") && step === 12) Qt.quit()
            // --cal-edit=<subject>|<new title>[|<occurrence|series>]: your
            // meeting's page (a series' occurrence's or all events'), a new
            // title, Send update (Teams' update request).
            else if (arg("cal-edit") && step === 2) console.warn("CALTEST edit page", needCalendar().pageForTest(arg("cal-edit").split("|")[0], arg("cal-edit").split("|")[2] || ""))
            else if (arg("cal-edit") && step === 4) needCalendar().pageFormForTest().typeTitleForTest(arg("cal-edit").split("|")[1])
            else if (arg("cal-edit") && step === 5) { cap("edit"); needCalendar().pageFormForTest().submitForTest() }
            else if (arg("cal-edit") && step === 11) { const t = arg("cal-edit").split("|")[1]; console.warn("CALTEST edited", !!ev(t), JSON.stringify(JSON.parse(calendarBackend.calendarJson).filter(e => e.subject === t).map(e => e.start_utc))); Qt.quit() }
            // --cal-buttons=<subject>: the event page's primary button as it
            // opens, once changed, and on a new form before and after an
            // attendee (nothing sent).
            else if (arg("cal-buttons") && step === 2) console.warn("CALTEST buttons page", needCalendar().pageForTest(arg("cal-buttons")))
            else if (arg("cal-buttons") && step === 4) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST buttons opened", JSON.stringify(f.primaryLabel), f.wasMeeting); cap("buttons-opened") }
            else if (arg("cal-buttons") && step === 5) needCalendar().pageFormForTest().typeTitleForTest(arg("cal-buttons") + " x")
            else if (arg("cal-buttons") && step === 6) { console.warn("CALTEST buttons changed", JSON.stringify(needCalendar().pageFormForTest().primaryLabel)); cap("buttons-changed") }
            else if (arg("cal-buttons") && step === 7) { needCalendar().formOpen = false; needCalendar().newMeeting() }
            else if (arg("cal-buttons") && step === 8) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST buttons new", JSON.stringify(f.primaryLabel)); f.addAttendeeForTest("ost-test3@scnetsolutions.com", "OST Test 3") }
            else if (arg("cal-buttons") && step === 9) { console.warn("CALTEST buttons new-attendee", JSON.stringify(needCalendar().pageFormForTest().primaryLabel)); needCalendar().formOpen = false; Qt.quit() }
            // --cal-repeat=<subject>|<weekdays, 0 = Sunday, e.g. 2,5>: your
            // series' page, a new weekly repeat, Send ▸ Edit series ▸ Save.
            else if (arg("cal-repeat") && step === 2) console.warn("CALTEST repeat page", needCalendar().pageForTest(arg("cal-repeat").split("|")[0]))
            else if (arg("cal-repeat") && step === 5) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST repeat loaded", f.summary(f.recurrence), JSON.stringify(f.primaryLabel)); f.setWeeklyDaysForTest(arg("cal-repeat").split("|")[1].split(",").map(Number)) }
            else if (arg("cal-repeat") && step === 6) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST repeat set", f.summary(f.recurrence), f.recurrenceEdited, JSON.stringify(f.primaryLabel)); cap("repeat-form"); f.submitForTest() }
            else if (arg("cal-repeat") && step === 7) { console.warn("CALTEST repeat dialog", needCalendar().pageFormForTest().editSeriesOpen); cap("repeat-edit-series"); needCalendar().pageFormForTest().confirmEditSeriesForTest() }
            else if (arg("cal-repeat") && step === 12) { console.warn("CALTEST repeat done", needCalendar().formOpen); Qt.quit() }
            // --cal-audience=<subject>|<address>|<name>|<1 all, 2 only added/removed>:
            // add an attendee on your event's page, Send ▸ Send update.
            else if (arg("cal-audience") && step === 2) console.warn("CALTEST audience page", needCalendar().pageForTest(arg("cal-audience").split("|")[0]))
            else if (arg("cal-audience") && step === 4) { const p = arg("cal-audience").split("|"); needCalendar().pageFormForTest().addAttendeeForTest(p[1], p[2]) }
            else if (arg("cal-audience") && step === 5) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST audience asks", f.asksAudience(), JSON.stringify(f.primaryLabel)); f.submitForTest() }
            else if (arg("cal-audience") && step === 6) { console.warn("CALTEST audience dialog", needCalendar().pageFormForTest().audienceOpen); cap("audience-dialog"); needCalendar().pageFormForTest().chooseAudienceForTest(Number(arg("cal-audience").split("|")[3] || 2)) }
            else if (arg("cal-audience") && step === 11) { console.warn("CALTEST audience done", needCalendar().formOpen); Qt.quit() }
            // --cal-following=<subject>|<new title>[|<weekdays, 0 = Sunday>]:
            // your series' card ▸ Edit ▾ ▸ This and all following events, a
            // new title (and weekly repeat), Send.
            else if (arg("cal-following") && step === 2) { const s = arg("cal-following").split("|")[0]; console.warn("CALTEST following card", needCalendar().cardForTest(s), JSON.stringify(needCalendar().editScopeItemsForTest())); cap("following-card") }
            else if (arg("cal-following") && step === 3) { const e = needCalendar().eventBySubject(arg("cal-following").split("|")[0]); needCalendar().detailsForTest.close(); if (e) needCalendar().openPage(e, "following") }
            else if (arg("cal-following") && step === 5) {
                const p = arg("cal-following").split("|"), f = needCalendar().pageFormForTest()
                console.warn("CALTEST following form", f.scope, f.attendeesLocked, f.summary(f.recurrence), JSON.stringify(f.repeatItemsForTest()))
                cap("following-form")
                f.typeTitleForTest(p[1])
                if (p[2]) f.setWeeklyDaysForTest(p[2].split(",").map(Number))
            }
            else if (arg("cal-following") && step === 6) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST following changed", f.summary(f.recurrence), f.recurrenceEdited, JSON.stringify(f.primaryLabel)); cap("following-changed"); f.submitForTest() }
            else if (arg("cal-following") && step === 7) console.warn("CALTEST following edit-series dialog", needCalendar().pageFormForTest().editSeriesOpen)
            else if (arg("cal-following") && step === 12) { console.warn("CALTEST following done", needCalendar().formOpen); Qt.quit() }
            // --cal-norepeat=<subject>: your series' page (All events in the
            // series): the repeat menu and "Does not repeat" (nothing sent).
            else if (arg("cal-norepeat") && step === 2) { const e = needCalendar().eventBySubject(arg("cal-norepeat")); console.warn("CALTEST norepeat page", !!e); if (e) needCalendar().openPage(e, "series") }
            else if (arg("cal-norepeat") && step === 4) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST norepeat menu", f.scope, f.summary(f.recurrence), JSON.stringify(f.repeatItemsForTest())); f.pickRepeatForTest(0); cap("norepeat-form") }
            else if (arg("cal-norepeat") && step === 5) { const f = needCalendar().pageFormForTest(); console.warn("CALTEST norepeat after", f.summary(f.recurrence), f.recurrenceEdited, f.dirty); needCalendar().formOpen = false; Qt.quit() }
            // --cal-channel-header=<team>/<channel>: that channel's header ▸
            // Schedule a meeting; the form it opens (never sent).
            else if (arg("cal-channel-header") && step === 2) {
                const p = arg("cal-channel-header").split("/"), t = JSON.parse(chatBackend.teamsJson || "[]").find(t => t.name === p[0]), c = t ? t.channels.find(c => c.name === p[1]) : null
                console.warn("CALTEST channel", !!c); if (c) { rail.current = "chat"; chatBackend.selectChat(c.id, c.name) }
            } else if (arg("cal-channel-header") && step === 5) { console.warn("CALTEST header", conversation.isChannel, conversation.chatId); conversation.scheduleMeeting() }
            else if (arg("cal-channel-header") && step === 7) { console.warn("CALTEST form channel", JSON.stringify(needCalendar().pageFormForTest().channel)); cap("channel-header-form") }
            else if (arg("cal-channel-header") && step === 9) { needCalendar().formOpen = false; Qt.quit() }
            // --cal-live (with --cal-wait=<seconds>): stay for a meeting to
            // start, capturing its start notification and the join bar.
            else if (args.indexOf("--cal-live") >= 0) {
                if (step % 5 === 0) console.warn("CALTEST live", calendarBackend.liveMeetingsJson)
                if (step % 5 === 0 && calendarBackend.liveMeetingsJson.length > 2) cap("live-" + step)
                // Several live: "View meetings" ▸ the Live meetings dialog, once.
                // --cal-live-one: the dialog with one live meeting too (to see
                // its roster); it's captured once the roster has come.
                if (window.liveMeetings.length > (args.indexOf("--cal-live-one") >= 0 ? 0 : 1) && !calTest.liveDialogShot) {
                    if (!liveMeetingsDialog.visible) { liveMeetingsDialog.open(); calTest.liveOpenedAt = step }
                    else if (step - calTest.liveOpenedAt >= 4) { cap("live-dialog"); calTest.liveDialogShot = true; console.warn("CALTEST live dialog", window.liveMeetings.length, calendarBackend.liveMeetingRostersJson) }
                } else if (calTest.liveDialogShot && liveMeetingsDialog.visible && step % 5 === 2) liveMeetingsDialog.close()
                if (step * 3 >= parseInt(arg("cal-wait", "300"))) Qt.quit()
            }
            else if (arg("cal-propose") && step === 2) {
                // --cal-propose=<subject>|<Tentative|Decline>|<start ISO>|<minutes>|<note>:
                // the invitation's card, then its propose-new-time answer.
                const p = arg("cal-propose").split("|"), e = ev(p[0])
                console.warn("CALTEST propose", p[0], !!e, e ? e.response : "")
                if (e) {
                    needCalendar().cardForTest(p[0])
                    needCalendar().proposeForTest(e, p[1] || "Tentative", new Date(p[2]), parseInt(p[3] || "30"), p[4] || "")
                }
            } else if (arg("cal-propose") && step === 3) cap("propose-dialog")
            else if (arg("cal-propose") && step === 4) needCalendar().sendProposalForTest()
            else if (arg("cal-propose") && step === 10) {
                const e = ev(arg("cal-propose").split("|")[0])
                console.warn("CALTEST proposed", e ? e.response : "gone"); if (e) needCalendar().cardForTest(e.subject)
            } else if (arg("cal-propose") && step === 11) { cap("proposed"); Qt.quit() }
            else if (arg("cal-proposals") && step === 3) {
                // --cal-proposals=<subject>: the organizer's card and page with
                // the attendees' proposed times.
                const e = ev(arg("cal-proposals"))
                console.warn("CALTEST proposals", !!e, e ? JSON.stringify(e.attendees) : "")
                if (e) needCalendar().cardForTest(e.subject)
            } else if (arg("cal-proposals") && step === 4) cap("proposals-card")
            else if (arg("cal-proposals") && step === 5) { needCalendar().detailsForTest.close(); console.warn("CALTEST proposals page", needCalendar().pageForTest(arg("cal-proposals"))) }
            else if (arg("cal-proposals") && step === 8) { console.warn("CALTEST proposals detail", JSON.stringify(needCalendar().pageFormForTest().detail.attendees || [])); cap("proposals-page"); Qt.quit() }
            else if (arg("cal-bar-fold-test")) {
                // --cal-bar-fold-test=<subject> (a narrow window, as
                // -qwindowgeometry 800x600): that event's page, then
                // barFoldTestForTest: picks from the bar's … do what the
                // bar's own button and menus do (TASK-0787). CALTEST
                // bar-fold PASS needs Print, Categories and Private folded
                // and each the same both ways.
                const c = needCalendar()
                if (step === 2) console.warn("CALTEST bar-fold page", c.pageForTest(arg("cal-bar-fold-test"), ""))
                else if (step === 5) {
                    const r = JSON.parse(c.pageFormForTest().barFoldTestForTest())
                    const ok = r.cases.length === 3 && r.cases.every(x => x.same)
                    console.warn("CALTEST bar-fold", ok ? "PASS" : "FAIL", JSON.stringify(r))
                    cap("bar-fold")
                } else if (step === 6) { c.formOpen = false; Qt.quit() }
            }
            else if (args.some(a => a === "--cal-overlaps" || a.startsWith("--cal-overlaps="))) {
                // --cal-overlaps[=<subject>] (with --cal-date): each view's
                // overlaps (calTest.overlaps), then that event's card and
                // page, Meet now and Join with an ID; a picture of each.
                // (--cal-overlaps-invite=<subject>: the invitation for its
                // page and meeting chat, "OST audit invite open" by default.)
                const c = needCalendar(), subj = arg("cal-overlaps"), invite = arg("cal-overlaps-invite", "OST audit invite open")
                const d = arg("cal-date")
                const seq = [
                    () => { c.view = "workweek" }, () => {}, () => { logOverlaps("workweek", c); cap("ov-workweek") },
                    () => { c.view = "week" }, () => {}, () => { logOverlaps("week", c); cap("ov-week") },
                    () => { c.view = "day" }, () => {}, () => { logOverlaps("day", c); cap("ov-day") },
                    () => { c.view = "month"; if (d) c.start = c.startFor(new Date(d + "T12:00:00")) }, () => {}, () => { logOverlaps("month", c); cap("ov-month") },
                    () => { c.view = "workweek"; if (d) c.start = c.startFor(new Date(d + "T12:00:00")) }, () => { if (subj) c.cardForTest(subj) },
                    () => { if (subj) { logOverlaps("card", c.detailsForTest.contentItem); cap("ov-card") } },
                    () => { c.detailsForTest.close(); if (subj) console.warn("CALTEST overlaps page", c.pageForTest(subj, "")) }, () => {}, () => {},
                    () => { if (subj && c.formOpen) { logOverlaps("page", c.pageFormForTest()); cap("ov-page") } },
                    () => { c.formOpen = false; c.meetNowForTest.openFresh() }, () => { logOverlaps("meetnow", c.meetNowForTest.contentItem); cap("ov-meetnow") },
                    () => { c.meetNowForTest.close(); c.joinIdForTest.openFresh() }, () => { logOverlaps("joinid", c.joinIdForTest.contentItem); cap("ov-joinid") },
                    // New meeting (the form) and its Scheduling Assistant.
                    () => { c.joinIdForTest.close(); c.newMeeting() }, () => {}, () => { logOverlaps("form", c.pageFormForTest()); cap("ov-form") },
                    () => { c.pageFormForTest().tab = "Scheduling Assistant" }, () => {}, () => { logOverlaps("assistant", c.pageFormForTest()); cap("ov-assistant") },
                    // An invitation's page (its RSVP bar).
                    () => { c.formOpen = false; console.warn("CALTEST overlaps invite page", c.pageForTest(invite, "")) }, () => {}, () => {},
                    () => { if (c.formOpen) { logOverlaps("invite-page", c.pageFormForTest()); cap("ov-invite-page") } },
                    // The invitation's meeting chat: its header and tabs,
                    // then its Details.
                    () => { c.formOpen = false; var e = c.eventBySubject(invite); if (e && e.join_url) window.calendarMeetingChat(e.join_url, e.subject, JSON.parse(calendarBackend.calendarJson)) }, () => {}, () => {},
                    () => { console.warn("CALTEST overlaps chat tabs", JSON.stringify(conversation.tabNames)); logOverlaps("meeting-chat", conversation); cap("ov-meeting-chat") },
                    () => { var i = conversation.tabNames.indexOf("Details"); console.warn("CALTEST overlaps details tab", i); if (i > 0) conversation.openTab(i) }, () => {}, () => {},
                    () => { logOverlaps("meeting-details", conversation); cap("ov-meeting-details") },
                    () => Qt.quit()
                ]
                if (step >= 2 && step - 2 < seq.length) seq[step - 2]()
            }
            else if (arg("cal-peek-tile")) {
                // --cal-peek-tile=<subject>: the card as a click on the
                // event's tile opens it (TASK-0757: right of the tile, 16
                // apart, or left when it doesn't fit; its top 56 over the
                // tile's, 28 clear of the foot), in root's coordinates.
                if (step === 2) console.warn("CALTEST peek-tile tile", needCalendar().cardFromTileForTest(arg("cal-peek-tile")), "root", needCalendar().width, needCalendar().height)
                else if (step === 4) { const d = needCalendar().detailsForTest; console.warn("CALTEST peek-tile card", JSON.stringify([Math.round(d.x), Math.round(d.y), Math.round(d.width), Math.round(d.height)]), d.opened, d.parent === needCalendar()); cap("peek-tile") }
                else if (step === 6) Qt.quit()
            }
            else if (args.indexOf("--cal-event-form") >= 0) {
                // New ▸ Event's form, kept open for --cal-wait seconds (drive
                // it over QTWEBENGINE_REMOTE_DEBUGGING), then the calendar.
                if (step === 1) needCalendar().openEventForm()
                else if (step === 8) cap("event-form")
                // --cal-popout: Open in new window, then the window itself.
                else if (step === 10 && args.indexOf("--cal-popout") >= 0) needCalendar().popOutCompose({})
                else if (step === 18 && args.indexOf("--cal-popout") >= 0) { const w = needCalendar().popoutForTest; console.warn("CALTEST popout", !!w && w.visible, w ? w.width + "x" + w.height : ""); if (w) w.contentItem.grabToImage(r => r.saveToFile(calTest.dir + "cal-popout.png")) }
                else if (step === 24 && args.indexOf("--cal-popout") >= 0) { const w = needCalendar().popoutForTest; if (w) w.close() }
                else if (step * 3 >= parseInt(arg("cal-wait", "180"))) { cap("event-form-end"); console.warn("CALTEST events", JSON.stringify(JSON.parse(calendarBackend.calendarJson).map(e => e.subject))); Qt.quit() }
            }
            else if (arg("cal-more")) {
                // TASK-0220 follow-ups. --cal-more=menus: the toolbar's "…"
                // and its Share, an event's right-click menu (--cal-peek)
                // with Charm; =split: every calendar ticked, Split view, then
                // put back; =copilot: a suggestion handed to Copilot
                // (--cal-prompt); =outlook: Outlook's own command
                // (--cal-outlook=<event subject or "surface">|<command>), kept
                // --cal-wait seconds for driving over remote debugging.
                const cv = needCalendar(), mode = arg("cal-more")
                let seq = []
                if (mode === "menus") seq = [
                    () => cap("more-start"),
                    () => cv.moreMenuForTest.open(), () => { console.warn("CALTEST more", JSON.stringify(cv.moreMenuItems.map(x => x.label))); cap("more-menu") },
                    () => { var i = cv.moreMenuItems.findIndex(x => x.label === "Filter" || x.label === "Filter applied"); if (i >= 0) cv.moreMenuForTest.openSubmenuForTest(i) },
                    () => { cap("more-filter"); var m = cv.moreMenuForTest.subMenu; if (m) m.openSubmenuForTest(3) }, () => cap("more-filter-meetings"),
                    () => { cv.moreMenuForTest.close(); var e = cv.eventBySubject(arg("cal-peek")); if (e) cv.tileMenuForTest(e); else console.warn("CALTEST no event", arg("cal-peek")) },
                    () => { console.warn("CALTEST tile", JSON.stringify(cv.tileMenuForTest(cv.eventBySubject(arg("cal-peek")) || {}).items.map(x => x.label || "-"))); cap("tile-menu") },
                    () => { var m = cv.tileMenuForTest(cv.eventBySubject(arg("cal-peek")) || {}); var i = m.items.findIndex(x => x.label === "Charm"); if (i >= 0) m.openSubmenuForTest(i) }, () => cap("tile-charm"),
                    () => { var m = cv.tileMenuForTest(cv.eventBySubject(arg("cal-peek")) || {}); var i = m.items.findIndex(x => x.label === "Show as"); if (i >= 0) m.openSubmenuForTest(i) }, () => cap("tile-showas"),
                    () => Qt.quit()
                ]
                // =instr: the tile menu's Instructions ▸ Create instruction (a
                // draft in Copilot's pane) and Manage instructions (Outlook's
                // settings) on --cal-peek.
                else if (mode === "instr") seq = [
                    () => { var e = cv.eventBySubject(arg("cal-peek")); var m = cv.tileMenuForTest(e || {}); var i = m.items.findIndex(x => x.label === "Instructions"); if (i >= 0) m.openSubmenuForTest(i) },
                    () => { console.warn("CALTEST instructions", JSON.stringify((cv.tileMenuForTest(cv.eventBySubject(arg("cal-peek")) || {}).items.find(x => x.label === "Instructions") || {}).submenu || [])); cap("instr-menu") },
                    () => { cv.tileMenuForTest(cv.eventBySubject(arg("cal-peek")) || {}).close(); cv.tileAct(cv.eventBySubject(arg("cal-instr-invite")) || { organizer: "OST Test 3", response: "tentativelyAccepted" }, "instr:create") },
                    () => {}, () => {}, () => {}, () => {}, () => {}, () => cap("instr-create"),
                    () => { cv.copilotOpen = false; cv.tileAct(cv.eventBySubject(arg("cal-peek")), "instr:manage") },
                    () => {}, () => {}, () => {}, () => {}, () => {}, () => cap("instr-manage"),
                    () => Qt.quit()
                ]
                else if (mode === "split") {
                    if (!calTest.splitSaved) calTest.splitSaved = JSON.stringify({ sel: cv.otherSelected, split: cv.splitView })
                    seq = [
                        () => { console.warn("CALTEST calendars", JSON.stringify(cv.calendarList.map(c => [c.section, c.name]))); cv.showAllCalendars = true }, () => cap("calendars-all"),
                        () => { for (var c of cv.otherCalendars) if (cv.otherSelected.indexOf(c.id) < 0 && (!arg("cal-split-only") || c.name.indexOf(arg("cal-split-only")) >= 0)) cv.toggleCalendar(c.id) },
                        () => {}, () => { console.warn("CALTEST extra", cv.extraEvents.length, "canSplit", cv.canSplit); cap("calendars-ticked") },
                        () => { cv.splitView = true }, () => {}, () => { console.warn("CALTEST split", cv.splitActive, cv.nCols, JSON.stringify(cv.splitPieces.map(p => [p.col, p.ev.subject]))); cap("split-view") },
                        () => { var o = JSON.parse(calTest.splitSaved); cv.splitView = o.split; for (var c of cv.otherCalendars) if ((cv.otherSelected.indexOf(c.id) >= 0) !== (o.sel.indexOf(c.id) >= 0)) cv.toggleCalendar(c.id); cv.showAllCalendars = false },
                        () => { console.warn("CALTEST restored", JSON.stringify(cv.otherSelected), cv.splitView); cap("split-restored"); Qt.quit() }
                    ]
                }
                else if (mode === "copilot") seq = [
                    () => cv.openCopilotWith(arg("cal-prompt", "Schedule 1 hour of focus time"), true),
                    () => {}, () => {}, () => {}, () => {}, () => cap("copilot-1"),
                    () => {}, () => {}, () => {}, () => {}, () => cap("copilot-2"),
                    () => { cv.moreMenuForTest.open() }, () => { console.warn("CALTEST more with pane", JSON.stringify(cv.moreMenuItems.map(x => x.label))); cap("copilot-more") },
                    () => { cv.moreMenuForTest.close(); cv.copilotOpen = false }, () => { cap("copilot-closed"); Qt.quit() }
                ]
                else if (mode === "outlook") {
                    const o = arg("cal-outlook").split("|"), wait = parseInt(arg("cal-wait", "60"))
                    // --cal-print-quiet: a print goes to its PDF only.
                    cv.printQuietlyForTest = args.indexOf("--cal-print-quiet") >= 0
                    if (step === 1) { if (o[0] === "surface") cv.openOutlookCommand(o.slice(1)); else { const e = cv.eventBySubject(o[0]); if (e) cv.openOwaItem(e, o[1] || ""); else console.warn("CALTEST no event", o[0]) } }
                    else if (step % 5 === 0 && step * 3 < wait) cap("outlook-" + step)
                    else if (step * 3 >= wait) { cap("outlook-end"); Qt.quit() }
                }
                if (step >= 1 && step - 1 < seq.length) seq[step - 1]()
            }
            else if (args.indexOf("--cal-narrow") >= 0) {
                // TASK-0407: the calendar at Teams' widths. For each
                // --cal-narrow-widths (default 1280,1000,900) the window is
                // made that wide, then a CALTEST narrow line (labels, the
                // folded pane, what went into "…", where the range and the
                // view button are and whether they overlap, the week shown
                // and the tiles' lines) and cal-narrow-<width>.png; then,
                // at the second width, the pane opened over the calendar
                // (cal-narrow-overlay.png) and its "…" menu
                // (cal-narrow-more.png). Quits after.
                const cv = needCalendar()
                const widths = arg("cal-narrow-widths", "1280,1000,900").split(",").map(Number)
                const log = tag => console.warn("CALTEST narrow", tag, cv.narrowStateForTest())
                const seq = []
                for (const w of widths) seq.push(() => { window.width = w }, () => { log(w); cap("narrow-" + w) })
                seq.push(() => { window.width = widths[Math.min(1, widths.length - 1)] },
                         () => { cv.togglePane() }, () => { log("overlay"); cap("narrow-overlay") },
                         () => { cv.paneOverlayOpen = false; cv.moreMenuForTest.open() }, () => { log("more"); cap("narrow-more") },
                         () => { cv.moreMenuForTest.close(); if (args.indexOf("--cal-narrow-today") >= 0) cv.shift(1) },
                         // --cal-narrow-today: Today's icon on the next week
                         // (an arrow back), then with Copilot's pane open,
                         // where Today goes into "…" (cal-narrow-today.png).
                         () => { if (args.indexOf("--cal-narrow-today") >= 0) { log("next-week"); cv.shift(-1); cv.copilotOpen = true } },
                         () => { if (args.indexOf("--cal-narrow-today") >= 0) cv.moreMenuForTest.open() },
                         () => { if (args.indexOf("--cal-narrow-today") >= 0) { log("today-in-more"); cap("narrow-today") } },
                         () => { cv.moreMenuForTest.close(); cv.copilotOpen = false; if (args.indexOf("--cal-stay") < 0) Qt.quit() })
                if (step >= 1 && step - 1 < seq.length) seq[step - 1]()
            }
            else if (args.indexOf("--cal-extras") >= 0) {
                // TASK-0220: Filter, view menu, Time scale, Day count, Saved
                // views, Copilot, the Event form. Every setting changed is
                // put back (they roam to Teams).
                const cv = needCalendar(), st = () => console.warn("CALTEST state", cv.filterStateForTest())
                const fmenu = () => cv.filterInline ? cv.filterMenuForTest : cv.moreMenuForTest.subMenu
                const openFilter = () => { if (cv.filterInline) cv.filterMenuForTest.open(); else { cv.moreMenuForTest.open(); cv.moreMenuForTest.openSubmenuForTest(cv.moreMenuItems.findIndex(x => x.act === "filter")) } }
                const saved = JSON.stringify(cv.filterMap), seq = [
                    st, () => { st(); cap("extras-start") },
                    () => openFilter(), () => { st(); cap("filter-menu") },
                    () => fmenu().openSubmenuForTest(3), () => cap("filter-meetings"),
                    () => fmenu().openSubmenuForTest(7), () => cap("filter-categories"),
                    () => fmenu().openSubmenuForTest(8), () => cap("filter-showas"),
                    () => { cv.filterMenuForTest.close(); cv.moreMenuForTest.close(); cv.filterAct(["toggle", "General", "Appointments"]) }, () => { st(); cap("filter-appointments-off") },
                    () => cv.filterAct(["toggle", "General", "Appointments"]), () => { st(); console.warn("CALTEST filters restored", JSON.stringify(cv.filterMap) === saved) },
                    () => cv.viewMenuForTest.open(), () => cap("view-menu"),
                    () => cv.viewMenuForTest.openSubmenuForTest(7), () => cap("view-timescale"),
                    () => cv.viewMenuForTest.openSubmenuForTest(0), () => cap("view-days"),
                    () => cv.viewMenuForTest.openSubmenuForTest(8), () => cap("view-saved"),
                    () => { cv.viewMenuForTest.close(); cv.viewAct(["scale", 15]) }, () => { st(); cap("timescale-15") },
                    () => cv.viewAct(["scale", 30]), () => cv.viewAct(["days", 3]), () => { st(); cap("day-3") },
                    () => cv.viewAct(["days", 1]), () => { cv.viewAct(["view", "workweek"]); st() },
                    () => cv.viewAct(["saveView"]), () => cap("save-view"),
                    () => cv.charmPickerForTest.open(), () => cap("save-view-charms"),
                    () => { cv.charmPickerForTest.close(); cv.saveViewForTest.close(); cv.saveView(null, "OST TEST 220 view", 3) }, () => {}, () => { st(); cv.viewMenuForTest.open(); cv.viewMenuForTest.openSubmenuForTest(8) }, () => cap("view-saved-one"),
                    () => { cv.viewMenuForTest.close(); var v = cv.savedViews.find(x => x.viewName === "OST TEST 220 view"); if (v) cv.calendarAction("deleteView", JSON.stringify({ id: v.id })) }, () => {}, () => { st(); cv.loadPrefs() }, () => st(),
                    () => { cv.dabChipsForTest.visible = true }, () => cap("copilot-chips"),
                    () => { cv.dabChipsForTest.visible = false; cv.copilotOpen = true }, () => {}, () => {}, () => {}, () => {}, () => {}, () => { st(); cap("copilot-pane") },
                    () => { cv.copilotOpen = false; cv.openEventForm() }, () => {}, () => {}, () => {}, () => {}, () => {}, () => {}, () => cap("event-form"),
                    () => { st(); Qt.quit() }
                ]
                if (step >= 1 && step - 1 < seq.length) seq[step - 1]()
            }
            else if (!arg("cal-respond") && !arg("cal-slot-new") && !arg("cal-window-close") && !arg("cal-delete") && !arg("cal-schedule") && !arg("cal-cancel") && !arg("cal-card-cancel") && !arg("cal-page-cancel") && !arg("cal-page") && !arg("cal-joinid") && !arg("cal-edit") && !arg("cal-buttons") && !arg("cal-repeat") && !arg("cal-audience") && !arg("cal-following") && !arg("cal-norepeat") && !arg("cal-channel-header") && !arg("cal-rsvp-note") && !arg("cal-propose") && !arg("cal-proposals") && !arg("cal-outlook-language") && !arg("cal-mailbox-settings") && args.indexOf("--cal-event-form") < 0 && args.indexOf("--cal-live") < 0) {
                // Pictures: the views, the card and page of --cal-peek, the form and dialogs.
                const peek = arg("cal-peek")
                const seq = [
                    () => cap((needCalendar().view) + "-view"),
                    () => { needCalendar().view = "week" }, () => cap("week-view"),
                    () => { needCalendar().view = "day" }, () => cap("day-view"),
                    () => { needCalendar().view = "month"; if (d) needCalendar().start = needCalendar().startFor(new Date(d + "T12:00:00")) }, () => {}, () => {}, () => { console.warn("CALTEST month", JSON.stringify(needCalendar().monthDebug())); cap("month-view") },
                    () => { needCalendar().view = "workweek"; if (d) needCalendar().start = needCalendar().startFor(new Date(d + "T12:00:00")) },
                    () => console.warn("CALTEST peek", peek, needCalendar().cardForTest(peek)), () => { console.warn("CALTEST peek layout", JSON.stringify(needCalendar().cardLayoutForTest())); cap("peek") },
                    () => { needCalendar().detailsForTest.close(); console.warn("CALTEST page", needCalendar().pageForTest(peek)) }, () => { console.warn("CALTEST page layout", JSON.stringify(needCalendar().layoutForTest(needCalendar().pageFormForTest(), needCalendar().pageFormForTest()))); cap("page") },
                    // RSVP with note only on an invitation's page that opened.
                    () => { var e = needCalendar().eventBySubject(peek); if (needCalendar().formOpen && e && !e.is_organizer) needCalendar().pageFormForTest().openRsvpNoteForTest(); else console.warn("CALTEST rsvp-note skipped: no invitation", peek) },
                    () => { if (needCalendar().pageFormForTest().rsvpNoteOpen) cap("rsvp-note") },
                    () => { needCalendar().pageFormForTest().closeRsvpNoteForTest(); needCalendar().formOpen = false; needCalendar().newMeeting() }, () => cap("form"),
                    () => { needCalendar().formOpen = false; needCalendar().meetNowForTest.openFresh() }, () => cap("meetnow"),
                    () => { needCalendar().meetNowForTest.close(); needCalendar().joinIdForTest.openFresh() }, () => cap("joinid"),
                    () => { needCalendar().joinIdForTest.close(); Qt.quit() }
                ]
                if (step >= 1 && step - 1 < seq.length) seq[step - 1]()
            }
            step++
        }
    }
    ]
}
