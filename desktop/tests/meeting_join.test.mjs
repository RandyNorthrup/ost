// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { joinThread } from "../qml/meeting_join.mjs";

test("a meeting's join link names its chat thread", () => {
    assert.equal(joinThread("https://teams.microsoft.com/l/meetup-join/19%3ameeting_MmRmOWRm%40thread.v2/0?context=%7b%22Tid%22%3a%22x%22%7d"),
        "19:meeting_MmRmOWRm@thread.v2");
    // A channel meeting's: its channel.
    assert.equal(joinThread("https://teams.microsoft.com/l/meetup-join/19%3aabc%40thread.tacv2/1700000000123?context=%7b%7d"), "19:abc@thread.tacv2");
});

test("anything else names no thread", () => {
    assert.equal(joinThread(""), "");
    assert.equal(joinThread(undefined), "");
    assert.equal(joinThread("https://teams.microsoft.com/meet/247095079127960?p=x"), "");
    assert.equal(joinThread("https://teams.microsoft.com/l/meetup-join/%E0%A4%A/0"), "");
    assert.equal(joinThread("https://teams.microsoft.com/l/meetup-join/8%3aorgid%3ax/0"), "");
    assert.equal(joinThread("https://teams.microsoft.com/l/meetup-join/19%3ax%2fy%40thread.v2/0"), "");
});
