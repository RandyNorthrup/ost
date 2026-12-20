// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A calendar Activity item's link (its customTapAction,
// https://teams.microsoft.com/l/meeting/details?eventId=…&orderBy=…&context=…):
// what Teams' page opened from it reads besides the event (TASK-0863).

/// The link's query value for `key`, decoded ("" when it has none).
function queryValue(link, key) {
    const q = String(link || "").split("#")[0].split("?").slice(1).join("?");
    for (const kv of q.split("&")) {
        const k = kv.split("=")[0];
        if (k !== key) continue;
        try { return decodeURIComponent(kv.slice(k.length + 1).replace(/\+/g, " ")); } catch (e) { return ""; }
    }
    return "";
}

/// An updated meeting's old time, as Teams' time-change banner shows it
/// struck through: the link's context JSON's notification.data.oldTime
/// ({startTime, endTime}, ISO; cal38, Teams 26334's "OST Test 6 updated"
/// item), as {start, end} in ms, or null when there is none.
export function previousTimeOf(link) {
    let ctx;
    try { ctx = JSON.parse(queryValue(link, "context") || "null"); } catch (e) { return null; }
    const old = ctx && ctx.notification && ctx.notification.data && ctx.notification.data.oldTime;
    if (!old || typeof old !== "object") return null;
    const start = Date.parse(old.startTime || ""), end = Date.parse(old.endTime || "");
    return isNaN(start) || isNaN(end) || end < start ? null : { start, end };
}

/// An all-day range's days: {first, last} as local midnights, the start's
/// date and the day before its (exclusive) end's, each read as a floating
/// date (a UTC midnight's date as it is, anything else in local time). So
/// an all-day event's old time compares and shows as the page shows its
/// days.
export function allDayDays(start, end) {
    const day = ms => {
        const d = new Date(ms);
        if (d.getUTCHours() === 0 && d.getUTCMinutes() === 0 && d.getUTCSeconds() === 0 && d.getUTCMilliseconds() === 0)
            return new Date(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate());
        return new Date(d.getFullYear(), d.getMonth(), d.getDate());
    };
    const first = day(start);
    const after = day(end);
    const last = new Date(after.getFullYear(), after.getMonth(), after.getDate() - 1);
    return { first, last: last < first ? first : last };
}

/// Whether two all-day ranges ({first, last}) are the same days.
export function sameDays(a, b) {
    return a.first.getTime() === b.first.getTime() && a.last.getTime() === b.last.getTime();
}
