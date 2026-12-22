// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Calendar > Meet now's buttons (desktop/qml/meet_now.js, TASK-0976), with
// Node's own test runner: `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/meet_now.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { start, getLink, name });", { out: lib });
const { start, getLink, name } = lib;

const LINK = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a%40thread.v2/0?context=x";
const plain = v => JSON.parse(JSON.stringify(v));

test("Start after Get a link to share joins that meeting, by the name it was made with", () => {
    const panel = { link: LINK, linkSubject: "Weekly sync", busy: false };
    assert.deepEqual(plain(start(panel, "Weekly sync")), { op: "meetNowStart", args: { joinUrl: LINK, subject: "Weekly sync" } });
    // (Teams starts the event it made, named by its subject: a name typed
    // after the link doesn't make another meeting or rename it.)
    assert.deepEqual(plain(start(panel, "Renamed")), { op: "meetNowStart", args: { joinUrl: LINK, subject: "Weekly sync" } });
});

test("Start without a link makes one meeting, and nothing while a request is on its way", () => {
    const panel = { link: "", linkSubject: "", busy: false };
    assert.deepEqual(plain(start(panel, "  Standup ")), { op: "meetNow", args: { subject: "Standup", start: true } });
    assert.deepEqual(plain(start({ ...panel, busy: true }, "Standup")), {});
    assert.deepEqual(plain(start(panel, "   ")), { op: "meetNow", args: { subject: "Meeting", start: true } });
});

test("Get a link to share makes a link once; then it copies that link", () => {
    const panel = { link: "", linkSubject: "", busy: false };
    assert.deepEqual(plain(getLink(panel, "Sync")), { op: "meetNow", args: { subject: "Sync", start: false } });
    assert.deepEqual(plain(getLink({ ...panel, busy: true }, "Sync")), {});
    assert.deepEqual(plain(getLink({ link: LINK, linkSubject: "Sync", busy: true }, "Sync")), { copy: LINK });
    assert.equal(name(undefined), "Meeting");
});
