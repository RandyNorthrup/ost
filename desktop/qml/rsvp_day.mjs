// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The RSVP popover's day view on an invitation's page (TASK-0863), as Teams
// 26304 lays it out (cal31 and cal32 on testpc2, 2026-12-17/18).

import { hourLines } from "./local_date.mjs";

const MINUTE = 60000;

/// Where the view starts: half an hour before the meeting, on the quarter
/// hour, today's too (cal32: opened at 10:33 AM, a 12:30 PM invitation's
/// view starts at 12 PM with now out of sight above it); without a start,
/// an hour before now.
export function viewStart(meetingStart, openedAt) {
    if (Number.isNaN(meetingStart)) return openedAt - 60 * MINUTE;
    return Math.floor((meetingStart - 30 * MINUTE) / (15 * MINUTE)) * 15 * MINUTE;
}

/// One event column's width: the events share the grid but for the 16 px at
/// its right (cal32: a 253.47 grid, one event's slot 237.47, two side by side
/// 118.73 apart).
export function columnWidth(gridWidth, columns) {
    return (gridWidth - 16) / Math.max(1, columns);
}

/// A tile's lines, 18 apart, as many as fit its height: the place and someone
/// else's organizer one each, the title wrapped over the rest (cal32: a 45 min
/// invitation side by side shows its title, Microsoft Teams Meeting and
/// OST Test 3; a 30 min event's title takes both its lines).
export function tileLines(height, place, organizer) {
    const fit = Math.max(1, Math.floor(height / 18));
    const lines = [place, organizer].filter(t => t).slice(0, fit - 1);
    return { titleLines: fit - lines.length, lines };
}

/// The day view's half-hour lines (dashed, cal32): the first `count` local
/// half hours at or after `fromMs`, an hour apart.
export function halfHourLines(fromMs, count) {
    return hourLines(fromMs - 30 * MINUTE, count).map(at => at + 30 * MINUTE);
}
