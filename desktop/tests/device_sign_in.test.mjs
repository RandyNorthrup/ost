// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The sign-in in the user's own browser (desktop/qml/device_sign_in.mjs;
// issue #402). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { view } from "../qml/device_sign_in.mjs";

test("no browser sign-in shows no card", () => {
    for (const j of ["", null, undefined, "{", "[]", "{}", '{"state":"done"}']) {
        assert.equal(view(j), null, String(j));
    }
});

test("while the code is being fetched, nothing to press but Sign in here instead", () => {
    const v = view('{"state":"starting"}');
    assert.equal(v.step, "starting");
    assert.equal(v.primary, "");
    assert.equal(v.copy, false);
});

test("waiting: the code to copy and Microsoft's page to open", () => {
    const v = view(JSON.stringify({ state: "waiting", code: "BXL8FME22", url: "https://login.microsoft.com/device" }));
    assert.equal(v.code, "BXL8FME22");
    assert.equal(v.url, "https://login.microsoft.com/device");
    assert.equal(v.primary, "open");
    assert.equal(v.copy, true);
    // Only an https page is opened.
    const w = view(JSON.stringify({ state: "waiting", code: "X", url: "file:///etc/passwd" }));
    assert.equal(w.url, "");
    assert.equal(w.primary, "");
});

test("a failure says why, and offers Try again unless the organization blocks it", () => {
    for (const f of ["declined", "expired", "failed"]) {
        const v = view(JSON.stringify({ state: "failed", failure: f, detail: "AADSTS70000: The user declined." }));
        assert.equal(v.failure, f);
        assert.equal(v.primary, "retry");
        assert.equal(v.code, "");
    }
    const b = view('{"state":"failed","failure":"blocked"}');
    assert.equal(b.failure, "blocked");
    assert.equal(b.primary, "");
    // An unknown failure reads as a plain failure.
    assert.equal(view('{"state":"failed","failure":"odd"}').failure, "failed");
});
