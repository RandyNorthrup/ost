// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A new meeting's Options pane values and its "not set" notice
// (desktop/qml/new_meeting_options.mjs, TASK-1091). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as O from "../qml/new_meeting_options.mjs";

const tr = { lobby: "Who can bypass the lobby?", record: "Record and transcribe automatically" };

test("each lobby pick is the option's value", () => {
    assert.equal(O.lobbyValue("Only organizers and co-organizers"), "OrganizerOnly");
    assert.equal(O.lobbyValue("People who were invited"), "InvitedUsers");
    assert.equal(O.lobbyValue("People in my org"), "EveryoneInCompanyExcludingGuests");
    assert.equal(O.lobbyValue("People in my org and guests"), "EveryoneInCompany");
    assert.equal(O.lobbyValue("People in my org, trusted orgs, and guests"), "EveryoneInSameAndFederatedCompany");
    assert.equal(O.lobbyValue("Everyone"), "Everyone");
    assert.equal(O.lobbyValue("nope"), "");
});

test("each recording pick is the option's value, and the organization's default sends nothing", () => {
    assert.equal(O.recordValue("Record and transcribe"), "AutoRecordingAndTranscription");
    assert.equal(O.recordValue("Transcribe only"), "AutoTranscriptionOnly");
    assert.equal(O.recordValue("Record only"), "AutoRecordingOnly");
    assert.equal(O.recordValue("Off"), "Off");
    assert.equal(O.recordValue(O.ORG_DEFAULT), "");
    assert.equal(O.lobbyValue(O.ORG_DEFAULT), "");
});

const J = "https://teams.microsoft.com/l/meetup-join/A";
const picks = { AutoAdmittedUsers: "OrganizerOnly", AutoRecordAndTranscribeMode: "AutoRecordingAndTranscription" };
const seen = { AutoAdmittedUsers: "EveryoneInCompany", AutoRecordAndTranscribeMode: "Off" };
const answer = (failed, extra) => Object.assign({ joinUrl: J, subject: "Plan", picks, failed, seen, error: failed.length ? "500" : "" }, extra || {});

test("the options not set, by the pane's names, with only their picks", () => {
    const lines = O.noticeAfter([], answer(["AutoAdmittedUsers", "AutoRecordAndTranscribeMode"]), "", tr);
    assert.equal(lines.length, 1);
    assert.equal(lines[0].options, "\u201cWho can bypass the lobby?\u201d, \u201cRecord and transcribe automatically\u201d");
    const one = O.noticeAfter([], answer(["AutoAdmittedUsers"]), "", tr)[0];
    // (The line holds no picks: a Try again names its meeting only, the
    // backend sets what is still kept for it.)
    assert.deepEqual(one, { joinUrl: J, subject: "Plan", state: "failed", options: "\u201cWho can bypass the lobby?\u201d", lobby: true });
    assert.deepEqual(O.retryArgs(one), { joinUrl: J, subject: "Plan" });
    // All set: nothing said.
    assert.deepEqual(O.noticeAfter([], answer([]), "", tr), []);
    assert.deepEqual(O.noticeAfter([], null, "", tr), []);
});

test("a line says whether the lobby pick is among those not set", () => {
    assert.equal(O.noticeAfter([], answer(["AutoAdmittedUsers", "AutoRecordAndTranscribeMode"]), "", tr)[0].lobby, true);
    assert.equal(O.noticeAfter([], answer(["AutoRecordAndTranscribeMode"]), "", tr)[0].lobby, false);
    // (An error with no failed list: every pick, the lobby's too.)
    assert.equal(O.noticeAfter([], answer([], { error: "" }), "boom", tr)[0].lobby, true);
});

test("one line per meeting, in place; set at last, it goes", () => {
    const other = { joinUrl: "B", subject: "Other", state: "failed", options: "x" };
    let lines = O.noticeAfter([other], answer(["AutoAdmittedUsers"]), "", tr);
    lines = O.noticeAfter(lines, answer(["AutoRecordAndTranscribeMode"]), "", tr);
    assert.deepEqual(lines.map(l => [l.joinUrl, l.options]), [["B", "x"], [J, "\u201cRecord and transcribe automatically\u201d"]]);
    lines = O.noticeAfter(lines, answer([]), "", tr);
    assert.deepEqual(lines, [other]);
});

test("gone or changed: said, nothing to try again", () => {
    const failed = O.noticeAfter([], answer(["AutoAdmittedUsers"]), "", tr);
    const gone = O.noticeAfter(failed, answer(["AutoAdmittedUsers"], { gone: true }), "", tr);
    assert.equal(gone.length, 1);
    assert.equal(gone[0].state, "gone");
    assert.equal(O.retryArgs(gone[0]), null);
    const changed = O.noticeAfter(failed, answer(["AutoAdmittedUsers"], { changed: true }), "", tr);
    assert.equal(changed[0].state, "changed");
    assert.equal(O.retryArgs(changed[0]), null);
});

test("a Try again refused outright is ready again; one being tried isn't sent twice", () => {
    const lines = O.noticeAfter([], answer(["AutoAdmittedUsers"]), "", tr).map(l => Object.assign({}, l, { state: "retrying" }));
    assert.equal(O.retryArgs(lines[0]), null);
    const back = O.noticeAfter(lines, {}, "No meeting options to set", tr);
    assert.equal(back[0].state, "failed");
    assert.deepEqual(O.noticeAfter(lines, {}, "", tr), lines);
});

test("the picks an answer says weren't set (the notice's and an open dialog's)", () => {
    const picks = { AutoAdmittedUsers: "OrganizerOnly", AutoRecordingEnabled: true };
    assert.deepEqual(O.notSetNames({ picks, failed: [] }, ""), []);
    assert.deepEqual(O.notSetNames({ picks, failed: ["AutoRecordingEnabled"] }, ""), ["AutoRecordingEnabled"]);
    assert.deepEqual(O.notSetNames({ picks }, "Meeting options: 503"), ["AutoAdmittedUsers", "AutoRecordingEnabled"]);
    assert.deepEqual(O.notSetNames({ picks, gone: true }, ""), ["AutoAdmittedUsers", "AutoRecordingEnabled"]);
    assert.deepEqual(O.notSetNames({ picks, changed: true }, ""), ["AutoAdmittedUsers", "AutoRecordingEnabled"]);
    assert.deepEqual(O.notSetNames(null, ""), []);
});

test("an event made without a Teams meeting: said once, final, nothing to try again", () => {
    const lines = O.noticeAfter([], answer(["AutoAdmittedUsers"], { joinUrl: "", error: "The new event has no Teams meeting" }), "", tr);
    assert.equal(lines.length, 1);
    assert.equal(lines[0].state, "noTeams");
    assert.equal(lines[0].subject, "Plan");
    assert.equal(O.retryArgs(lines[0]), null);
    // (A Try again refused outright still only puts the tried lines back.)
    assert.deepEqual(O.noticeAfter(lines, {}, "busy", tr), lines);
});

// TASK-1091 (fourth review of #954): a Try again that finds nothing kept
// (set since, or never kept: OST can't tell): the line says only that,
// without Try again.
test("nothing kept any more at a Try again: said as nothing left, nothing to try", () => {
    const failed = O.noticeAfter([], answer(["AutoAdmittedUsers"]), "", tr);
    const left = O.noticeAfter(failed, { joinUrl: J, nothingLeft: true, failed: [], retry: true }, "", tr);
    assert.equal(left.length, 1);
    assert.equal(left[0].state, "nothingLeft");
    assert.equal(left[0].subject, "Plan", "the line's subject kept");
    assert.equal(O.retryArgs(left[0]), null);
});

// TASK-1094: the pane shows what the meeting made at More options has.
test("a value's entry in the lists, and the default only for none", () => {
    assert.equal(O.lobbyLabel("EveryoneInCompany"), "People in my org and guests");
    assert.equal(O.recordLabel("Off"), "Off");
    for (const value of ["OrganizerOnly", "InvitedUsers", "Everyone"])
        assert.equal(O.lobbyValue(O.lobbyLabel(value)), value);
    for (const value of ["AutoRecordingOnly", "AutoTranscriptionOnly"])
        assert.equal(O.recordValue(O.recordLabel(value)), value);
    for (const none of ["", undefined]) {
        assert.equal(O.lobbyLabel(none), O.ORG_DEFAULT);
        assert.equal(O.recordLabel(none), O.ORG_DEFAULT);
    }
    // One the lists don't have isn't said as the default.
    assert.equal(O.lobbyLabel("SomeNewValue"), "SomeNewValue");
});

// TASK-1094: what is applied in the whole dialog goes along to another
// place's meeting, people too.
test("an option's value is whom a people picker names, else its value", () => {
    const ann = { mri: "8:orgid:ann", upn: "ann@example.test", objectId: "ann", tenantId: "t" };
    for (const type of ["PeopleSelection", "PresenterSelection"]) {
        assert.deepEqual(O.optionValue({ type, selectedPeople: [{ ...ann, displayName: "Ann" }] }), [ann]);
        assert.deepEqual(O.optionValue({ type }), [], "nobody");
    }
    assert.equal(O.optionValue({ type: "List", currentValue: "Everyone" }), "Everyone");
    assert.equal(O.optionValue({ type: "Boolean", currentValue: false }), false);
});

test("two values are the same: people whatever their order", () => {
    const a = { mri: "8:orgid:A" }, b = { mri: "8:orgid:b", upn: "b@example.test" };
    assert.ok(O.sameValue([a, b], [{ mri: "8:orgid:b" }, { mri: "8:orgid:a" }]));
    assert.ok(!O.sameValue([a, b], [a]));
    assert.ok(O.sameValue([], []));
    assert.ok(O.sameValue("Off", "Off") && O.sameValue(false, false));
    assert.ok(!O.sameValue(false, true) && !O.sameValue([a], undefined) && !O.sameValue(undefined, "Off"));
});
