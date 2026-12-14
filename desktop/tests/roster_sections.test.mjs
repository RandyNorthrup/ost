// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The meeting People pane's sections and order as Teams builds them
// (TASK-0603). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { compare, sorted, sections, capped, rsvp, notInCall, ROOT_LIMIT, THREAT_LIMIT, AGENT_LIMIT, isPstn, restricted, restrictionOptions, invalidName } from "../qml/roster_sections.mjs";

const p = (id, name, extra) => Object.assign({ id, name }, extra || {});
const names = list => list.map(x => x.name);

test("raised hands by rank, then you, then phone numbers, then by name", () => {
    const people = [
        p("8:orgid:b", "Bea"),
        p("4:+18005550100", "+1 800-555-0100"),
        p("me", "Me", { you: true }),
        p("8:orgid:a", "Al"),
        p("8:orgid:z", "Zed", { hand: true }),
        p("8:orgid:y", "Yan", { hand: true }),
        p("4:+18005550199", "+1 800-555-0199"),
    ];
    const hands = ["8:orgid:y", "8:orgid:z"];
    assert.deepEqual(names(sorted(people, hands, "8:orgid:me")),
        ["Yan", "Zed", "Me", "+1 800-555-0100", "+1 800-555-0199", "Al", "Bea"]);
});

test("your own raised hand ranks by your id in the queue", () => {
    const people = [p("8:orgid:a", "Al", { hand: true }), p("me", "Me", { you: true, hand: true })];
    assert.deepEqual(names(sorted(people, ["8:orgid:self", "8:orgid:a"], "8:orgid:self")), ["Me", "Al"]);
});

test("a hand not in the queue yet goes after ranked hands; a missing name goes last", () => {
    const people = [p("8:orgid:n", ""), p("8:orgid:a", "Al"), p("8:orgid:h", "Hal", { hand: true }), p("8:orgid:r", "Ray", { hand: true })];
    assert.deepEqual(names(sorted(people, ["8:orgid:r"], "")), ["Ray", "Hal", "Al", ""]);
    assert.equal(compare(p("x", ""), p("y", ""), [], ""), 0);
    assert.ok(isPstn("4:+1") && !isPstn("8:orgid:x") && !isPstn(undefined));
});

test("sections in Teams' order, empty ones left out, In this meeting without attendees", () => {
    const out = sections({
        meeting: true,
        people: [p("me", "Me", { you: true, role: "organizer" }), p("8:orgid:b", "Bea", { role: "presenter" })],
        lobby: [p("8:orgid:w", "Wai")],
        invited: [p("8:orgid:b", "Bea", { email: "bea@x.com", rsvp: "accepted" }), p("8:orgid:c", "Cy", { email: "cy@x.com", rsvp: "none" })],
        chatMembers: [p("8:orgid:c", "Cy"), p("8:orgid:d", "Di")],
        suggestions: [p("8:orgid:e", "Eve")],
        selfKey: "8:orgid:me",
    });
    assert.deepEqual(out.map(s => [s.key, s.count]), [["lobby", 1], ["here", 2], ["invited", 1], ["chat", 1], ["suggestions", 1]]);
    // Cy is invited, so not listed again under the chat.
    assert.deepEqual(names(out[3].people), ["Di"]);
});

test("with attendees: Presenters and Attendees; interpreters apart; a group call keeps one list", () => {
    const people = [
        p("me", "Me", { you: true, role: "organizer" }),
        p("8:orgid:a", "Al", { role: "attendee" }),
        p("8:orgid:i", "Ivy", { role: "attendee", interpreter: true }),
    ];
    assert.deepEqual(sections({ meeting: true, people }).map(s => [s.key, s.count]),
        [["presenters", 1], ["attendees", 1], ["interpreters", 1]]);
    const group = sections({ meeting: true, groupCall: true, people: people.slice(0, 2) });
    assert.deepEqual(group.map(s => [s.key, s.count]), [["here", 2]]);
    // An interpreter alone doesn't make the meeting one with attendees.
    assert.deepEqual(sections({ meeting: true, people: [people[0], people[2]] }).map(s => s.key), ["here", "interpreters"]);
});

test("search filters every section; In this meeting stays even with no match", () => {
    const out = sections({
        meeting: true,
        people: [p("me", "Me", { you: true }), p("8:orgid:b", "Bea")],
        chatMembers: [p("8:orgid:d", "Di")],
        match: n => (n || "").toLowerCase().indexOf("zzz") >= 0,
    });
    assert.deepEqual(out.map(s => [s.key, s.count]), [["here", 0]]);
});

test("no not-in-call sections outside meetings, when masked, or Suggestions in a breakout room", () => {
    const base = { people: [p("me", "Me", { you: true })], invited: [p("8:orgid:c", "Cy")], chatMembers: [p("8:orgid:d", "Di")], suggestions: [p("8:orgid:e", "Eve")] };
    assert.deepEqual(sections(Object.assign({ meeting: false }, base)).map(s => s.key), ["here"]);
    assert.deepEqual(sections(Object.assign({ meeting: true, masked: true }, base)).map(s => s.key), ["here"]);
    assert.deepEqual(sections(Object.assign({ meeting: true, breakout: true }, base)).map(s => s.key), ["here", "invited", "chat"]);
});

test("invitees match the call by id or address, once each", () => {
    const taken = new Set(["8:orgid:a", "b@x.com"]);
    const got = notInCall([p("8:orgid:A", "Al"), p("8:orgid:b", "Bea", { email: "B@x.com" }), p("8:orgid:c", "Cy"), p("8:orgid:c", "Cy again"), p("", "No id")], taken);
    assert.deepEqual(names(got), ["Cy"]);
});

test("Agents: meetings only, at most five", () => {
    const agents = Array.from({ length: 7 }, (_, i) => p("28:" + i, "Agent " + i));
    const out = sections({ meeting: true, people: [], agents });
    assert.equal(out.find(s => s.key === "agents").count, AGENT_LIMIT);
    assert.equal(sections({ meeting: false, people: [], agents }).find(s => s.key === "agents"), undefined);
});

test("the main list shows 20 rows then See more; suspected threats 15", () => {
    const many = Array.from({ length: 23 }, (_, i) => p("8:orgid:" + i, "P" + i));
    const c = capped(many);
    assert.equal(c.shown.length, ROOT_LIMIT);
    assert.ok(c.more);
    assert.ok(!capped(many.slice(0, 20)).more);
    assert.equal(capped(many, THREAT_LIMIT).shown.length, 15);
});

test("RSVP answers as Teams words them", () => {
    assert.deepEqual(["accepted", "declined", "tentativelyAccepted", "none", "notResponded", "organizer", "", "odd"].map(rsvp),
        ["accepted", "declined", "tentative", "noResponse", "noResponse", "organizer", "", ""]);
});

test("an attendee's own restriction follows the meeting's", () => {
    // Meeting lets attendees unmute: their own restricted state counts.
    assert.equal(restricted(false, 0, {}), false)
    assert.equal(restricted(false, 0, { attendeeAudioRestricted: "s" }), true)
    // Meeting restricts mics: allowed only by their unrestricted state.
    assert.equal(restricted(false, 1, {}), true)
    assert.equal(restricted(false, 1, { attendeeModalitiesUnrestricted: "s" }), false)
    assert.equal(restricted(true, 1, {}), false)
    assert.equal(restricted(true, 2, { attendeeVideoUnrestricted: "s" }), false)
    assert.equal(restricted(true, 0, { attendeeVideoRestricted: "s" }), true)
})

test("restriction options are for organizers and presenters on attendees", () => {
    const ann = { id: "8:orgid:ann", role: "attendee", restrictions: {} }
    assert.deepEqual(restrictionOptions(ann, true, 0, false), ["restrictAudio", "restrictVideo"])
    assert.deepEqual(restrictionOptions(ann, true, 3, false), ["unrestrictAudio", "unrestrictVideo"])
    assert.deepEqual(restrictionOptions({ ...ann, id: "4:+15550100" }, true, 0, false), ["restrictAudio"])
    assert.deepEqual(restrictionOptions(ann, false, 0, false), [])
    assert.deepEqual(restrictionOptions(ann, true, 0, true), [])
    assert.deepEqual(restrictionOptions({ ...ann, role: "presenter" }, true, 0, false), [])
})

test("a display name takes letters, digits, spaces, _ ( ) -", () => {
    for (const ok of ["Ann Lee", "Ann (Facilities)", "José_2", "李雷", "Ann-Marie", "", "שלום"])
        assert.equal(invalidName(ok), false, ok)
    for (const bad of ["Ann!", "a@b", "Ann.", "x/y", "😀"])
        assert.equal(invalidName(bad), true, bad)
})
