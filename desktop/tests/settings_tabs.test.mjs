// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The Settings pages list's keys (desktop/qml/settings_tabs.mjs, TASK-0681),
// as Teams desktop 26334.1703.5459.7547 moved its focus on testpc2
// (2026-12-19, CDP): `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { tabKeyTarget } from "../qml/settings_tabs.mjs";

// Teams' 13 tabs: General ... Recognition, About Teams last.
const N = 13;

test("Down and Up move one page and wrap at both ends", () => {
    // From Notifications and activity (3): Down to Accounts and orgs, Down to Privacy.
    assert.equal(tabKeyTarget("down", 3, N), 4);
    assert.equal(tabKeyTarget("down", 4, N), 5);
    // About Teams Down goes to General; General Up to About Teams.
    assert.equal(tabKeyTarget("down", N - 1, N), 0);
    assert.equal(tabKeyTarget("up", 0, N), N - 1);
});

test("Home and End go to the first and the last page", () => {
    assert.equal(tabKeyTarget("end", 5, N), N - 1);
    assert.equal(tabKeyTarget("home", 5, N), 0);
});

test("other keys, and an empty list, move nothing", () => {
    assert.equal(tabKeyTarget("left", 3, N), -1);
    assert.equal(tabKeyTarget("down", 0, 0), -1);
    // A focus that isn't on a page yet starts from the nearest end.
    assert.equal(tabKeyTarget("down", -1, N), 1);
    assert.equal(tabKeyTarget("up", N + 4, N), N - 2);
});
