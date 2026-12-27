// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A monthly or yearly series' day choices in the event form (TASK-1098,
// TASK-1096), through CalendarView's update: a series opened and saved with
// its repeat untouched sends no new rule, also one the form can't show
// ("the first weekday"); "On the last Thursday" picked on December 24 is a
// new rule from December 31, the Start date moved there; a yearly one is said
// in Teams' words; a new meeting offers no relative choice yet. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    SignalSpy {
        id: actions
        target: view
        signalName: "calendarAction"
    }

    TestCase {
        name: "CalendarRepeatChoices"
        when: windowShown

        // Teams' "fourth Thursday" series from Thursday December 24, 2026
        // (not the month's last), as Graph reads it.
        readonly property var fourthThursday: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["thursday"], index: "fourth" },
            range: { type: "noEnd", startDate: "2026-12-24" }
        })
        // A rule the form can't show: the first weekday of every month.
        readonly property var firstWeekday: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday", "tuesday", "wednesday", "thursday", "friday"], index: "first" },
            range: { type: "numbered", startDate: "2027-02-01", numberOfOccurrences: 6 }
        })
        // The fourth Thursday of December, every year.
        readonly property var fourthThursdayOfDecember: ({
            pattern: { type: "relativeYearly", interval: 1, daysOfWeek: ["thursday"], index: "fourth", month: 12 },
            range: { type: "noEnd", startDate: "2026-12-24" }
        })

        function find(item, test) {
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }
        // An object of the form's that isn't a child item (a Popup: Set
        // recurrence), by `test`.
        function popup(item, test) {
            const all = (item.data || [])
            for (let i = 0; i < all.length; i++) {
                if (test(all[i]))
                    return all[i]
                const found = all[i].data !== undefined ? popup(all[i], test) : null
                if (found)
                    return found
            }
            return null
        }
        // A day choice's radio in the time panel, by its words (offscreen,
        // the form itself isn't shown: the radios are there, not visible).
        function radio(form, words) {
            return find(form, it => it.text === words && it.on !== undefined && it.picked !== undefined)
        }

        function open(recurrence, startUtc) {
            const form = view.needForm()
            form.openEvent({
                id: "AAMkSeriesMaster=", subject: "Plan", event_type: "seriesMaster", is_organizer: true,
                start_utc: startUtc, end_utc: startUtc.replace(":00:00Z", ":30:00Z"), recurrence: recurrence
            }, true, "series")
            form.timeOpen = true
            return form
        }
        // The update a save sends. A new repeat asks first (Outlook's "Edit
        // series"), and its Save sends; anything else is sent at once.
        function save(form) {
            form.markDirty()
            actions.clear()
            form.primaryAction()
            if (actions.count === 0)
                form.sendNow()
            const sent = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "update")
                    sent.push(JSON.parse(actions.signalArguments[i][1]))
            compare(sent.length, 1, "one update")
            return sent[0].form
        }

        function cleanup() {
            const form = view.needForm()
            form.timeOpen = false
        }

        // A series whose rule wasn't read (a personal account's: its middle
        // tier's shape isn't the form's) says so, in the repeat box too, and
        // never "Does not repeat"; a save keeps its rule (TASK-1038 #1).
        function test_a_series_without_its_rule_says_so() {
            const form = open(null, "2026-12-24T19:00:00Z")
            compare(form.recurrence, null)
            const said = "Repeats by this series' own rule, which can't be shown here"
            compare(form.summary(form.recurrence), said)
            verify(find(form, it => it.text === said && it.font !== undefined) !== null, "in the repeat box")
            verify(find(form, it => it.text === "Does not repeat" && it.font !== undefined && it.visible) === null, "not Does not repeat")
            const sent = save(form)
            verify(!sent.recurrence_changed, "the rule kept")
            // A one-off event still doesn't repeat.
            const one = view.needForm()
            one.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                            start_utc: "2026-12-24T19:00:00Z", end_utc: "2026-12-24T19:30:00Z" }, true)
            compare(one.summary(one.recurrence), "Does not repeat")
        }

        function test_an_untouched_fourth_thursday_sends_no_new_rule() {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            compare(json(form.recurrence.choice), json({ by: "relative", place: 3 }), "read as the fourth Thursday")
            const fourth = radio(form, "On the fourth Thursday")
            verify(fourth, "the panel offers the fourth Thursday")
            verify(fourth.on, "and has it picked")
            verify(radio(form, "On day 24"), "by date")
            verify(radio(form, "On the last Thursday"), "and the last Thursday")
            compare(form.summary(form.recurrence).indexOf("fourth Thursday") >= 0, true, form.summary(form.recurrence))
            form.setSubject("Plan, moved")
            const f = save(form)
            compare(f.recurrenceChanged, false, "no new rule: the series' own stays")
            // A new count keeps the fourth Thursday: the rule as read goes,
            // with the count (TASK-1065), not the form's "day 24".
            const again = open(fourthThursday, "2026-12-24T18:00:00Z")
            const r = again.recurrence
            again.recurrence = again.repeatTo(r.unit, 2, r.days, r.start, r.end)
            compare(json(again.recurrence.choice), json({ by: "relative", place: 3 }), "still the fourth Thursday")
            const k = save(again)
            compare(k.recurrenceKept, true, "the rule as read")
            compare(k.recurrenceIntervalSet, true)
            compare(k.recurrence.pattern.relativeMonthly.interval, 2)
        }

        function test_an_unshowable_rule_stays_as_read() {
            const form = open(firstWeekday, "2027-02-01T18:00:00Z")
            compare(form.recurrence.choice, null, "no choice of the form's")
            const shown = ["On day 1", "On the first Monday"].map(w => radio(form, w))
            verify(shown.every(r => r && !r.on), "the choices are offered, none picked")
            form.setSubject("Plan, moved")
            compare(save(form).recurrenceChanged, false, "untouched: no new rule")
            // A new count: the rule as read, with the count (TASK-1065).
            const again = open(firstWeekday, "2027-02-01T18:00:00Z")
            const r = again.recurrence
            again.recurrence = again.repeatTo(r.unit, 2, r.days, r.start, r.end)
            const f = save(again)
            compare(f.recurrenceChanged, true)
            compare(f.recurrenceKept, true, "the first weekday kept")
            compare(f.recurrenceIntervalSet, true)
        }

        function test_last_on_a_fourth_week_day_is_a_new_rule_from_the_last() {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            form.pickChoice({ by: "relative", place: 4 })
            compare(form.startAt.getDate(), 31, "the Start date moved to the first last Thursday")
            compare(form.startAt.getMonth(), 11)
            compare(form.recurrence.start.getDate(), 31, "and the series with it")
            verify(radio(form, "On the last Thursday").on, "last picked")
            const f = save(form)
            compare(f.recurrenceChanged, true)
            compare(f.recurrenceKept, false, "a new rule, the form's")
            compare(f.recurrence.pattern.patternType, 4)
            compare(json(f.recurrence.pattern.relativeMonthly), json({ interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 4 }))
        }

        // A series read whose range starts before its first meeting (range
        // Wed Dec 23, the meeting Thu Dec 24, as Outlook keeps a series made
        // elsewhere): its day is the meeting's, Thursday, not the range's.
        // Untouched it sends nothing; "last" is the last Thursday.
        function test_a_range_before_the_first_meeting_keeps_the_meetings_day() {
            const early = { pattern: fourthThursday.pattern, range: { type: "noEnd", startDate: "2026-12-23" } }
            const form = open(early, "2026-12-24T18:00:00Z")
            compare(form.recurrence.start.getDate(), 23, "the range's own start, as read")
            verify(radio(form, "On the fourth Thursday") && radio(form, "On the fourth Thursday").on, "the fourth Thursday, picked")
            verify(radio(form, "On day 24"), "by the meeting's date")
            verify(!radio(form, "On the fourth Wednesday"), "not the range start's weekday")
            compare(json(form.recurrence.relativeMonthly), json({ interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 }), "the rule as the form reads it")
            compare(form.summary(form.recurrence).indexOf("Wednesday"), -1, form.summary(form.recurrence))
            form.setSubject("Plan, moved")
            compare(save(form).recurrenceChanged, false, "untouched: no new rule")
            // (From a range in another week, Fri Dec 18, the third: the
            // choices are still Thursday the 24th's, "last" among them.)
            const third = open({ pattern: fourthThursday.pattern, range: { type: "noEnd", startDate: "2026-12-18" } }, "2026-12-24T18:00:00Z")
            verify(radio(third, "On the last Thursday"), "the meeting's choices, last among them")
            verify(!radio(third, "On the third Thursday"), "not the range's place")
            // A new interval keeps the meeting's day, and Custom opens Set
            // recurrence on it.
            const every2 = open(early, "2026-12-24T18:00:00Z")
            const r = every2.recurrence
            every2.recurrence = every2.repeatTo(r.unit, 2, r.days, r.start, r.end)
            compare(json(every2.recurrence.relativeMonthly), json({ interval: 2, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 }), "every 2 months, still Thursday")
            compare(every2.summary(every2.recurrence).indexOf("Wednesday"), -1, every2.summary(every2.recurrence))
            every2.pickRepeat(6)
            const dialog = popup(every2, it => it.openWith !== undefined && it.draft !== undefined)
            compare(dialog.draft.day.getDate(), 24, "Set recurrence on the meeting's day")
            verify(every2.choiceRows(dialog.draft, "dialog").some(row => row.text === "On the fourth Thursday" && row.on), "its fourth Thursday")
            dialog.close()
            const again = open(early, "2026-12-24T18:00:00Z")
            again.pickChoice({ by: "relative", place: 4 })
            compare(again.startAt.getDate(), 31, "the first last Thursday")
            const f = save(again)
            compare(f.recurrenceChanged, true)
            compare(json(f.recurrence.pattern.relativeMonthly), json({ interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 4 }), "the last Thursday")
        }

        // The meeting moved onto its range's own start (Wed Dec 23): the
        // series' day is the new one, its choice follows (the fourth
        // Wednesday), as for any moved Start date.
        function test_a_meeting_moved_to_its_ranges_start_takes_that_day() {
            const early = { pattern: fourthThursday.pattern, range: { type: "noEnd", startDate: "2026-12-23" } }
            const form = open(early, "2026-12-24T18:00:00Z")
            const n = new Date(form.startAt)
            n.setDate(23)
            form.setStart(n)
            compare(form.recurrence.day.getDate(), 23, "the series' day")
            compare(json(form.recurrence.relativeMonthly), json({ interval: 1, dayOfTheWeek: 3, dayOfTheWeekIndex: 3 }), "the fourth Wednesday")
            verify(radio(form, "On the fourth Wednesday") && radio(form, "On the fourth Wednesday").on, "picked")
            // Its range's start and its choice's place are as read, but not
            // its weekday: the update sends the fourth Wednesday.
            const f = save(form)
            compare(f.recurrenceChanged, true, "a new rule: the fourth Wednesday")
            compare(json(f.recurrence.pattern.relativeMonthly), json({ interval: 1, dayOfTheWeek: 3, dayOfTheWeekIndex: 3 }))
        }

        // A series kept with a new start (TASK-1098): the place goes out as
        // the form works it out and its radio shows it, in the form's own
        // pattern, which the save sends as named (Rust's kept paths take
        // it, never recompute it). cal59: the fourth Thursday series moved
        // to Dec 31 (a fifth week) is the last Thursday, to Jan 28, 2027
        // (the fourth and last) the fourth, as Teams' panel. Codex's case:
        // a last Thursday series read from Wed Jan 27, the meeting Thu Jan
        // 28, Monthly picked again: still the last.
        function test_a_new_start_sends_the_place_the_form_shows_data() {
            const lastFrom27 = { pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["thursday"], index: "last" },
                                 range: { type: "noEnd", startDate: "2027-01-27" } }
            return [
                { tag: "cal59: moved to Dec 31", rule: fourthThursday, start: "2026-12-24T18:00:00Z", to: [2026, 11, 31], radio: "On the last Thursday", place: 4, day: "2026-12-31" },
                { tag: "moved to Jan 28", rule: fourthThursday, start: "2026-12-24T18:00:00Z", to: [2027, 0, 28], radio: "On the fourth Thursday", place: 3, day: "2027-01-28" },
                { tag: "Codex: Monthly picked on a last Thursday's 28th", rule: lastFrom27, start: "2027-01-28T18:00:00Z", radio: "On the last Thursday", place: 4, day: "2027-01-28" },
            ]
        }
        function test_a_new_start_sends_the_place_the_form_shows(data) {
            const form = open(data.rule, data.start)
            if (data.to) {
                const on = new Date(form.startAt)
                on.setFullYear(data.to[0], data.to[1], data.to[2])
                form.setStart(on)
            } else {
                form.pickRepeat(4)
                form.saveDialogRepeat()
            }
            verify(radio(form, data.radio) && radio(form, data.radio).on, data.radio)
            const f = save(form)
            compare(f.recurrenceChanged, true)
            compare(f.recurrenceKept, true, "the rule as read")
            compare(f.recurrenceStartSet, true, "a new start")
            compare(f.recurrence.pattern.patternType, 4)
            compare(json(f.recurrence.pattern.relativeMonthly), json({ interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: data.place }), "the place the radio shows")
            compare(String(f.recurrence.range.startDate).slice(0, 10), data.day)
        }

        // Set recurrence: "On the last Thursday" on a series from Dec 24
        // that ends before Dec 31 moves its first day there, and the end
        // with it, as a moved Start date moves it: the repeat can be saved,
        // never ending before it starts.
        function test_last_in_set_recurrence_moves_an_end_before_it() {
            const ends = { pattern: fourthThursday.pattern, range: { type: "endDate", startDate: "2026-12-24", endDate: "2026-12-28" } }
            const form = open(ends, "2026-12-24T18:00:00Z")
            form.pickRepeat(6)
            const dialog = popup(form, it => it.openWith !== undefined && it.draft !== undefined)
            verify(dialog, "Set recurrence")
            compare(dialog.unit, "month", "with the series")
            compare(dialog.end.getDate(), 28, "and its end")
            form.choicePicked({ c: { by: "relative", place: 4 }, where: "dialog" })
            compare(dialog.start.getDate(), 31, "its first day: the last Thursday")
            verify(dialog.end && dialog.end.getTime() >= dialog.start.getTime(), "its end not before it: " + dialog.end)
            form.saveDialogRepeat()
            const r = form.recurrence
            verify(r.end.getTime() >= r.start.getTime(), "the repeat as saved ends after it starts")
            const f = save(form)
            compare(f.recurrenceChanged, true)
            verify(f.recurrence.range.endDate >= f.recurrence.range.startDate, json(f.recurrence.range))
        }

        // Set recurrence: "On the last Thursday" moves the series' day to
        // Dec 31, then "On day 31" (the dialog's choices are now the 31st's):
        // Save moves the Start date to the day the dialog showed, whatever
        // was picked last. The time panel does the same at its own picks.
        function test_a_date_choice_after_last_in_set_recurrence_keeps_the_day_it_showed() {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            form.pickRepeat(6)
            const dialog = popup(form, it => it.openWith !== undefined && it.draft !== undefined)
            form.choicePicked({ c: { by: "relative", place: 4 }, where: "dialog" })
            compare(dialog.day.getDate(), 31, "the last Thursday")
            verify(form.choiceRows(dialog.draft, "dialog").some(row => row.text === "On day 31"), "the dialog offers day 31")
            form.choicePicked({ c: { by: "date" }, where: "dialog" })
            form.saveDialogRepeat()
            compare(form.startAt.getDate(), 31, "the Start date: the day the dialog showed")
            compare(form.recurrence.start.getDate(), 31, "the series from it")
            compare(json(form.recurrence.monthly), json({ interval: 1, dayOfMonth: 31 }), "on day 31")
            verify(radio(form, "On day 31") && radio(form, "On day 31").on, "the panel says so")
            const f = save(form)
            compare(f.recurrenceChanged, true)
            compare(json(f.recurrence.pattern.monthly), json({ interval: 1, dayOfMonth: 31 }))
            // The time panel: "last", then "On day 31", keeps the 31st.
            const panel = open(fourthThursday, "2026-12-24T18:00:00Z")
            panel.pickChoice({ by: "relative", place: 4 })
            panel.pickChoice({ by: "date" })
            compare(panel.startAt.getDate(), 31, "the panel's Start date")
            compare(json(panel.recurrence.monthly), json({ interval: 1, dayOfMonth: 31 }))
            compare(save(panel).recurrenceChanged, true)
        }

        // A series read from the server whose repeat the form rebuilds
        // without a change (a new time and title; the Start date moved a
        // week and back; Set recurrence saved untouched) still sends no new
        // rule: the key (the rule as sent) is built the same way each time.
        function test_a_series_rebuilt_unchanged_sends_no_new_rule_data() {
            const range = { type: "noEnd", startDate: "2026-12-24" }
            return [
                { tag: "weekly on two days", start: "2026-12-24T18:00:00Z",
                  rule: { pattern: { type: "weekly", interval: 1, daysOfWeek: ["monday", "thursday"], firstDayOfWeek: "sunday" }, range: range } },
                { tag: "monthly by date", start: "2026-12-24T18:00:00Z",
                  rule: { pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 24 }, range: range } },
                { tag: "relative monthly", start: "2026-12-24T18:00:00Z", rule: fourthThursday },
                { tag: "yearly", start: "2026-12-24T18:00:00Z",
                  rule: { pattern: { type: "absoluteYearly", interval: 1, dayOfMonth: 24, month: 12 }, range: range } },
                { tag: "a rule the form can't show", start: "2027-02-01T18:00:00Z", rule: firstWeekday },
            ]
        }
        function test_a_series_rebuilt_unchanged_sends_no_new_rule(data) {
            // A new time and title.
            const timed = open(data.rule, data.start)
            const later = new Date(timed.startAt)
            later.setHours(later.getHours() + 1)
            timed.setStart(later)
            timed.setSubject("Plan, moved")
            compare(timed.recurrenceKey(timed.recurrence), timed.recurrenceAtLoad, "a new time")
            compare(save(timed).recurrenceChanged, false, "a new time: no new rule")
            // The Start date a week on and back.
            const moved = open(data.rule, data.start)
            const was = new Date(moved.startAt), on = new Date(moved.startAt)
            on.setDate(on.getDate() + 7)
            moved.setStart(on)
            moved.setStart(was)
            compare(moved.recurrenceKey(moved.recurrence), moved.recurrenceAtLoad, "moved and back")
            compare(save(moved).recurrenceChanged, false, "moved and back: no new rule")
            // Set recurrence opened on it and saved untouched.
            const custom = open(data.rule, data.start)
            custom.pickRepeat(6)
            custom.saveDialogRepeat()
            compare(custom.recurrenceKey(custom.recurrence), custom.recurrenceAtLoad, "Set recurrence saved")
            compare(save(custom).recurrenceChanged, false, "Set recurrence saved: no new rule")
        }

        // Every unit and day choice on the fourth-Thursday series of Dec 24
        // (and "last", which moves it to Dec 31): the words shown (the
        // summary, the picked radio, Outlook's time line in the words tl1
        // read for Teams' form, TASK-1159), the key, the rule
        // saved and the suggestions' pattern all name the same day, as all
        // read the one rule (RepeatChoices.rule).
        function test_the_words_key_save_and_suggestions_name_one_rule_data() {
            return [
                { tag: "daily", unit: "day", saved: { patternType: 1, daily: { interval: 1 } },
                  asked: { type: "daily", interval: 1, firstDayofWeek: "Sunday" }, said: "", line: "Occurs every day" },
                { tag: "weekly", unit: "week", saved: { patternType: 2, weekly: { interval: 1, daysOfTheWeek: [4] } },
                  asked: { type: "weekly", interval: 1, firstDayofWeek: "Sunday", daysOfWeek: [4] }, said: "", line: "Occurs every Thursday" },
                { tag: "monthly by date", unit: "month", choice: { by: "date" }, radio: "On day 24",
                  saved: { patternType: 3, monthly: { interval: 1, dayOfMonth: 24 } },
                  asked: { type: "absoluteMonthly", interval: 1, firstDayofWeek: "Sunday", dayOfMonth: 24 }, said: "on day 24", line: "Occurs on day 24 of every month" },
                { tag: "the fourth Thursday", unit: "month", choice: { by: "relative", place: 3 }, radio: "On the fourth Thursday", same: true,
                  saved: { patternType: 4, relativeMonthly: { interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 } },
                  asked: { type: "relativeMonthly", interval: 1, firstDayofWeek: "Sunday", daysOfWeek: [4], index: 3 }, said: "fourth Thursday", line: "Occurs every fourth Thursday" },
                { tag: "the last Thursday", unit: "month", choice: { by: "relative", place: 4 }, radio: "On the last Thursday", day: 31,
                  saved: { patternType: 4, relativeMonthly: { interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 4 } },
                  asked: { type: "relativeMonthly", interval: 1, firstDayofWeek: "Sunday", daysOfWeek: [4], index: 4 }, said: "last Thursday", line: "Occurs every last Thursday" },
                { tag: "yearly by date", unit: "year", choice: { by: "date" }, radio: "On December 24",
                  saved: { patternType: 5, yearly: { interval: 1, month: 12, dayOfMonth: 24 } },
                  asked: { type: "absoluteYearly", interval: 1, firstDayofWeek: "Sunday", dayOfMonth: 24, month: 12 }, said: "on day 24 of December", line: "Occurs every December 24" },
                { tag: "yearly on the fourth Thursday", unit: "year", choice: { by: "relative", place: 3 }, radio: "On the fourth Thursday of December",
                  saved: { patternType: 6, relativeYearly: { interval: 1, month: 12, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 } },
                  asked: { type: "relativeYearly", interval: 1, firstDayofWeek: "Sunday", daysOfWeek: [4], index: 3, month: 12 }, said: "fourth Thursday of December", line: "Occurs every year on the fourth Thursday of December" },
            ]
        }
        function test_the_words_key_save_and_suggestions_name_one_rule(data) {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            const atLoad = form.recurrenceAtLoad
            const r = form.recurrence
            if (data.unit !== r.unit)
                form.recurrence = form.repeatTo(data.unit, 1, [4], r.start, r.end)
            if (data.choice)
                form.pickChoice(data.choice)
            const now = form.recurrence
            compare(now.day.getDate(), data.day || 24, "the series' day")
            // Shown.
            if (data.said)
                verify(form.summary(now).indexOf(data.said) >= 0, form.summary(now))
            if (data.radio)
                verify(radio(form, data.radio) && radio(form, data.radio).on, "picked: " + data.radio)
            verify(form.outlookEdit, "Outlook's page")
            verify(form.timeLine().indexOf(data.line) === 0, form.timeLine())
            // The key: unchanged only for the rule as read.
            compare(form.recurrenceKey(now) === atLoad, !!data.same, "the key")
            // Asked and saved.
            compare(json(form.suggestionRecurrence(now).pattern), json(data.asked), "the suggestions' pattern")
            const f = save(form)
            compare(f.recurrenceChanged, !data.same)
            if (!data.same) {
                const p = f.recurrence.pattern
                const got = { patternType: p.patternType }
                for (const k of ["daily", "weekly", "monthly", "yearly", "relativeMonthly", "relativeYearly"]) if (p[k]) got[k] = p[k]
                compare(json(got), json(data.saved), "the rule saved")
            }
        }

        // Set recurrence, Month, then Week, then Month again: the radios show
        // "On day 24" (a new unit starts by date), and Save saves that, not
        // the series' old fourth Thursday.
        function test_set_recurrence_saves_the_choice_its_radios_show() {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            form.pickRepeat(6)
            const dialog = popup(form, it => it.openWith !== undefined && it.draft !== undefined)
            compare(dialog.unit, "month")
            const units = popup(dialog.contentItem, it => it.items !== undefined && it.items.length === 4 && it.items[0].label === "Day" && it.picked !== undefined)
            verify(units, "the unit list")
            units.picked(1)
            compare(dialog.unit, "week")
            units.picked(2)
            compare(dialog.unit, "month")
            const rows = form.choiceRows(dialog.draft, "dialog")
            verify(rows.some(row => row.text === "On day 24" && row.on), "the dialog shows day 24")
            form.saveDialogRepeat()
            compare(json(form.recurrence.choice), json({ by: "date" }), "saved by date")
            compare(json(form.recurrence.monthly), json({ interval: 1, dayOfMonth: 24 }))
            verify(radio(form, "On day 24") && radio(form, "On day 24").on, "the panel shows it")
            const f = save(form)
            compare(f.recurrenceChanged, true)
            compare(json(f.recurrence.pattern.monthly), json({ interval: 1, dayOfMonth: 24 }), "day 24 sent")
        }

        // Every kind of month's and year's series read (by date, relative;
        // every 1 and 2), on a day its rule names and on one it was clamped
        // to (day 31 read from April 30, February 29 from February 28), and
        // what is done to it: untouched, a new count, another day choice
        // picked, the Start date a week on, a new unit. For each: whether a
        // new repeat is sent, the series' own (kept, with its marks) or the
        // form's rule, and the radio picked. (A relative rule's occurrence is
        // always on its place: no clamped rows. A year's count is offered
        // only on a series read every few years: none from 1. Rust's
        // calendar_kept_rule_tests a_series_as_the_form_sends_it_goes_or_is_refused
        // holds what Outlook is sent for the same rows.)
        function test_a_month_or_year_series_and_what_is_done_to_it_data() {
            const read = {
                absM: (n, clamped) => clamped ? { pattern: { type: "absoluteMonthly", interval: n, dayOfMonth: 31 }, range: { type: "noEnd", startDate: "2027-01-31" }, at: "2027-04-30T17:00:00Z" }
                                              : { pattern: { type: "absoluteMonthly", interval: n, dayOfMonth: 24 }, range: { type: "noEnd", startDate: "2026-12-24" }, at: "2026-12-24T18:00:00Z" },
                relM: n => ({ pattern: { type: "relativeMonthly", interval: n, daysOfWeek: ["thursday"], index: "fourth" }, range: { type: "noEnd", startDate: "2026-12-24" }, at: "2026-12-24T18:00:00Z" }),
                absY: (n, clamped) => clamped ? { pattern: { type: "absoluteYearly", interval: n, dayOfMonth: 29, month: 2 }, range: { type: "noEnd", startDate: "2024-02-29" }, at: "2027-02-28T18:00:00Z" }
                                              : { pattern: { type: "absoluteYearly", interval: n, dayOfMonth: 24, month: 12 }, range: { type: "noEnd", startDate: "2026-12-24" }, at: "2026-12-24T18:00:00Z" },
                relY: n => ({ pattern: { type: "relativeYearly", interval: n, daysOfWeek: ["thursday"], index: "fourth", month: 12 }, range: { type: "noEnd", startDate: "2026-12-24" }, at: "2026-12-24T18:00:00Z" }),
            }
            const M = (n, d) => ({ patternType: 3, monthly: { interval: n, dayOfMonth: d } })
            const RM = (n, w, p) => ({ patternType: 4, relativeMonthly: { interval: n, dayOfTheWeek: w, dayOfTheWeekIndex: p } })
            const Y = (n, m, d) => ({ patternType: 5, yearly: { interval: n, month: m, dayOfMonth: d } })
            const RY = (n, m, w, p) => ({ patternType: 6, relativeYearly: { interval: n, month: m, dayOfTheWeek: w, dayOfTheWeekIndex: p } })
            const rows = []
            // [kind, clamped, n, the radio as read, then per action: [radio after, sent rule, marks]]
            // marks: "" = nothing sent; "kept" = the series' own (with i:
            // count, s: start); "new" = the form's rule.
            const add = (kind, clamped, n, asRead, acts) => {
                for (const act in acts) {
                    const [radioAfter, sent, marks] = acts[act]
                    rows.push({ tag: kind + (clamped ? " clamped" : "") + " every " + n + ": " + act, rule: read[kind](n, clamped), act: act,
                                radioRead: asRead, radio: radioAfter, sent: sent, marks: marks })
                }
            }
            for (const n of [1, 2]) {
                const m = n === 1 ? 2 : 1
                add("absM", false, n, "On day 24", {
                    untouched: ["On day 24", null, ""], count: ["On day 24", M(m, 24), "kept i"],
                    choice: ["On the fourth Thursday", RM(n, 4, 3), "new"], start: ["On day 31", M(n, 31), "kept s"],
                    unit: ["On December 24", Y(1, 12, 24), "new"] })
                add("absM", true, n, "", {
                    untouched: ["", null, ""], count: ["", M(m, 30), "kept i"],
                    choice: ["On day 30", M(n, 30), "new"], start: ["", M(n, 7), "kept"],
                    unit: ["On April 30", Y(1, 4, 30), "new"] })
                add("relM", false, n, "On the fourth Thursday", {
                    untouched: ["On the fourth Thursday", null, ""], count: ["On the fourth Thursday", RM(m, 4, 3), "kept i"],
                    choice: ["On day 24", M(n, 24), "new"], start: ["On the last Thursday", RM(n, 4, 4), "kept s"],
                    unit: ["On December 24", Y(1, 12, 24), "new"] })
                const yearly = {
                    absY: [false, "On December 24", "On the fourth Thursday of December", RY(n, 12, 4, 3), "On December 31", Y(n, 12, 31), "On day 24", M(n, 24)],
                    relY: [false, "On the fourth Thursday of December", "On December 24", Y(n, 12, 24), "On the last Thursday of December", RY(n, 12, 4, 4), "On day 24", M(n, 24)],
                }
                for (const kind in yearly) {
                    const [cl, asRead, other, otherRule, moved, movedRule, monthly, monthlyRule] = yearly[kind]
                    const acts = { untouched: [asRead, null, ""], choice: [other, otherRule, "new"], start: [moved, movedRule, "kept s"], unit: [monthly, monthlyRule, "new"] }
                    if (n === 2) acts.count = [asRead, kind === "absY" ? Y(1, 12, 24) : RY(1, 12, 4, 3), "kept i"]
                    add(kind, cl, n, asRead, acts)
                }
                const clampedY = { untouched: ["", null, ""], choice: ["On February 28", Y(n, 2, 28), "new"], start: ["", Y(n, 3, 7), "kept"], unit: ["On day 28", M(n, 28), "new"] }
                if (n === 2) clampedY.count = ["", Y(1, 2, 28), "kept i"]
                add("absY", true, n, "", clampedY)
            }
            return rows
        }
        function test_a_month_or_year_series_and_what_is_done_to_it(data) {
            const form = open(data.rule, data.rule.at)
            const on = w => { const r = form.choiceRows(form.recurrence, "panel").filter(row => row.on); return r.length ? r[0].text : "" }
            compare(on(), data.radioRead, "the radio as read")
            const r = form.recurrence
            if (data.rule.pattern.dayOfMonth)
                compare(form.suggestionRecurrence(r).pattern.dayOfMonth, data.rule.pattern.dayOfMonth, "the suggestions ask for the rule as read")
            if (data.act === "untouched") form.setSubject("Plan, moved")
            if (data.act === "count") form.recurrence = form.repeatTo(r.unit, r.interval === 1 ? 2 : 1, r.days, r.start, r.end)
            if (data.act === "choice") form.pickChoice(form.choiceRows(r, "panel").filter(row => !row.on)[0].c)
            if (data.act === "start") { const d = new Date(form.startAt); d.setDate(d.getDate() + 7); form.setStart(d) }
            if (data.act === "unit") form.recurrence = form.repeatTo(r.unit === "year" ? "month" : "year", r.unit === "year" ? r.interval : 1, r.days, r.start, r.end)
            compare(on(), data.radio, "the radio after")
            if (data.radio) verify(radio(form, data.radio) && radio(form, data.radio).on, "shown picked: " + data.radio)
            const f = save(form)
            compare(f.recurrenceChanged, data.marks !== "", "a new repeat sent")
            if (data.marks === "") return
            compare(f.recurrenceKept, data.marks.startsWith("kept"), "the series' own rule")
            compare(f.recurrenceIntervalSet, data.marks.indexOf(" i") > 0, "a new count")
            compare(f.recurrenceStartSet, data.marks.indexOf(" s") > 0, "a new start's day")
            const p = f.recurrence.pattern, got = { patternType: p.patternType }
            for (const k of ["monthly", "relativeMonthly", "yearly", "relativeYearly"]) if (p[k]) got[k] = p[k]
            compare(json(got), json(data.sent), "the form's rule")
        }

        function test_a_yearly_series_has_no_count_and_stays_untouched() {
            const form = open(fourthThursdayOfDecember, "2026-12-24T18:00:00Z")
            compare(json(form.recurrence.choice), json({ by: "relative", place: 3 }))
            verify(radio(form, "On the fourth Thursday of December").on, "the fourth Thursday of December")
            verify(radio(form, "On December 24"), "by date")
            compare(form.summary(form.recurrence).indexOf("Occurs every year on the fourth Thursday of December"), 0, form.summary(form.recurrence))
            form.setSubject("Plan, moved")
            compare(save(form).recurrenceChanged, false)
        }

        // The number of "Repeat every" in the time panel (Teams names it
        // Interval), and the one in Set recurrence.
        function panelNumber(form) {
            const box = find(form, it => it.Accessible.name === "Interval" && it.activeFocusOnTab)
            verify(box, "the time panel's number")
            return box
        }
        function dialogOf(form) {
            const dialog = popup(form, it => it.openWith !== undefined && it.draft !== undefined)
            verify(dialog, "Set recurrence")
            return dialog
        }
        function dialogNumber(dialog) {
            const field = find(dialog.contentItem, it => it.Accessible.name === "Repeat every" && it.validator)
            verify(field, "Set recurrence's number")
            return field
        }

        // TASK-1096: with year, Teams' form has no number. A series read
        // every year shows none, in the time panel and in Set recurrence; one
        // read every 2 years shows its own in both, says so and keeps it.
        function test_the_number_shows_with_year_only_when_the_series_has_one_data() {
            const rule = n => ({ pattern: { type: "absoluteYearly", interval: n, dayOfMonth: 24, month: 12 },
                                 range: { type: "noEnd", startDate: "2026-12-24" } })
            return [
                { tag: "every year", rule: rule(1), count: 1, shown: false, said: "Occurs every year on day 24 of December" },
                { tag: "every 2 years", rule: rule(2), count: 2, shown: true, said: "Occurs every 2 years on day 24 of December" },
                { tag: "every month", rule: { pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 24 }, range: rule(1).range },
                  count: 1, shown: true, said: "" },
            ]
        }
        function test_the_number_shows_with_year_only_when_the_series_has_one(data) {
            view.formOpen = true
            const form = open(data.rule, "2026-12-24T18:00:00Z")
            compare(form.recurrence.interval, data.count, "as read")
            const number = panelNumber(form)
            // (Its row is shown: only the number's own rule hides it.)
            tryVerify(() => number.parent.visible, 1000, "the panel's repeat row")
            compare(number.visible, data.shown, "the panel's number")
            if (data.said)
                compare(form.summary(form.recurrence).indexOf(data.said), 0, form.summary(form.recurrence))
            // Set recurrence opened on it, and saved untouched.
            form.pickRepeat(6)
            const dialog = dialogOf(form), field = dialogNumber(dialog)
            tryVerify(() => dialog.opened, 1000, "Set recurrence is open")
            compare(field.visible, data.shown, "the dialog's number")
            if (data.shown)
                compare(field.text, String(data.count))
            form.saveDialogRepeat()
            dialog.close()
            compare(form.recurrence.interval, data.count, "kept")
            form.setSubject("Plan, moved")
            compare(save(form).recurrenceChanged, false, "no new rule")
            view.formOpen = false
        }

        // Picking year where a number is set (every 3 months) makes it every
        // year, in the panel and in Set recurrence: the number goes, and 1
        // is what is saved.
        function test_picking_year_sets_the_number_to_one() {
            const every3 = { pattern: { type: "absoluteMonthly", interval: 3, dayOfMonth: 24 }, range: { type: "noEnd", startDate: "2026-12-24" } }
            view.formOpen = true
            const form = open(every3, "2026-12-24T18:00:00Z")
            const number = panelNumber(form)
            tryVerify(() => number.visible, 1000, "every 3 months shows its number")
            form.pickUnit("year")
            compare(form.recurrence.unit, "year")
            compare(form.recurrence.interval, 1, "the panel's pick")
            verify(!number.visible, "no number with year")
            compare(json(save(form).recurrence.pattern.yearly), json({ interval: 1, month: 12, dayOfMonth: 24 }), "every year is saved")

            // A team's or a personal account's form (no default ends) takes
            // the new unit through repeatTo.
            const other = open(every3, "2026-12-24T18:00:00Z"), r = other.recurrence
            compare(other.repeatTo("year", r.interval, r.days, r.start, r.end).interval, 1, "without default ends")

            const again = open(every3, "2026-12-24T18:00:00Z")
            again.pickRepeat(6)
            const dialog = dialogOf(again), field = dialogNumber(dialog)
            tryVerify(() => field.visible, 1000, "the dialog's number")
            compare(field.text, "3")
            const units = popup(dialog.contentItem, it => it.items !== undefined && it.items.length === 4 && it.items[3].label === "Year" && it.picked !== undefined)
            verify(units, "the unit list")
            units.picked(3)
            compare(dialog.unit, "year")
            compare(dialog.interval, 1, "the dialog's pick")
            verify(!field.visible, "no number with year")
            again.saveDialogRepeat()
            dialog.close()
            compare(json(save(again).recurrence.pattern.yearly), json({ interval: 1, month: 12, dayOfMonth: 24 }), "every year is saved")
            view.formOpen = false
        }

        // By keyboard the choices are one group, as a radio group is: the
        // picked one is its Tab stop, Down goes to the next, Space picks it
        // and the focus stays on it, though the pick makes the rows anew
        // ("last" from Dec 24 starts Dec 31, where "fourth" isn't offered).
        function test_the_choices_are_one_keyboard_group_that_keeps_the_focus() {
            view.formOpen = true
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            const fourth = radio(form, "On the fourth Thursday")
            verify(fourth && fourth.visible, "shown")
            // (The time panel's list; Set recurrence has its own.)
            const list = fourth.parent
            compare(fourth.activeFocusOnTab, false, "not a Tab stop of its own")
            compare(list.activeFocusOnTab, true, "the group is")
            // (Once the form has put the focus on its title, as it opens.)
            wait(0)
            fourth.forceActiveFocus()
            verify(fourth.activeFocus)
            keyClick(Qt.Key_Down)
            const last = radio(list, "On the last Thursday")
            verify(last.activeFocus, "Down: the last Thursday")
            verify(!last.on, "not picked yet")
            keyClick(Qt.Key_Space)
            tryVerify(() => { const r = radio(list, "On the last Thursday"); return r && r.on && r.activeFocus }, 1000, "the focus is on the picked one")
            compare(form.startAt.getDate(), 31, "the series' first day")
            verify(!radio(list, "On the fourth Thursday"), "fourth no longer offered")
            view.formOpen = false
        }

        // The focused item's name, or its nearest named parent's.
        function focusedName() {
            for (let p = view.Window.activeFocusItem; p; p = p.parent)
                if (p.Accessible && String(p.Accessible.name))
                    return String(p.Accessible.name)
            return "(none)"
        }

        // Set recurrence, by Tab from its unit list: the day choices are one
        // stop, on the picked one; the next Tab goes on to End date, and
        // Shift+Tab goes the same way back (TASK-1291).
        function test_set_recurrence_day_choices_are_one_tab_stop_data() {
            return [
                { tag: "month", series: fourthThursday, picked: "On the fourth Thursday" },
                { tag: "month, by date", series: { pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 24 }, range: fourthThursday.range }, picked: "On day 24" },
                { tag: "year", series: fourthThursdayOfDecember, picked: "On the fourth Thursday of December" }
            ]
        }
        function test_set_recurrence_day_choices_are_one_tab_stop(data) {
            view.formOpen = true
            const form = open(data.series, "2026-12-24T18:00:00Z")
            // (Once the form has put the focus on its title, as it opens.)
            wait(0)
            form.pickRepeat(6)
            const dialog = popup(form, it => it.openWith !== undefined && it.draft !== undefined)
            tryVerify(() => dialog.opened, 2000, "Set recurrence is open")
            const unit = find(dialog.contentItem, it => it.Accessible && String(it.Accessible.name) === "Repeat unit")
            unit.forceActiveFocus(Qt.TabFocusReason)
            compare(focusedName(), "Repeat unit")
            const there = []
            for (let i = 0; i < 2; i++) {
                keyClick(Qt.Key_Tab)
                there.push(focusedName())
            }
            compare(json(there), json([data.picked, "End date"]), "Tab from the unit list")
            const back = []
            for (let i = 0; i < 2; i++) {
                keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                back.push(focusedName())
            }
            compare(json(back), json([data.picked, "Repeat unit"]), "Shift+Tab from End date")
            dialog.close()
            view.formOpen = false
        }

        function test_a_new_meeting_offers_no_relative_choice() {
            const form = view.needForm()
            form.openNew(new Date(2026, 11, 24, 10, 0), [], null)
            compare(form.relativeOffered, false, "off until measured")
            form.recurrence = form.makeRecurrence("month", 1, [4], new Date(2026, 11, 24), null)
            compare(form.recurrence.patternType, 3, "by date")
            compare(json(form.recurrence.monthly), json({ interval: 1, dayOfMonth: 24 }))
        }

        function json(x) { return JSON.stringify(x) }
    }
}
