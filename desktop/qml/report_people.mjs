// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Whom a meeting's Report a concern lists (TASK-1356). Teams lists every
// member but you, someone without a name by their id. Node tests:
// desktop/tests/report_people.test.mjs.

/// The meeting's people but you, once each: its chat's `members` ([{mri,
/// name}]) first, then who else is in the call (`roster`, [{id, name,
/// identity_hidden}], where you are "me"); no bots. A name either has is
/// theirs. `hidden`: the meeting hides who they are from you.
export function inMeeting(members, roster, me) {
    const people = [];
    const byId = {};
    for (const p of (members || []).concat(roster || [])) {
        const id = p.id || p.mri || "", key = id.toLowerCase();
        if (!key || key === "me" || key === String(me || "").toLowerCase() || key.startsWith("28:")) continue;
        const name = String(p.name || p.displayName || "").trim();
        if (byId[key]) {
            byId[key].name = byId[key].name || name;
            byId[key].hidden = byId[key].hidden || !!p.identity_hidden;
            continue;
        }
        byId[key] = { id: id, name: name, hidden: !!p.identity_hidden };
        people.push(byId[key]);
    }
    return people;
}

// An id's own part ("8:orgid:3f2a…" is "3f2a…").
function own(id) { return id.slice(id.lastIndexOf(":") + 1); }

const TAG = 8;

// For each of `ids` the start of its own part, as long as it takes to tell
// them all apart; the whole ids where their own parts are the same.
function tags(ids) {
    const parts = ids.map(own);
    const longest = Math.max(0, ...parts.map(p => p.length));
    for (let n = TAG; n < longest + TAG; n += TAG) {
        const cut = parts.map(p => p.slice(0, n));
        if (new Set(cut.map(c => c.toLowerCase())).size === cut.length) return cut;
    }
    return ids;
}

/// `people` as the dialog shows them: each with a `label`, their name.
/// Someone without one is `unknown` ("Unknown user") with the start of
/// their id, so that no two look the same: the wrong one reported would be
/// worse than none. Someone the meeting hides gets no more than the word.
export function labelled(people, unknown) {
    const named = p => String(p.name || "").trim();
    const told = p => !named(p) && !p.hidden && !p.id.startsWith("masked:");
    const nameless = people.filter(told);
    const tag = tags(nameless.map(p => p.id));
    return people.map(p => Object.assign({}, p, {
        label: named(p) || (told(p) ? unknown + " (" + tag[nameless.indexOf(p)] + ")" : unknown)
    }));
}
