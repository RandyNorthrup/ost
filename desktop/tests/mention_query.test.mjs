// Teams 26304's @ query rule (desktop/qml/mention_query.mjs, TASK-0430,
// TASK-0437), with the steps measured key by key in Teams on winpc.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as Q from "../qml/mention_query.mjs";

// Types `text` one key at a time, keeping the picker open while a query is
// found (as the editor does), and returns whether one was found per key.
function steps(text) {
    let openAt = -1;
    const out = [];
    for (let i = 1; i <= text.length; i++) {
        const f = Q.find(text.slice(0, i), openAt);
        openAt = f ? f.at : -1;
        out.push(!!f);
    }
    return out;
}

test("an @ at a word start, maybe behind punctuation, starts a query", () => {
    assert.deepEqual(Q.find("@", -1), { at: 0, query: "", following: false });
    assert.deepEqual(Q.find("hi @OST", -1), { at: 3, query: "OST", following: false });
    assert.deepEqual(Q.find("x (@OST", -1), { at: 3, query: "OST", following: false });
    assert.equal(Q.find("a@b", -1), null);
    assert.equal(Q.find("mail me at x@y", -1), null);
    // Only the current line counts.
    assert.equal(Q.find("@OST\nnext", -1), null);
    assert.deepEqual(Q.find("first\u2029@O", -1), { at: 6, query: "O", following: false });
});

test("the @ must be within the last 4 words unless the picker follows it", () => {
    assert.ok(Q.find("@a b c d", -1));
    assert.equal(Q.find("@a b c d e", -1), null);
    // Open: it follows what's typed, any length.
    assert.deepEqual(Q.find("@a b c d e", 0), { at: 0, query: "a b c d e", following: true });
    // Typed key by key, the picker stays with "@OST test channel 2 xy".
    assert.ok(steps("@OST test channel 2 xy").every(x => x));
});

test("an @ inside an open query doesn't start a new one", () => {
    const f = Q.find("x (@OST a@O", 3);
    assert.equal(f.at, 3);
    assert.equal(f.following, true);
});

test("the add-people limits: over 12 characters or more than 2 parts", () => {
    // (The compose box closes the picker from the key after: Teams closes
    // it at the 13th z and at "@zz zz z".)
    assert.equal(Q.pastAddPeopleLimit("@" + "z".repeat(11)), false);
    assert.equal(Q.pastAddPeopleLimit("@" + "z".repeat(12)), true);
    assert.equal(Q.pastAddPeopleLimit("@zz zz"), false);
    assert.equal(Q.pastAddPeopleLimit("@zz zz "), true);
});
