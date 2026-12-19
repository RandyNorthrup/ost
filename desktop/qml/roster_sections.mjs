// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The meeting People pane's sections and order, as Teams builds them
// (TASK-0603; Teams 26304's calling-roster bundle: the partial roster
// 320296 `Hg`, its not-in-call sections 111319, the sort 978369 `Eb`, the
// row cap 871936). Read from the bundle on 2026-12-09 and checked in a
// test meeting against Teams desktop.

/// Rows a section shows in the main list before "See more"
/// (871936 mP; Teams' enableXlMeetingsRoster is on in prod).
export const ROOT_LIMIT = 20;
/// The lobby's "Suspected threats" subsection shows fewer (871936 Qc).
export const THREAT_LIMIT = 15;
/// Agents listed at most (agentsAndBotsInCallingRosterMaxLimit).
export const AGENT_LIMIT = 5;

/// A phone number's id (Teams' isPstnMri: `4:`).
export function isPstn(id) {
    return String(id || "").startsWith("4:");
}

/// Teams' roster order for people in the call (978369 `Eb`): raised hands
/// first by their place in the queue, then you, then (in Sign language
/// mode) the people your role signs with, then phone numbers, then
/// everyone by name (localeCompare; a missing name goes last).
/// `handOrder`: raised hands' ids in the order they went up; `selfKey`:
/// your id in it (your row's id is "me").
export function compare(a, b, handOrder, selfKey) {
    const order = handOrder || [];
    const rank = p => {
        if (!p.hand) return -1;
        const i = order.indexOf(p.you ? selfKey : p.id);
        return i < 0 ? Infinity : i;
    };
    const ra = rank(a), rb = rank(b);
    if (ra >= 0 || rb >= 0) {
        if (ra < 0) return 1;
        if (rb < 0) return -1;
        if (ra !== rb) return ra < rb ? -1 : 1;
    }
    if (!!a.you !== !!b.you) return a.you ? -1 : 1;
    if (!!a.signFirst !== !!b.signFirst) return a.signFirst ? -1 : 1;
    const pa = isPstn(a.id), pb = isPstn(b.id);
    if (pa !== pb) return pa ? -1 : 1;
    const na = a.name || "", nb = b.name || "";
    if (na && nb) return na.localeCompare(nb);
    return na ? -1 : nb ? 1 : 0;
}

export function sorted(list, handOrder, selfKey) {
    return (list || []).slice().sort((a, b) => compare(a, b, handOrder, selfKey));
}

/// Teams' RSVP text key for an invitee's response (978369 `uQ`), from
/// Graph's attendee status: "accepted", "declined", "tentative",
/// "noResponse" or "organizer" ("" for none).
export function rsvp(response) {
    switch (String(response || "").toLowerCase()) {
    case "accepted": return "accepted";
    case "declined": return "declined";
    case "tentativelyaccepted": case "tentative": return "tentative";
    case "none": case "notresponded": return "noResponse";
    case "organizer": return "organizer";
    default: return "";
    }
}

/// People not in the call, as Teams lists them (111319): those whose id or
/// address is among the call's (or another section's invitees, for the
/// sections after Others invited) are left out, as are duplicates.
/// `list`: [{id, email}], `taken`: lowercased ids and addresses.
export function notInCall(list, taken) {
    const seen = new Set();
    return (list || []).filter(u => {
        const id = String(u.id || "").toLowerCase();
        const mail = String(u.email || "").toLowerCase();
        const key = id || mail;
        if (!key || seen.has(key)) return false;
        seen.add(key);
        return !(id && taken.has(id)) && !(mail && taken.has(mail));
    });
}

/// Who goes in which of Teams' sections, in Teams' order (320296 `Hg`):
/// lobby, presenters (or everyone, without attendees), attendees,
/// interpreters, then Others invited, People added to the chat and
/// Suggestions (not in a breakout room), then Agents. Empty sections are
/// left out. Each section: {key, people, count}; `people` holds all of
/// them (the pane caps the main list at ROOT_LIMIT).
///
/// in: {people (in the call, sorted here), lobby, invited, chatMembers,
/// suggestions, agents, meeting, groupCall, breakout, masked (Teams'
/// maskIdentitiesForRole: no not-in-call sections), handOrder, selfKey,
/// match (name filter)}.
export function sections(input) {
    const match = input.match || (() => true);
    const handOrder = input.handOrder || [];
    const selfKey = input.selfKey || "";
    const out = [];
    const add = (key, people) => { if (people.length > 0) out.push({ key, people, count: people.length }); };
    // The lobby keeps its own order (who waited first).
    add("lobby", (input.lobby || []).filter(p => match(p.name)));
    const everyone = input.people || [];
    const here = everyone.filter(p => match(p.name));
    const role = p => String(p.role || "").toLowerCase();
    const interpreters = input.meeting ? here.filter(p => !!p.interpreter) : [];
    const rest = here.filter(p => interpreters.indexOf(p) < 0);
    // (A group call keeps one list even with an attendee in it: a phone
    // number rung in joins as one, and Teams still says "Currently in
    // this call (3)", TASK-0347.)
    const anyAttendees = input.meeting && !input.groupCall && everyone.some(p => !p.interpreter && role(p) === "attendee");
    if (anyAttendees) {
        add("presenters", sorted(rest.filter(p => role(p) !== "attendee"), handOrder, selfKey));
        add("attendees", sorted(rest.filter(p => role(p) === "attendee"), handOrder, selfKey));
    } else {
        // "In this meeting" is drawn even empty (Teams' renderIfEmpty for
        // its presenters section), so a search with no match still shows it.
        out.push({ key: "here", people: sorted(rest, handOrder, selfKey), count: rest.length });
    }
    add("interpreters", sorted(interpreters, handOrder, selfKey));
    if (input.meeting && !input.masked) {
        const taken = new Set();
        everyone.concat(input.lobby || []).forEach(p => {
            if (p.id && p.id !== "me") taken.add(String(p.id).toLowerCase());
            if (p.email) taken.add(String(p.email).toLowerCase());
        });
        if (input.selfKey) taken.add(String(input.selfKey).toLowerCase());
        (input.selfEmail ? [input.selfEmail] : []).forEach(e => taken.add(String(e).toLowerCase()));
        const invited = notInCall(input.invited, taken).filter(u => match(u.name));
        // (Teams leaves the invitees out of the later sections too.)
        (input.invited || []).forEach(u => {
            if (u.id) taken.add(String(u.id).toLowerCase());
            if (u.email) taken.add(String(u.email).toLowerCase());
        });
        add("invited", invited);
        add("chat", notInCall(input.chatMembers, taken).filter(u => match(u.name)));
        if (!input.breakout) add("suggestions", notInCall(input.suggestions, taken).filter(u => match(u.name)));
    }
    if (input.meeting) add("agents", (input.agents || []).slice(0, AGENT_LIMIT).filter(a => match(a.name)));
    return out;
}

/// The rows a section shows in the main list: the first ROOT_LIMIT, and
/// whether "See more" follows them.
export function capped(people, limit) {
    const max = limit || ROOT_LIMIT;
    return { shown: people.slice(0, max), more: people.length > max };
}

// An attendee's mic (`video` false) or camera is restricted, as Teams'
// isAttendeeRestricted: in a meeting that restricts every attendee's
// (bits 1 mic, 2 camera), unless their "unrestricted" state allows them;
// otherwise when their own "restricted" state is on them. `states` maps
// their restriction state types to state ids.
export function restricted(video, meetingBits, states) {
    const s = states || {}
    const meeting = (meetingBits & (video ? 2 : 1)) !== 0
    if (meeting)
        return !s[video ? "attendeeVideoUnrestricted" : "attendeeModalitiesUnrestricted"]
    return !!s[video ? "attendeeVideoRestricted" : "attendeeAudioRestricted"]
}

// Teams' participant restriction options (useGetParticipantRestrictionOptions
// with ECS enableRestrictingAnAttendeeAudio / …Video, isRequestToSpeakEnabled
// and canUnrestrictWithoutRaisedHand, all on): an organizer or presenter
// can Disable or Allow an attendee's mic, and their camera unless they
// joined by phone; none for a presenter whose capabilities are reduced.
// Returns the menu keys in Teams' order (after Mute participant).
export function restrictionOptions(p, viewerManages, meetingBits, presenterLimited) {
    if (!viewerManages || presenterLimited || (p.role || "").toLowerCase() !== "attendee")
        return []
    const out = [restricted(false, meetingBits, p.restrictions) ? "unrestrictAudio" : "restrictAudio"]
    if (!isPstn(p.id || ""))
        out.push(restricted(true, meetingBits, p.restrictions) ? "unrestrictVideo" : "restrictVideo")
    return out
}

// Teams' Edit display name refuses a name with anything but letters,
// digits, Hebrew/Arabic marks and presentation forms, spaces, "_", "(",
// ")" and "-" ("Invalid character"). Where the JS engine lacks Unicode
// property escapes, ASCII punctuation is what's refused.
let nameRefused = null
export function invalidName(name) {
    if (nameRefused === null) {
        try {
            nameRefused = new RegExp("[^\\u0591-\\u07FF\\uFB1D-\\uFDFD\\uFE70-\\uFEFC\\p{L}\\p{N} _()\\-]", "iu")
        } catch (e) {
            nameRefused = /[!-'*-,./:-@[-^`{-~]/
        }
    }
    return nameRefused.test(name || "")
}
