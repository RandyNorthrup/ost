// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Presence values as OST shows them: the presence service's availability
// (Available, AvailableIdle, Away, BeRightBack, Busy, BusyIdle,
// DoNotDisturb, Offline, PresenceUnknown) and activity (InACall,
// InAMeeting, Presenting, OffWork…), in any case. Presence.qml is the one
// place QML maps them (its labels are translated there); Rust's twin is
// teams_cli::api::presence::Kind. `node --test desktop/tests/`.

const table = entries => Object.freeze(Object.assign(Object.create(null), entries));

/// The badge kind by the value in lower case (PresenceBadge's icon, the
/// tray's, the status menu's): available, away, busy, dnd (do not
/// disturb), oof (out of office), offline, blocked (someone you blocked on
/// Teams free); any other value is "unknown".
export const KINDS = table({
    available: "available", availableidle: "available",
    away: "away", berightback: "away",
    busy: "busy", busyidle: "busy", inacall: "busy", inameeting: "busy", inaconferencecall: "busy",
    donotdisturb: "dnd", presenting: "dnd", focusing: "dnd", urgentinterruptionsonly: "dnd",
    outofoffice: "oof",
    offline: "offline",
    blocked: "blocked",
});

export function kind(p) {
    return KINDS[String(p || "").toLowerCase()] || "unknown";
}

/// The status a value is named by (Presence.label): idle is the status
/// itself, a call or meeting is Busy, off work or unknown is Offline.
const STATUS = table({
    available: "Available", availableidle: "Available",
    away: "Away",
    berightback: "BeRightBack",
    busy: "Busy", busyidle: "Busy", inacall: "Busy", inameeting: "Busy",
    donotdisturb: "DoNotDisturb",
    offline: "Offline", offwork: "Offline", presenceunknown: "Offline",
});

/// "Available", "Away", "BeRightBack", "Busy", "DoNotDisturb", "Offline",
/// or "" for a value with no status of its own (Presenting, OutOfOffice…).
export function status(p) {
    return STATUS[String(p || "").toLowerCase()] || "";
}

/// The call activities Teams names on their own (Cast's room list):
/// InACall, InAConferenceCall, InAMeeting, Presenting; "" for others.
const ACTIVITIES = table({
    inacall: "InACall", inaconferencecall: "InAConferenceCall", inameeting: "InAMeeting", presenting: "Presenting",
});

export function activity(a) {
    return ACTIVITIES[String(a || "").toLowerCase()] || "";
}

// ---- Your own status, as Teams' profile flyout names and draws it ----

/// The activities Teams still names beside "Out of office" (async-entry
/// `U`): a status with "{{activity}}, Out of office"; any other is plain
/// "Out of office".
const WITH_OOF = new Set(["Available", "Busy", "InAMeeting", "InACall", "InAConferenceCall",
                          "DoNotDisturb", "Presenting", "UrgentInterruptionsOnly"]);

/// The me control's word for an activity (async-entry `x`,
/// nova:me_control_presence_activity_*): Available, Away, BeRightBack,
/// Busy, DoNotDisturb, InACall, InAMeeting, Offline, Presenting or
/// Unknown.
const ACTIVITY_WORD = table({
    available: "Available", away: "Away", inactive: "Away", berightback: "BeRightBack", busy: "Busy",
    donotdisturb: "DoNotDisturb", urgentinterruptionsonly: "DoNotDisturb",
    inacall: "InACall", inaconferencecall: "InACall", inameeting: "InAMeeting",
    offline: "Offline", offwork: "Offline", presenceunknown: "Unknown", presenting: "Presenting",
});

/// Teams' case for an activity as the service sends it (for WITH_OOF).
function canon(a) {
    const low = String(a || "").toLowerCase();
    for (const k of WITH_OOF) if (k.toLowerCase() === low) return k;
    return "";
}

/// Your status line in the flyout and the title bar (async-entry `P`):
/// {word, outOfOffice}. `word` is one of ACTIVITY_WORD's, "Focusing" (focus
/// time under Do not disturb, not presenting) or "OutOfOffice" (out of
/// office with no status of its own); `outOfOffice` adds ", Out of
/// office". `p`: {availability, activity, outOfOffice, focus}; a missing
/// activity reads as the availability.
export function selfStatus(p) {
    p = p || {};
    const activity = p.activity || p.availability || "";
    const oof = !!p.outOfOffice;
    const named = canon(activity);
    if (oof && !named) return { word: "OutOfOffice", outOfOffice: false };
    if (oof) return { word: ACTIVITY_WORD[named.toLowerCase()] || "Unknown", outOfOffice: true };
    if (p.focus && String(p.availability || "").toLowerCase() === "donotdisturb"
            && named !== "Presenting")
        return { word: "Focusing", outOfOffice: false };
    return { word: ACTIVITY_WORD[String(activity).toLowerCase()] || "Unknown", outOfOffice: false };
}

/// Teams' availability order, most to least available (presence admins:
/// Available > Busy > In a meeting > In a call > Do not disturb > Be right
/// back > Away > Offline), for a status or an activity; -1 when it has no
/// place.
const RANK = table({
    available: 0, availableidle: 0, busy: 1, busyidle: 1, inameeting: 2, inacall: 3, inaconferencecall: 3,
    donotdisturb: 4, presenting: 4, urgentinterruptionsonly: 4, focusing: 4,
    berightback: 5, away: 6, inactive: 6, offline: 7, offwork: 7,
});

export function rank(p) {
    const r = RANK[String(p || "").toLowerCase()];
    return r === undefined ? -1 : r;
}

/// Whether a status you pick shows at once (Teams' rule: in a call or a
/// meeting any status holds for the call; otherwise only a status less
/// available than the one worked out for you, else that one stays).
/// `current`: {availability, activity}; `inCall`: you're in a call.
export function pickShows(current, picked, inCall) {
    if (inCall) return true;
    current = current || {};
    const now = Math.max(rank(current.activity), rank(current.availability));
    const want = rank(picked);
    return now < 0 || want < 0 || want >= now;
}
