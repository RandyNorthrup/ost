// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as O from "../qml/online_default.mjs";

test("a new event with nobody invited has no Teams meeting; with someone, it has one", () => {
    for (const byDefault of [true, null]) {
        assert.equal(O.atOpen({ byDefault, invited: 0 }), false, String(byDefault));
        assert.equal(O.atOpen({ byDefault, invited: 2 }), true, String(byDefault));
    }
    // ("Add online meeting to all meetings" off: never on by itself.)
    assert.equal(O.atOpen({ byDefault: false, invited: 2 }), false);
});

test("the switch follows the people invited until it is changed by hand", () => {
    const s = { byDefault: true, explicit: false, joinUrl: "" };
    let online = O.atOpen({ byDefault: true, invited: 0 });
    online = O.afterInvites(Object.assign({}, s, { invited: 1, online }));
    assert.equal(online, true, "one added");
    online = O.afterInvites(Object.assign({}, s, { invited: 0, online }));
    assert.equal(online, false, "removed again");
    // Changed by hand: it stays as set.
    assert.equal(O.afterInvites(Object.assign({}, s, { explicit: true, invited: 1, online: false })), false);
    assert.equal(O.afterInvites(Object.assign({}, s, { explicit: true, invited: 0, online: true })), true);
    // An event that has its meeting keeps it when the last person goes.
    assert.equal(O.afterInvites(Object.assign({}, s, { joinUrl: "https://teams.microsoft.com/l/meetup-join/x", invited: 0, online: true })), true);
    // Setting off: as it was.
    assert.equal(O.afterInvites({ byDefault: false, explicit: false, invited: 3, joinUrl: "", online: false }), false);
});

test("the form opens a new event with the rule, not always on", () => {
    // (Red drill: before TASK-1016 reset() and openNew() left online true
    // for every new event.)
    const qml = readFileSync(new URL("../qml/MeetingForm.qml", import.meta.url), "utf8");
    const open = qml.slice(qml.indexOf("    function openNew("), qml.indexOf("    function openVirtualAppointment("));
    assert.match(open, /OnlineDefault\.atOpen\(/);
    assert.match(qml, /OnlineDefault\.afterInvites\(/);
    assert.match(qml, /onlineExplicit = true/);
});
