// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The calendar harness's own events (TASK-0835). --calendar-test makes its
// meeting under a subject of its own run, so another run's meeting never
// stands in for it; --cal-cancel follows the event whose page it opened by
// its id, so its check can't be answered by another event with the same
// subject (the v0.6.0 release check, 2026-12-15: a second "OST calendar
// test" meeting made a working cancel read as a silent one).

/// The calendar view a harness lookup uses: the whole week. The calendar's
/// default, the work week, leaves the weekend out, so a meeting for tomorrow
/// made on a Saturday is never in it (live, 2026-12-19).
export const LOOKUP_VIEW = "week";

/// A subject unique to a run: `base` and the run's UTC time to the second
/// ("… 20261219T092000Z").
export function runSubject(base, now) {
    const d = now instanceof Date ? now : new Date(now);
    return base + " " + d.toISOString().replace(/\.\d+Z$/, "Z").replace(/[-:]/g, "");
}

/// The events with this subject: `event` is the only one (null for none or
/// for two or more), `ids` all of theirs, `ambiguous` when there are two or
/// more, which a harness says rather than picking one.
export function bySubject(events, subject) {
    const found = (events || []).filter(e => e && e.subject === subject);
    return {
        event: found.length === 1 ? found[0] : null,
        ids: found.map(e => e.id),
        ambiguous: found.length > 1,
    };
}

/// Whether an event is cancelled now: gone from the calendar, or there and
/// marked cancelled. `ref` is the event as it was opened ({ id, ical_uid }).
/// It's looked up by its id, then by its iCalUId: a new work-account event
/// can come back under another id (the schedule result's REST id, later
/// its immutable one), and its iCalUId stays. No id: false.
export function cancelledEvent(events, ref) {
    const id = ref && ref.id, uid = ref && ref.ical_uid;
    if (!id) return false;
    const list = events || [];
    const e = list.find(x => x && x.id === id) || (uid ? list.find(x => x && x.ical_uid === uid) : undefined);
    return !e || !!e.is_cancelled;
}

/// The one event with this subject that wasn't there before (`before`: the
/// events as they were before the schedule): `event` (null when none or two
/// or more) and `ambiguous`. A rerun's older meeting with the same title is
/// never taken for the one just made.
export function madeSince(before, after, subject) {
    const old = new Set();
    for (const e of before || []) {
        if (e && e.subject === subject) { if (e.id) old.add("id:" + e.id); if (e.ical_uid) old.add("uid:" + e.ical_uid); }
    }
    const made = (after || []).filter(e => e && e.subject === subject
        && !old.has("id:" + e.id) && !(e.ical_uid && old.has("uid:" + e.ical_uid)));
    return { event: made.length === 1 ? made[0] : null, ambiguous: made.length > 1 };
}
