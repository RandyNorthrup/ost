// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// CalendarView's part of the event form's words for a series' kept repeat
// (TASK-1065): it asks its keptRepeatSource (Main's calendarBackend) with
// the rule as read, what changed, the rule a save sends (as onSubmit sends
// it: Graph's pattern and range, the range from the series' start day) and
// the start; without a source the form keeps its own words. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    // The calendar backend's part: what it was asked.
    QtObject {
        id: backend
        readonly property var log: ({ args: "", ruleArgs: "" })
        function keptRepeatText(argsJson) {
            log.args = argsJson
            return "Occurs on the second Monday of every month"
        }
        // (Rust's kept_series_rule: here the rule as read, with the `last`
        // a test gives it.)
        property string last: ""
        // A new count (the first mark) is the form's, as Rust's kept_ews
        // takes it.
        function keptSeriesRule(argsJson) {
            log.ruleArgs = argsJson
            const a = JSON.parse(argsJson), rule = a.read
            if (a.marks[0]) for (const k in a.recurrence.pattern) if (a.recurrence.pattern[k] && a.recurrence.pattern[k].interval) rule.pattern.interval = a.recurrence.pattern[k].interval
            if (last) rule.last = last
            return JSON.stringify(rule)
        }
    }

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
        name: "CalendarKeptWords"
        when: windowShown

        function find(item, test, seen) {
            seen = seen || []
            if (!item || seen.indexOf(item) >= 0)
                return null
            seen.push(item)
            if (test(item))
                return item
            const kids = item.data || item.children || []
            for (let i = 0; i < kids.length; i++) {
                const found = find(kids[i], test, seen)
                if (found)
                    return found
            }
            return item.contentItem ? find(item.contentItem, test, seen) : null
        }

        readonly property var graph: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday"], index: "second" },
            range: { type: "numbered", startDate: "2027-01-11", numberOfOccurrences: 12 }
        })

        function test_the_backend_is_asked_with_the_rule_a_save_sends() {
            view.keptRepeatSource = backend
            const start = new Date(2027, 0, 11, 9, 0)
            const sent = { patternType: 3, monthly: { interval: 2, dayOfMonth: 11 }, range: { startDate: start, endDate: null } }
            compare(view.keptRepeatText({ read: graph, marks: [true, false, false] }, sent, start),
                    "Occurs on the second Monday of every month")
            const a = JSON.parse(backend.log.args)
            compare(a.read, graph)
            compare(a.marks, [true, false, false])
            compare(a.recurrence, view.sentRecurrence(sent, start), "as onSubmit sends it")
            compare(a.recurrence.pattern.monthly.interval, 2)
            compare(a.recurrence.range.startDate, view.isoLocal(new Date(2027, 0, 11)))
            compare(a.start, start.toISOString())
        }

        function test_the_form_is_given_the_view_as_its_source() {
            view.keptRepeatSource = backend
            backend.log.args = ""
            const form = view.needForm()
            verify(form, "the form")
            compare(form.keptRepeatSource, view)
            // The form's repeat box, a series' rule as read: the backend's words.
            form.startAt = new Date(2027, 0, 11, 9, 0)
            form.recurrence = form.fromGraph(graph, form.startAt)
            compare(form.summary(form.recurrence), "Occurs on the second Monday of every month")
            compare(JSON.parse(backend.log.args).read, graph)
            compare(JSON.parse(backend.log.args).middle_tier, false, "your own event: Outlook's path")
        }

        // One path for the save and its words (TASK-1038), savePath: no
        // channel, Outlook's (the update without an iCalUId, Outlook's kept
        // words); a channel meeting with its iCalUId, the middle tier's (the
        // update with it, the middle tier's words); a channel meeting without
        // one, the form's own rule (update_meeting): no kept words asked.
        function test_the_save_path_decides_the_update_and_its_words() {
            view.keptRepeatSource = backend
            const team = { teamId: "19:team", teamName: "Team", channelId: "19:general", channelName: "General" }
            const rows = [
                { name: "own", channel: null, ical: "040000OWN", path: "outlook", asked: true, mt: false, sent: "" },
                { name: "channel", channel: team, ical: "040000TEAM", path: "middleTier", asked: true, mt: true, sent: "040000TEAM" },
                { name: "channel, no iCalUId", channel: team, ical: "", path: "form", asked: false, sent: "" },
            ]
            for (const row of rows) {
                const form = view.needForm()
                form.openEvent({ id: "AAMkSeries=", subject: "Plan", event_type: "seriesMaster", is_organizer: true, ical_uid: row.ical,
                                 start_utc: "2027-01-11T17:00:00Z", end_utc: "2027-01-11T17:30:00Z", recurrence: graph }, true, "series")
                form.channel = row.channel
                // (Asked as it opened, before the channel was set: from here on.)
                backend.log.args = ""
                compare(form.savePath, row.path, row.name)
                const said = form.summary(form.recurrence)
                if (row.asked) {
                    compare(said, "Occurs on the second Monday of every month", row.name)
                    compare(JSON.parse(backend.log.args).middle_tier, row.mt, row.name)
                } else {
                    compare(backend.log.args, "", row.name + ": no kept words")
                }
                form.markDirty()
                actions.clear()
                form.primaryAction()
                if (actions.count === 0)
                    form.sendNow()
                let update = null
                for (let k = 0; k < actions.count; k++)
                    if (actions.signalArguments[k][0] === "update")
                        update = JSON.parse(actions.signalArguments[k][1])
                verify(update, row.name + ": an update")
                compare(update.icalUid, row.sent, row.name + ": the iCalUId the backend decides by")
                form.channel = null
                view.formOpen = false
            }
        }

        // Edit series on a later occurrence of a channel meeting: the update
        // names the series and carries the times of the occurrence it opened,
        // which tell the backend whether they were changed (TASK-1121).
        function test_edit_series_sends_the_opened_occurrences_times() {
            const form = view.needForm()
            form.openEvent({ id: "AAMkOcc=", subject: "Plan", event_type: "occurrence", series_master_id: "AAMkSeries=", is_organizer: true, ical_uid: "040000TEAM",
                             start_utc: "2027-07-05T17:00:00Z", end_utc: "2027-07-05T17:45:00Z", recurrence: graph }, true)
            form.channel = { teamId: "19:team", teamName: "Team", channelId: "19:general", channelName: "General" }
            form.setScopeForTest("series")
            form.markDirty()
            actions.clear()
            form.primaryAction()
            if (actions.count === 0)
                form.sendNow()
            const sent = []
            for (let k = 0; k < actions.count; k++)
                if (actions.signalArguments[k][0] === "update")
                    sent.push(JSON.parse(actions.signalArguments[k][1]))
            form.channel = null
            view.formOpen = false
            compare(sent.length, 1, "one update")
            compare(sent[0].form.scope, "series")
            compare([sent[0].seriesMasterId, sent[0].startUtc, sent[0].endUtc], ["AAMkSeries=", "2027-07-05T17:00:00Z", "2027-07-05T17:45:00Z"])
        }

        // A sent meeting's channel can't be added (it would move its update
        // to another path, savePath); a new one's can.
        function test_a_sent_meetings_channel_cant_be_added() {
            const form = view.needForm()
            const input = it => find(form, x => x.Accessible !== undefined && x.Accessible.name === "Add channel" && x.selectByMouse !== undefined)
            form.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true, ical_uid: "040000OWN",
                             start_utc: "2027-01-11T17:00:00Z", end_utc: "2027-01-11T17:30:00Z" }, true)
            verify(input(form), "the channel field")
            verify(!input(form).enabled, "not for a sent meeting")
            view.formOpen = false
            form.openNew(new Date(2027, 0, 11, 9, 0))
            verify(input(form).enabled, "a new meeting's channel")
            view.formOpen = false
        }

        // This and all following events (TASK-1039): the backend is asked
        // for the meetings left from the occurrence's original start, where
        // the series splits (T1 D2: from January 28), and the form's sentence
        // and time line say them before saving: 11, once, or none left; a
        // moved Start date leaves that day; the whole series isn't asked.
        function test_this_and_following_says_the_meetings_left() {
            const asked = []
            let left = "11"
            const counting = {
                keptRepeatText: argsJson => {
                    const a = JSON.parse(argsJson)
                    asked.push(a)
                    return a.count ? left : "Occurs every fourth Thursday"
                }
            }
            view.keptRepeatSource = counting
            const form = view.needForm()
            const open = scope => form.openEvent({
                id: "AAMkOccurrence=", subject: "Plan", event_type: "occurrence", is_organizer: true,
                start_utc: "2027-01-28T21:00:00Z", end_utc: "2027-01-28T21:30:00Z", recurrence: fourthThursday,
                original_start_utc: "2027-01-28T21:00:00Z"
            }, true, scope)
            open("following")
            compare(form.scope, "following")
            compare(form.summary(form.recurrence), "Occurs every fourth Thursday, 11 times")
            const q = asked.filter(a => a.count)
            verify(q.length > 0, "asked for the count")
            compare(q[q.length - 1].original_start, "2027-01-28T21:00:00Z", "the occurrence's original start")
            compare(q[q.length - 1].all_day, false)
            compare(q[q.length - 1].read, fourthThursday)
            verify(form.outlookEdit, "Outlook's form, its time line")
            verify(form.timeLine().endsWith(", 11 times"), form.timeLine())
            // Outlook's line for a rule by the week of the month: the
            // backend's rule is asked for with where the series splits, so
            // its last day is the new series' own.
            const rules = []
            view.keptRepeatSource = {
                keptRepeatText: counting.keptRepeatText,
                keptSeriesRule: argsJson => {
                    const a = JSON.parse(argsJson)
                    rules.push(a)
                    return JSON.stringify({ pattern: a.read.pattern, range: { type: "numbered", startDate: "2027-01-28", numberOfOccurrences: 11 }, last: "2027-11-25" })
                }
            }
            compare(form.timeLine(), "Occurs every fourth Thursday from %1 to %2 effective Thu 1/28/2027 until Thu 11/25/2027, 11 times"
                                     .arg(form.fmtTime(form.startAt)).arg(form.fmtTime(form.endAt)))
            compare([rules[rules.length - 1].original_start, rules[rules.length - 1].all_day], ["2027-01-28T21:00:00Z", false])
            view.keptRepeatSource = counting
            // Its Start date moved: still from the occurrence's original start.
            form.setStart(new Date(2027, 1, 4, 13, 0))
            asked.length = 0
            form.summary(form.recurrence)
            compare(asked.filter(a => a.count)[0].original_start, "2027-01-28T21:00:00Z", "still its original start after a move")
            left = "1"
            compare(form.summary(form.recurrence), "Occurs every fourth Thursday, once")
            left = "0"
            verify(form.summary(form.recurrence).indexOf("none of its meetings would be left") > 0, form.summary(form.recurrence))
            // A series without a number of meetings: nothing added.
            left = ""
            compare(form.summary(form.recurrence), "Occurs every fourth Thursday")
            // The whole series: not asked.
            left = "11"
            open("series")
            asked.length = 0
            compare(form.summary(form.recurrence), "Occurs every fourth Thursday")
            compare(asked.filter(a => a.count).length, 0, "the whole series: no count")
        }

        // An occurrence that was moved (an exception) splits at its original
        // start, as the save does (daily, 10 times, the 3rd moved to the
        // 5th): the form hands that and whether it is all-day to the backend
        // as they are (its day is the backend's, in the series' zone); without
        // an original start nothing is asked and no number is shown.
        function test_the_meetings_left_count_from_the_original_day() {
            const asked = []
            view.keptRepeatSource = {
                keptRepeatText: argsJson => {
                    const a = JSON.parse(argsJson)
                    asked.push(a)
                    return a.count ? "8" : "Occurs every day"
                }
            }
            const daily = { pattern: { type: "daily", interval: 1 }, range: { type: "numbered", startDate: "2027-01-01", numberOfOccurrences: 10 } }
            const form = view.needForm()
            const open = ev => form.openEvent(Object.assign({ id: "AAMkException=", subject: "Plan", event_type: "exception",
                                                              is_organizer: true, recurrence: daily }, ev), true, "following")
            const handed = () => { asked.length = 0; form.summary(form.recurrence); const q = asked.filter(a => a.count); return q.length ? [q[0].original_start, q[0].all_day] : "not asked" }
            open({ start_utc: "2027-01-05T18:00:00Z", end_utc: "2027-01-05T18:30:00Z", original_start_utc: "2027-01-03T18:00:00Z" })
            compare(handed(), ["2027-01-03T18:00:00Z", false], "a moved one: its original start")
            compare(form.summary(form.recurrence), "Occurs every day, 8 times")
            open({ start_utc: "2027-01-03T00:00:00", end_utc: "2027-01-04T00:00:00", is_all_day: true, original_start_utc: "2027-01-03T00:00:00Z" })
            compare(handed(), ["2027-01-03T00:00:00Z", true], "an all-day one: as it is, and all-day")
            open({ start_utc: "2027-01-05T18:00:00Z", end_utc: "2027-01-05T18:30:00Z" })
            compare(handed(), "not asked", "without an original start: no number")
            compare(form.summary(form.recurrence), "Occurs every day")
        }

        // O1's series: the fourth Thursday, 12 times from Thu 2026-12-24.
        readonly property var fourthThursday: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["thursday"], index: "fourth" },
            range: { type: "numbered", startDate: "2026-12-24", numberOfOccurrences: 12 }
        })

        // The form's save through CalendarView (TASK-1065): what of a
        // series' rule as read changed reaches calendarAction("update"), the
        // flags Rust keeps the rule by. (PR 2's CalendarView once forwarded
        // recurrenceChanged without them, and the rule went out as the
        // form's "day 24".)
        function sentUpdate(change, series, startUtc) {
            const g = series || fourthThursday, s = startUtc || "2026-12-24T18:00:00Z"
            const form = view.needForm()
            form.openEvent({
                id: "AAMkSeriesMaster=", subject: "Plan", event_type: "seriesMaster", is_organizer: true,
                start_utc: s, end_utc: s.replace(":00:00Z", ":30:00Z"), recurrence: g
            }, true, "series")
            compare(form.recurrence.read, true, "the rule as read")
            compare(JSON.stringify(form.recurrence.graph), JSON.stringify(g), "the rule kept as read")
            const r = form.recurrence
            change(form, r)
            form.markDirty()
            verify(form.recurrenceEdited, "the repeat changed")
            actions.clear()
            form.primaryAction()
            // (Outlook's "Edit series" asks first; its Save sends.)
            form.sendNow()
            const sent = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "update")
                    sent.push(JSON.parse(actions.signalArguments[i][1]))
            compare(sent.length, 1, "one update")
            return sent[0].form
        }

        function test_a_new_interval_reaches_the_update_with_the_rule_kept() {
            const f = sentUpdate((form, r) => form.recurrence = form.repeatTo(r.unit, 2, r.days, r.start, r.end))
            compare(f.recurrenceChanged, true, "recurrenceChanged")
            compare(f.recurrenceKept, true, "recurrenceKept")
            compare(f.recurrenceIntervalSet, true, "recurrenceIntervalSet")
            compare(f.recurrenceRangeSet, false, "recurrenceRangeSet")
            compare(f.recurrenceStartSet, false, "recurrenceStartSet")
        }

        function test_a_moved_start_reaches_the_update_with_the_rule_kept() {
            const f = sentUpdate((form, r) => form.recurrence = form.repeatTo(r.unit, 1, r.days, new Date(2026, 11, 18), r.end))
            compare(f.recurrenceChanged, true, "recurrenceChanged")
            compare(f.recurrenceKept, true, "recurrenceKept")
            compare(f.recurrenceStartSet, true, "recurrenceStartSet")
            compare(f.recurrenceIntervalSet, false, "recurrenceIntervalSet")
            compare(f.recurrenceRangeSet, false, "recurrenceRangeSet")
        }

        // A count changed in the series' rule, then its Start date moved
        // (main's TASK-1015 moves the range with it): the rule is still the
        // one read, with its changed count and its Graph rule. A month's day
        // follows the new start, as the form shows it and Teams sends it
        // (calrel2: Last for Dec 31), so the move is a new start (TASK-1098).
        function test_a_changed_count_stays_when_the_start_date_then_moves() {
            let graphAfter = null
            const f = sentUpdate((form, r) => {
                form.recurrence = form.repeatTo(r.unit, 2, r.days, r.start, r.end)
                form.startAt = new Date(2026, 11, 31, 10, 0)
                compare(form.recurrence.start.getDate(), 31, "the series moved with the Start date")
                graphAfter = form.recurrence.graph
            })
            compare(JSON.stringify(graphAfter), JSON.stringify(fourthThursday), "the rule as read still")
            compare(f.recurrenceKept, true, "recurrenceKept")
            compare(f.recurrenceIntervalSet, true, "recurrenceIntervalSet: the count kept")
            // (The form reads "the fourth Thursday" as that, TASK-1098; moved
            // to Dec 31 it follows to the last Thursday.)
            compare(f.recurrence.pattern.relativeMonthly.interval, 2, "the count sent")
            compare(f.recurrence.pattern.relativeMonthly.dayOfTheWeekIndex, 4, "the last Thursday, followed")
            compare(f.recurrenceStartSet, true, "recurrenceStartSet: Rust sends the new start's place, as the radio shows it")
            compare(f.recurrenceRangeSet, false, "recurrenceRangeSet")
        }

        // Outlook's time line for a series kept as read (TASK-1159): Teams
        // 26334's form's words (tl1, 2026-12-26, testpc1), not the form's
        // lossy reading ("Occurs day 28 of every month …").
        function timeLineOf(recurrence, last) {
            view.keptRepeatSource = backend
            backend.last = last || ""
            backend.log.ruleArgs = ""
            const form = view.needForm()
            form.openEvent({
                id: "AAMkSeriesMaster=", subject: "Plan", event_type: "seriesMaster", is_organizer: true,
                start_utc: "2027-01-28T17:00:00Z", end_utc: "2027-01-28T17:30:00Z", recurrence: recurrence
            }, true, "series")
            verify(form.outlookEdit, "Outlook's form")
            return form
        }
        function when(form) { return "from " + form.fmtTime(form.startAt) + " to " + form.fmtTime(form.endAt) }

        function test_the_time_line_says_a_kept_series_in_outlooks_words_data() {
            const thu = ["thursday"]
            return [
                { tag: "the fourth Thursday", pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: thu, index: "fourth" },
                  range: { type: "noEnd", startDate: "2027-01-28" }, last: "",
                  words: "Occurs every fourth Thursday %1 effective Thu 1/28/2027" },
                { tag: "the last Thursday", pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: thu, index: "last" },
                  range: { type: "noEnd", startDate: "2027-01-28" }, last: "",
                  words: "Occurs every last Thursday %1 effective Thu 1/28/2027" },
                { tag: "the fourth Thursday of January", pattern: { type: "relativeYearly", interval: 1, daysOfWeek: thu, index: "fourth", month: 1 },
                  range: { type: "noEnd", startDate: "2027-01-28" }, last: "",
                  words: "Occurs every year on the fourth Thursday of January %1 effective Thu 1/28/2027" },
                { tag: "the fourth Thursday 12 times", pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: thu, index: "fourth" },
                  range: { type: "numbered", startDate: "2027-01-28", numberOfOccurrences: 12 }, last: "2027-12-23",
                  words: "Occurs every fourth Thursday %1 effective Thu 1/28/2027 until Thu 12/23/2027" },
                { tag: "until a day", pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: thu, index: "fourth" },
                  range: { type: "endDate", startDate: "2027-01-28", endDate: "2027-06-24" }, last: "",
                  words: "Occurs every fourth Thursday %1 effective Thu 1/28/2027 until Thu 6/24/2027" },
                // (Outlook's words for these aren't measured: Teams' sentence, the repeat box's.)
                { tag: "every 2 months", pattern: { type: "relativeMonthly", interval: 2, daysOfWeek: thu, index: "fourth" },
                  range: { type: "noEnd", startDate: "2027-01-28" }, last: "",
                  words: "Occurs on the second Monday of every month" },
                { tag: "two weekdays", pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday", "thursday"], index: "fourth" },
                  range: { type: "noEnd", startDate: "2027-01-28" }, last: "",
                  words: "Occurs on the second Monday of every month" }
            ]
        }
        function test_the_time_line_says_a_kept_series_in_outlooks_words(d) {
            const rule = { pattern: d.pattern, range: d.range }
            const form = timeLineOf(rule, d.last)
            compare(form.timeLine(), d.words.arg(when(form)))
            const a = JSON.parse(backend.log.ruleArgs)
            compare(a.read, rule, "asked with the rule as read")
            compare(a.recurrence, view.sentRecurrence(form.sentRecurrence(form.recurrence), form.startAt), "and the rule as a save sends it")
        }

        // The person's own change to a kept series by the week of the month
        // (TASK-1098): another place is a new rule, the form's, still in
        // tl1's words; a new count keeps the rule as read, every 2 months,
        // whose words aren't measured: Teams' sentence, the repeat box's.
        function test_a_kept_series_with_a_new_place_or_count() {
            const fourth = { pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["thursday"], index: "fourth" },
                             range: { type: "noEnd", startDate: "2027-01-28" } }
            let form = timeLineOf(fourth)
            form.pickChoice({ by: "relative", place: 4 })
            verify(!form.recurrence.read, "another place is a new rule")
            compare(form.timeLine(), "Occurs every last Thursday %1 effective Thu 1/28/2027".arg(when(form)))
            form = timeLineOf(fourth)
            const r = form.recurrence
            form.recurrence = form.repeatTo(r.unit, 2, r.days, r.start, r.end)
            verify(form.recurrence.read && form.recurrence.intervalSet, "a new count keeps the rule as read")
            compare(form.timeLine(), form.summary(form.recurrence))
            compare(form.timeLine(), "Occurs on the second Monday of every month")
            compare(JSON.parse(backend.log.ruleArgs).marks, [true, false, false])
        }

        // A rule the form reads whole keeps the form's own words.
        function test_a_weekly_series_keeps_the_forms_words() {
            const form = timeLineOf({ pattern: { type: "weekly", interval: 1, daysOfWeek: ["thursday"] }, range: { type: "noEnd", startDate: "2027-01-28" } })
            compare(form.timeLine(), "Occurs every Thursday %1 effective Thu 1/28/2027".arg(when(form)))
        }

        // The form's own monthly words, as tl1's r4 has them ("Occurs on day
        // 28 of every month from 12:00 PM to 12:30 PM effective Thu
        // 1/28/2027"); every 2 months or years isn't "every month" or "every
        // year": Teams' sentence, the repeat box's (Outlook's words for it
        // aren't measured).
        function test_a_monthly_series_by_date_says_its_interval_data() {
            return [
                { tag: "on day 28", pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 28 } },
                { tag: "every 2 months on day 28", pattern: { type: "absoluteMonthly", interval: 2, dayOfMonth: 28 } },
                { tag: "every 2 years on January 28", pattern: { type: "absoluteYearly", interval: 2, dayOfMonth: 28, month: 1 } }
            ]
        }
        function test_a_monthly_series_by_date_says_its_interval(d) {
            const form = timeLineOf({ pattern: d.pattern, range: { type: "noEnd", startDate: "2027-01-28" } })
            if (d.pattern.interval === 1)
                compare(form.timeLine(), "Occurs on day 28 of every month %1 effective Thu 1/28/2027".arg(when(form)))
            else {
                compare(form.recurrence.interval, 2, "the form reads the interval")
                compare(form.timeLine(), form.summary(form.recurrence))
                verify(!/^Occurs (on day 28 of every month|every January 28)/.test(form.timeLine()), form.timeLine())
            }
        }

        // A series by date ("day 24", as Graph reads it) moved to Dec 26:
        // the radio says "On day 26" and the save sends the new start's day.
        readonly property var day24: ({
            pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 24 },
            range: { type: "numbered", startDate: "2026-12-24", numberOfOccurrences: 12 }
        })
        function test_a_series_by_date_moved_by_the_start_date_sends_the_new_day() {
            const f = sentUpdate((form, r) => form.startAt = new Date(2026, 11, 26, 10, 0), day24)
            compare(f.recurrenceKept, true, "recurrenceKept")
            compare(f.recurrenceStartSet, true, "recurrenceStartSet")
            compare(f.recurrence.pattern.monthly.dayOfMonth, 26, "the form's day, as its radio shows it")
            compare(f.recurrenceIntervalSet, false)
            compare(f.recurrenceRangeSet, false)
        }

        // "The first weekday of every month", a rule the form can't show,
        // moved: its rule as read goes with the new start, none guessed.
        readonly property var firstWeekday: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday", "tuesday", "wednesday", "thursday", "friday"], index: "first" },
            range: { type: "numbered", startDate: "2027-02-01", numberOfOccurrences: 6 }
        })
        function test_an_unshowable_rule_moved_by_the_start_date_stays_as_read() {
            const f = sentUpdate((form, r) => form.startAt = new Date(2027, 2, 1, 10, 0), firstWeekday, "2027-02-01T18:00:00Z")
            compare(f.recurrenceKept, true, "recurrenceKept")
            compare(f.recurrenceStartSet, false, "recurrenceStartSet: the rule as read, from the new start")
        }

        function test_without_a_source_there_are_no_words() {
            view.keptRepeatSource = null
            backend.log.args = ""
            const start = new Date(2027, 0, 11, 9, 0)
            compare(view.keptRepeatText({ read: graph, marks: [false, false, false] }, { patternType: 3, monthly: { interval: 1, dayOfMonth: 11 } }, start), "")
            compare(backend.log.args, "")
        }
    }
}
