// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The profile card's "is this card the open person's?" check
// (desktop/qml/profile_card.mjs, review H7a): `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { cardFor } from "../qml/profile_card.mjs";

const A = "8:orgid:aaaaaaaa-0000-0000-0000-000000000001";
const B = "8:orgid:bbbbbbbb-0000-0000-0000-000000000002";

test("the card loaded for the open person is used", () => {
    const json = JSON.stringify({ id: A.slice(8), for: A, displayName: "A" });
    assert.equal(cardFor(json, A).displayName, "A");
});

test("a late card for the person opened before is not (H7a)", () => {
    // A's answer arrives after B's card opened: B's chat, call and quick
    // message must not go to A.
    const late = JSON.stringify({ id: A.slice(8), for: A, displayName: "A" });
    const c = cardFor(late, B);
    assert.equal(c.id, undefined);
    assert.equal(c.loading, true);
});

test("a card without its person, or unreadable JSON, is loading", () => {
    assert.deepEqual(cardFor(JSON.stringify({ id: B.slice(8), displayName: "B" }), B), { loading: true });
    assert.deepEqual(cardFor("{", B), { loading: true });
    assert.deepEqual(cardFor("", B), { loading: true });
    assert.deepEqual(cardFor("[]", B), { loading: true });
    assert.deepEqual(cardFor(JSON.stringify({ for: "" }), ""), { loading: true });
});

test("an error card for the open person is shown as its error", () => {
    const c = cardFor(JSON.stringify({ id: "x", for: "x", error: "Not found" }), "x");
    assert.equal(c.error, "Not found");
});
