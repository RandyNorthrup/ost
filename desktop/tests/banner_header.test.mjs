// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A banner header's account line (desktop/qml/banner_header.mjs, TASK-0725),
// against Teams desktop 26334.1703.5459.7547's toast on testpc2
// (2026-12-19): `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { accountLine, cut } from "../qml/banner_header.mjs";

test("OST Test 2's header reads as Teams' toast", () => {
    assert.equal(accountLine("ost-test2@scnetsolutions.com", "Secure Coast Network Solutions"), "ost-test2@scnetso... - Secure Coa...");
});

test("short names stay whole, and the cut keeps the first max - 3 characters", () => {
    assert.equal(accountLine("ann@x.io", "Contoso"), "ann@x.io - Contoso");
    assert.equal(cut("12345678901234567890", 20), "12345678901234567890");
    assert.equal(cut("123456789012345678901", 20), "12345678901234567...");
    assert.equal(cut("Contoso Pharma", 13), "Contoso Ph...");
});

test("without an organization only the UPN; without a UPN nothing (the app's name shows)", () => {
    assert.equal(accountLine("ost-test2@scnetsolutions.com", ""), "ost-test2@scnetso...");
    assert.equal(accountLine("", "Secure Coast Network Solutions"), "");
});
