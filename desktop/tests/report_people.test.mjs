// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Whom a meeting's Report a concern lists, and how someone without a name
// is shown there (TASK-1356).
import test from "node:test";
import assert from "node:assert/strict";
import { inMeeting, labelled } from "../qml/report_people.mjs";

const ANN = "8:orgid:0a11aaaa-0000-4000-8000-000000000001";
const X = "8:orgid:3f2a9c1e-0000-4000-8000-000000000002";
const Y = "8:orgid:77b0d4e2-0000-4000-8000-000000000003";
const labels = people => labelled(people, "Unknown user").map(p => p.label);

test("the chat's members, then who else is in the call, once each and never you or a bot", () => {
    const people = inMeeting(
        [{ mri: ANN, name: "Ann" }, { mri: X, name: "" }, { mri: "8:orgid:ME", name: "Me" }, { mri: "28:bot", name: "Bot" }],
        [{ id: "me", name: "Me" }, { id: X.toUpperCase(), name: "" }, { id: Y, name: "" }, { id: "", name: "nobody" }],
        "8:orgid:me");
    assert.deepEqual(people.map(p => [p.id, p.name]), [[ANN, "Ann"], [X, ""], [Y, ""]]);
    assert.deepEqual(inMeeting(null, undefined, undefined), []);
});

test("a name the chat's list doesn't have comes from the call's, and the other way round", () => {
    assert.equal(inMeeting([{ mri: X, name: "" }], [{ id: X, name: "Xan" }], "").at(0).name, "Xan");
    assert.equal(inMeeting([{ mri: X, name: "Xan" }], [{ id: X, name: "" }], "").at(0).name, "Xan");
});

test("two people without a name are told apart, by as much of their ids as it takes", () => {
    assert.deepEqual(labels([{ id: ANN, name: "Ann" }, { id: X, name: " " }, { id: Y, name: "" }]),
        ["Ann", "Unknown user (3f2a9c1e)", "Unknown user (77b0d4e2)"]);
    // The same start, and the same own part in two kinds of id.
    assert.deepEqual(labels([{ id: "8:orgid:3f2a9c1e-0001", name: "" }, { id: "8:orgid:3F2A9C1E-0002", name: "" }]),
        ["Unknown user (3f2a9c1e-0001)", "Unknown user (3F2A9C1E-0002)"]);
    assert.deepEqual(labels([{ id: "8:orgid:3f2a", name: "" }, { id: "8:teamsvisitor:3f2a", name: "" }]),
        ["Unknown user (8:orgid:3f2a)", "Unknown user (8:teamsvisitor:3f2a)"]);
});

test("someone the meeting hides shows no part of their id", () => {
    assert.deepEqual(labels([{ id: X, name: "", hidden: true }, { id: "masked:0123456789abcdef", name: "" }, { id: Y, name: "Attendee", hidden: true }]),
        ["Unknown user", "Unknown user", "Attendee"]);
    assert.equal(inMeeting([], [{ id: X, name: "Attendee", identity_hidden: true }], "").at(0).hidden, true);
});
