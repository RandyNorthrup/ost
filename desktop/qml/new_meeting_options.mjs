// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A new meeting's Options pane (MeetingForm.qml, TASK-1091): the values its
// dropdowns send, as the meeting's options name them (MeetingOptionsDialog's
// AutoAdmittedUsers and AutoRecordAndTranscribeMode), and what the calendar
// says when the new meeting's answer names options that weren't set.
// Node's tests: desktop/tests/new_meeting_options.test.mjs.

/// The first entry of both lists, picked until the person picks a value:
/// it names no value, and while it is picked nothing is sent, so the
/// meeting keeps whatever the organization's policy gives it. Teams'
/// own form reads the made meeting's options and shows those; this pane
/// has no meeting to read before More options makes it, so until then it
/// claims no value (TASK-1091, TASK-1094).
export const ORG_DEFAULT = "Organization default";

const LOBBY = {
    "Only organizers and co-organizers": "OrganizerOnly",
    "People who were invited": "InvitedUsers",
    "People in my org": "EveryoneInCompanyExcludingGuests",
    "People in my org and guests": "EveryoneInCompany",
    "People in my org, trusted orgs, and guests": "EveryoneInSameAndFederatedCompany",
    "Everyone": "Everyone",
};

const RECORD = {
    "Record and transcribe": "AutoRecordingAndTranscription",
    "Transcribe only": "AutoTranscriptionOnly",
    "Record only": "AutoRecordingOnly",
    "Off": "Off",
};

/// "Who can bypass the lobby?"'s pick as AutoAdmittedUsers' value; ""
/// (nothing to send) for the organization's default.
export function lobbyValue(label) {
    return LOBBY[label] || "";
}

/// "Record and transcribe automatically"'s pick as
/// AutoRecordAndTranscribeMode's value; "" (nothing to send) for the
/// organization's default. "Off" is a pick like any other and is sent.
export function recordValue(label) {
    return RECORD[label] || "";
}

const labelOf = (list, value) =>
    Object.keys(list).find((k) => list[k] === value) || value || ORG_DEFAULT;

/// The two lists' entry for a value: the organization's default for none,
/// a value neither list has as the service names it.
export function lobbyLabel(value) {
    return labelOf(LOBBY, value);
}
export function recordLabel(value) {
    return labelOf(RECORD, value);
}

/// A meeting option's value: whom a people picker names, as its Apply sends
/// them, else its `currentValue`.
export function optionValue(o) {
    if (o.type !== "PeopleSelection" && o.type !== "PresenterSelection") return o.currentValue;
    return (o.selectedPeople || []).map((p) => ({ mri: p.mri, upn: p.upn, objectId: p.objectId, tenantId: p.tenantId }));
}

/// Whether two values of an option are the same: people by who they are, in
/// any order.
export function sameValue(a, b) {
    const who = (people) => people.map((p) => String(p.mri).toLowerCase()).sort().join();
    return Array.isArray(a) && Array.isArray(b) ? who(a) === who(b) : a === b;
}

/// The options' names as the pane shows them, `tr` the translator
/// (qsTr's strings, passed in).
export function optionLabel(name, tr) {
    if (name === "AutoAdmittedUsers") return tr.lobby;
    if (name === "AutoRecordAndTranscribeMode") return tr.record;
    return name;
}

/// The calendar's notice after a new meeting's options answer (its
/// "newMeetingOptions" set or a "retryMeetingOptions" Try again;
/// `error` the answer's error): one line per meeting, by its join link,
/// in place. Every option set: the meeting's line goes. Some not set: a
/// "failed" line naming them, with Try again; the line holds no picks: a
/// Try again names the meeting, and the backend sets what is still kept
/// for it then. Nothing kept any more: a "nothingLeft" line (OST can't
/// tell whether they were set since, or never kept: it says only that,
/// and stays until closed). The meeting gone, or its options changed since: a
/// "gone" or "changed" line, no Try again.
/// An answer that names no meeting (a Try again refused outright): the
/// lines being tried again are back to "failed". One with picks not set
/// and no meeting link (the event was made without a Teams meeting): a
/// "noTeams" line, final, no Try again (there's no meeting to set).
export function noticeAfter(lines, answer, error, tr) {
    const a = answer || {};
    const key = a.joinUrl || "";
    const failed = Array.isArray(a.failed) ? a.failed : [];
    if (!key && !failed.length) {
        if (!error) return lines;
        return lines.map(l => l.state === "retrying" ? Object.assign({}, l, { state: "failed" }) : l);
    }
    if (!key) return lines.concat([{ state: "noTeams", joinUrl: "", subject: a.subject || "", options: "" }]);
    let line = null;
    if (a.gone) line = { state: "gone" };
    else if (a.changed) line = { state: "changed" };
    else if (a.nothingLeft) line = { state: "nothingLeft" };
    else if (failed.length || error) {
        const names = notSetNames(a, error);
        // (lobby: the lobby pick is among them; until it's set, the
        // organization's lobby setting applies, and the line says so.)
        line = { state: "failed", options: names.map(n => "\u201c" + optionLabel(n, tr) + "\u201d").join(", "), lobby: names.indexOf("AutoAdmittedUsers") >= 0 };
    }
    const was = lines.find(l => l.joinUrl === key);
    if (line) line = Object.assign({ joinUrl: key, subject: a.subject || (was && was.subject) || "", options: "" }, line);
    const at = key ? lines.findIndex(l => l.joinUrl === key) : -1;
    if (at < 0) return line ? lines.concat([line]) : lines;
    const out = lines.slice();
    if (line) out[at] = line; else out.splice(at, 1);
    return out;
}

/// The picks an answer says weren't set (none when all were): the
/// failed ones, or all of them when the meeting is gone, was changed
/// meanwhile, or the answer is an error. (The notice's line and an open
/// options dialog name the same ones.)
export function notSetNames(answer, error) {
    const a = answer || {};
    const failed = Array.isArray(a.failed) ? a.failed : [];
    if (failed.length) return failed;
    return (a.gone || a.changed || error) ? Object.keys(a.picks || {}) : [];
}

/// A line's Try again: the args of the calendar's "retryMeetingOptions",
/// its meeting only (the backend sets what is still kept for it); null
/// when the line has nothing to try.
export function retryArgs(line) {
    if (!line || line.state !== "failed" || !line.joinUrl) return null;
    return { joinUrl: line.joinUrl, subject: line.subject };
}
