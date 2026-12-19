// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Presence kinds and statuses, the tables Presence.qml uses for every view
// (TASK-0590). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { KINDS, kind, status, activity } from "../qml/presence.mjs";

test("badge kinds, as Teams draws them, in any case", () => {
    const want = {
        Available: "available", AvailableIdle: "available",
        Away: "away", BeRightBack: "away",
        Busy: "busy", BusyIdle: "busy", InACall: "busy", InAMeeting: "busy", InAConferenceCall: "busy",
        DoNotDisturb: "dnd", Presenting: "dnd", Focusing: "dnd", UrgentInterruptionsOnly: "dnd",
        OutOfOffice: "oof", Offline: "offline", blocked: "blocked",
        PresenceUnknown: "unknown", OffWork: "unknown", "": "unknown", Whatever: "unknown",
    };
    for (const [p, k] of Object.entries(want)) {
        assert.equal(kind(p), k, p);
        assert.equal(kind(p.toUpperCase()), k, p.toUpperCase());
        assert.equal(KINDS[p.toLowerCase()] || "unknown", k, `KINDS[${p.toLowerCase()}]`);
    }
    assert.equal(kind(null), "unknown");
    assert.equal(kind(undefined), "unknown");
});

test("a table never answers with an inherited property", () => {
    for (const p of ["constructor", "toString", "__proto__", "hasOwnProperty"]) {
        assert.equal(kind(p), "unknown", p);
        assert.equal(KINDS[p], undefined, p);
        assert.equal(status(p), "", p);
        assert.equal(activity(p), "", p);
    }
    assert.ok(Object.isFrozen(KINDS));
});

test("statuses: idle is the status, a call or meeting is Busy, off work or unknown is Offline", () => {
    const want = {
        Available: "Available", AvailableIdle: "Available", Away: "Away", BeRightBack: "BeRightBack",
        Busy: "Busy", BusyIdle: "Busy", InACall: "Busy", InAMeeting: "Busy", DoNotDisturb: "DoNotDisturb",
        Offline: "Offline", OffWork: "Offline", PresenceUnknown: "Offline",
        // (No status of their own: the view decides.)
        Presenting: "", OutOfOffice: "", Focusing: "", "": "",
    };
    for (const [p, s] of Object.entries(want)) assert.equal(status(p), s, p);
    assert.equal(status("berightback"), "BeRightBack");
});

test("call activities Teams names on their own", () => {
    assert.equal(activity("InACall"), "InACall");
    assert.equal(activity("InAConferenceCall"), "InAConferenceCall");
    assert.equal(activity("InAMeeting"), "InAMeeting");
    assert.equal(activity("Presenting"), "Presenting");
    assert.equal(activity("Available"), "");
    assert.equal(activity(""), "");
});

test("your status line, as Teams' me control words it", async () => {
    const { selfStatus } = await import("../qml/presence.mjs");
    const s = (availability, activity, extra) => selfStatus({ availability, activity, ...extra });
    assert.deepEqual(s("Available", "Available"), { word: "Available", outOfOffice: false });
    assert.deepEqual(s("Busy", "InACall"), { word: "InACall", outOfOffice: false });
    assert.deepEqual(s("Busy", "InAConferenceCall"), { word: "InACall", outOfOffice: false });
    assert.deepEqual(s("Busy", "InAMeeting"), { word: "InAMeeting", outOfOffice: false });
    assert.deepEqual(s("DoNotDisturb", "Presenting"), { word: "Presenting", outOfOffice: false });
    assert.deepEqual(s("Away", "Away"), { word: "Away", outOfOffice: false });
    assert.deepEqual(s("AvailableIdle", "Inactive"), { word: "Away", outOfOffice: false });
    assert.deepEqual(s("Offline", "OffWork"), { word: "Offline", outOfOffice: false });
    assert.deepEqual(s("BeRightBack", "BeRightBack"), { word: "BeRightBack", outOfOffice: false });
    // Focus time under Do not disturb is Focusing, unless presenting.
    assert.deepEqual(s("DoNotDisturb", "DoNotDisturb", { focus: true }), { word: "Focusing", outOfOffice: false });
    assert.deepEqual(s("DoNotDisturb", "Presenting", { focus: true }), { word: "Presenting", outOfOffice: false });
    assert.deepEqual(s("Available", "Available", { focus: true }), { word: "Available", outOfOffice: false });
    // Out of office: beside a status of its own, else on its own.
    assert.deepEqual(s("Busy", "InACall", { outOfOffice: true }), { word: "InACall", outOfOffice: true });
    assert.deepEqual(s("Available", "Available", { outOfOffice: true }), { word: "Available", outOfOffice: true });
    assert.deepEqual(s("Away", "Away", { outOfOffice: true }), { word: "OutOfOffice", outOfOffice: false });
    assert.deepEqual(s("Offline", "OffWork", { outOfOffice: true }), { word: "OutOfOffice", outOfOffice: false });
    assert.deepEqual(s("Offline", "OutOfOffice", { outOfOffice: false }), { word: "Unknown", outOfOffice: false });
    // No activity: the availability.
    assert.deepEqual(s("DoNotDisturb", ""), { word: "DoNotDisturb", outOfOffice: false });
    assert.deepEqual(selfStatus(null), { word: "Unknown", outOfOffice: false });
});

test("Teams' availability order decides whether a picked status shows", async () => {
    const { rank, pickShows } = await import("../qml/presence.mjs");
    const order = ["Available", "Busy", "InAMeeting", "InACall", "DoNotDisturb", "BeRightBack", "Away", "Offline"];
    order.forEach((p, i) => assert.equal(rank(p), i, p));
    assert.equal(rank("whatever"), -1);
    // Outside calls only a less available status takes over...
    assert.equal(pickShows({ availability: "Away", activity: "Away" }, "Available", false), false);
    assert.equal(pickShows({ availability: "Busy", activity: "InAMeeting" }, "Busy", false), false);
    assert.equal(pickShows({ availability: "Busy", activity: "InAMeeting" }, "DoNotDisturb", false), true);
    assert.equal(pickShows({ availability: "Available", activity: "Available" }, "Away", false), true);
    // ...in a call any does; unknown states don't hold anything back.
    assert.equal(pickShows({ availability: "Busy", activity: "InACall" }, "Available", true), true);
    assert.equal(pickShows({}, "Available", false), true);
});
