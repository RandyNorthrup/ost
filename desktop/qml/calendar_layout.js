// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

.pragma library
// The calendar's layout rules, as Teams' hosted Outlook calendar applies
// them (read from its bundle, owa.HostedCalendarFunctionalBoot and the
// navigation toolbar chunk, on 2026-11-29, and checked live in Teams on the
// web and desktop as ost-test1; docs/spec/calendar.md). Plain functions, so
// desktop/tests/calendar_layout.test.mjs can run them under Node.

/// A tile's text line height (Outlook's ItemContentLineHeight).
var LINE = 16;

/// The first day Work week shows for `d`: the first work day of the week
/// that holds `d`, weeks starting on `weekStart` (0 Sunday, Outlook's
/// default). So a Sunday opens on the coming Monday and a Saturday stays on
/// the week that is ending (Outlook's getDateRange for WorkWeek).
function workWeekStart(d, weekStart, workDays) {
    var ws = weekStart === undefined ? 0 : weekStart;
    var wd = workDays && workDays.length ? workDays : [1, 2, 3, 4, 5];
    var s = new Date(d.getFullYear(), d.getMonth(), d.getDate());
    s.setDate(s.getDate() - (s.getDay() - ws + 7) % 7);
    for (var i = 0; i < 7; i++) {
        var c = new Date(s.getFullYear(), s.getMonth(), s.getDate() + i);
        if (wd.indexOf(c.getDay()) >= 0) return c;
    }
    return s;
}

/// Pixels of text to lines (Outlook: under one line is none).
function linesOf(px) { return px < LINE ? 0 : Math.ceil(px / LINE); }

/// Outlook's line sharing for a tile 40 px or taller: the subject,
/// location and organizer's heights (px) cut to fit `avail` px, taking
/// lines from the organizer, then the location, then the subject (each
/// down to one), then dropping the organizer, then the location. With
/// icons at the bottom and no line to spare, the last field gives one up.
function shareLines(avail, subject, location, organizer, icons) {
    var a = linesOf(subject), r = linesOf(location), o = linesOf(organizer);
    var max = Math.floor(avail / LINE);
    for (var n = a + r + o; n > max; n--) {
        if (o > 1) o -= 1;
        else if (r > 1) r -= 1;
        else if (a > 1) a -= 1;
        else if (o > 0) o = 0;
        else r = 0;
    }
    var last = o > 0 ? "organizer" : r > 0 ? "location" : "subject";
    if (icons && max - (a + r + o) === 0) {
        if (last === "organizer" && o > 1) o -= 1;
        else if (last === "location" && r > 1) r -= 1;
        else if (last === "subject" && a > 1) a -= 1;
    }
    return { subject: a, location: r, organizer: o };
}

/// A tile's lines (Outlook's CalendarSurfaceItem40pxOrMore): `content` is
/// the tile's height less 4 px top and bottom; `natural` the wrapped
/// heights (px) of the subject, location and organizer at the tile's
/// width; `shown` which of location and organizer the tile has. First
/// each field gets a line and the subject the rest; when that leaves the
/// subject several lines beside a location or organizer, the natural
/// heights are shared instead (all of them when they fit, else cut by
/// shareLines). An organizer left without a line follows the location on
/// its line (`organizerInline`).
function tileLines(content, natural, shown, icons) {
    var none = { subject: 0, location: 0, organizer: 0, organizerInline: false };
    if (content <= 0) return none;
    var loc = shown.location ? LINE : 0, org = shown.organizer ? LINE : 0;
    var s = shareLines(content, Math.max(LINE, content - loc - org), loc, org, icons);
    if (!(s.subject > 1 && (s.location > 0 || s.organizer > 0))) {
        s.organizerInline = !!shown.organizer && s.organizer === 0;
        return s;
    }
    var nat = {
        subject: Math.floor(natural.subject / LINE),
        location: shown.location ? Math.floor(natural.location / LINE) : 0,
        organizer: shown.organizer ? Math.floor(natural.organizer / LINE) : 0
    };
    var e = Math.floor(content / LINE), sum = nat.subject + nat.location + nat.organizer;
    var out = sum > e || (sum === e && icons)
        ? shareLines(content, nat.subject * LINE, nat.location * LINE, nat.organizer * LINE, icons)
        : nat;
    out.organizerInline = !!shown.organizer && out.organizer === 0;
    return out;
}

/// Which fields a tile shows (Outlook): the location unless the event has
/// ended (Teams' "Dim past events") and the organizer for a meeting; a
/// canceled or declined event shows neither.
function tileFields(hasLocation, isMeeting, hasOrganizer, past, canceled) {
    return { location: !!hasLocation && !past && !canceled, organizer: !!isMeeting && !!hasOrganizer && !canceled };
}

/// The calendar's toolbar overflow (Fluent's priority overflow, as the
/// navigation toolbar uses it with an overflow padding of 102 px): `items`
/// in toolbar order as {key, w, p}; while they don't fit in `room` (the
/// toolbar's width less the padding), items go into "More options",
/// lowest priority first and, at equal priority, the last first. Once any
/// item is in the menu, the menu's button (`menuW`) takes room too.
/// Returns the keys moved into the menu.
var OVERFLOW_PADDING = 102;
function overflowKeys(room, items, menuW) {
    var total = 0, i;
    for (i = 0; i < items.length; i++) total += items[i].w;
    if (total <= room) return [];
    var order = [];
    for (i = 0; i < items.length; i++) order.push(i);
    order.sort(function (x, y) { return items[x].p - items[y].p || y - x; });
    var hidden = [];
    for (i = 0; i < order.length; i++) {
        hidden.push(items[order[i]].key);
        total -= items[order[i]].w;
        if (total + menuW <= room) break;
    }
    return hidden;
}

/// Outlook's width buckets: the calendar frame's width, less a side pane
/// (Copilot's) when one is open. Labels on Today, Meet now and New show
/// from 1000 px (the toolbar's hide-text rule); below, the buttons are
/// icons.
function toolbarLabels(frameWidth) { return frameWidth >= 1000; }

/// The navigation pane folds away (and opens over the calendar from its
/// toggle) below 1080 px in Month, below 1000 px with four or more day
/// columns and below 692 px with fewer (Outlook's
/// shouldShowLeftNavAsOverlay).
function paneOverlay(frameWidth, month, columns) {
    if (month) return frameWidth < 1080;
    return columns >= 4 ? frameWidth < 1000 : frameWidth < 692;
}
