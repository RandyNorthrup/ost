// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The calendar's and Theme's local-date rules (desktop/qml/local_date.mjs,
// TASK-0463) in several time zones: each zone's own run of
// local_date_cases.mjs, a fresh Node with TZ set (a zone is read once per
// process). Los Angeles, Berlin and Sydney are the DST cases'; the others
// are a zone ahead of UTC without DST, UTC, and one far west.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const CASES = fileURLToPath(new URL("./local_date_cases.mjs", import.meta.url));
const ZONES = ["America/Los_Angeles", "Europe/Berlin", "Australia/Sydney", "Asia/Kolkata", "UTC", "Pacific/Honolulu"];

for (const tz of ZONES) {
    test(`local dates hold in ${tz}`, () => {
        const r = spawnSync(process.execPath, [CASES], { env: { ...process.env, TZ: tz }, encoding: "utf8" });
        assert.equal(r.status, 0, `${tz}:\n${r.stdout}${r.stderr}`);
        assert.match(r.stdout, new RegExp(`^ok ${tz}`));
    });
}

test("the zones really differ (the runs aren't all in one zone)", () => {
    const offsets = new Set(ZONES.map(tz => spawnSync(process.execPath,
        ["-e", "process.stdout.write(String(new Date(2026, 0, 15).getTimezoneOffset()))"],
        { env: { ...process.env, TZ: tz }, encoding: "utf8" }).stdout));
    assert.equal(offsets.size, ZONES.length);
});
