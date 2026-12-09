// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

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

test("a chat's members match where a word of the name or address starts, at most 5 (TASK-0441)", () => {
    // Teams on winpc, 1:1 with OST Test 2 (2026-12-01): "@c", "@co", "@o",
    // "@ost" and "@2" all list OST Test 2.
    const two = [{ mri: "a", name: "OST Test 2", mail: "ost-test2@scnetsolutions.com" }];
    for (const q of ["", "c", "co", "o", "ost", "2", "Test", "scnet"]) assert.equal(Q.chatMembers(two, q).length, 1, q);
    for (const q of ["est", "x", "netsol"]) assert.equal(Q.chatMembers(two, q).length, 0, q);
    // Accents don't count.
    assert.equal(Q.chatMembers([{ mri: "b", name: "Zoë Ångström", mail: "" }], "ang").length, 1);
    // Names first, then addresses; each once; 5 at most.
    const many = ["Ann Bee", "Bo Cat", "Cy Ann", "Di Eve", "Ed Fox", "Flo Gee", "Gus Ann"]
        .map((n, i) => ({ mri: "m" + i, name: n, mail: n.split(" ")[0].toLowerCase() + "@x.com" }));
    assert.deepEqual(Q.chatMembers(many, "a").map(m => m.name), ["Ann Bee", "Cy Ann", "Gus Ann"]);
    assert.deepEqual(Q.chatMembers(many, "b").map(m => m.name), ["Ann Bee", "Bo Cat"]);
    assert.deepEqual(Q.chatMembers(many, "x").map(m => m.name), ["Ann Bee", "Bo Cat", "Cy Ann", "Di Eve", "Ed Fox"]);
    assert.equal(Q.chatMembers(many, "").length, 5);
});

// A box's text with its mention links: "[href|text]" marks a link's
// characters, "~" a word joiner.
function box(spec) {
    const chars = [], hrefs = [];
    for (const m of spec.matchAll(/\[([^|\]]+)\|([^\]]*)\]|([^[]+)/g)) {
        const text = m[3] !== undefined ? m[3] : m[2];
        for (const c of text) { chars.push(c === "~" ? "⁠" : c); hrefs.push(m[3] !== undefined ? "" : m[1]); }
    }
    const back = pos => { let i = pos; while (i > 0 && chars[i - 1] === "⁠") i--; return i; };
    const bs = (pos, keep) => Q.mentionBackspace(i => chars[i], i => hrefs[i] || "", back(pos), pos, chars.length, keep);
    const after = (pos, keep) => { const c = bs(pos, keep); return c && chars.slice(0, c.from).concat(chars.slice(c.to)).join("").replace(/⁠/g, "~"); };
    return { bs, after, length: chars.length };
}

test("Backspace after a pick takes its last word, and the joiner with the last one (TASK-0446, TASK-0449)", () => {
    // Teams on winpc (2026-12-02): "r @OST Test 3" picked, then Backspace:
    // "r OST Test~", "r OST~", "r " (the joiners go with the last word).
    let b = box("r [p|OST Test 3]~");
    assert.equal(b.after(b.length, false), "r OST Test~");
    b = box("r [p|OST Test]~");
    assert.equal(b.after(b.length, false), "r OST~");
    b = box("r [p|OST]~");
    assert.equal(b.after(b.length, false), "r ");
    // A bot's joiner stays (its command menu keeps to it, TASK-0445).
    b = box("x [b|Forms]~");
    assert.equal(b.after(b.length, true), "x ~");
    // Text after the joiner: an ordinary Backspace.
    b = box("r [p|OST]~ y");
    assert.equal(b.bs(b.length, false), null);
    // A caret inside the word takes the whole word (the joiner is past the
    // caret, so it stays).
    b = box("[t|OST Team]~");
    assert.equal(b.after(6, false), "OST~");
});
