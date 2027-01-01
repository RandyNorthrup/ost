// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// One monitor's work area and a window's gaps in it
// (desktop/qml/work_area.mjs, TASK-1251).

import { test } from "node:test";
import assert from "node:assert/strict";
import { gapInside, isOn, monitorWorkArea } from "../qml/work_area.mjs";

// Two monitors side by side; what Qt says of the whole desktop is on both.
const all = { desktopAvailableWidth: 3520, desktopAvailableHeight: 1080 };
const left = { name: "DP-1", virtualX: 0, virtualY: 0, width: 1600, height: 900, ...all };
const right = { name: "DP-2", virtualX: 1600, virtualY: 0, width: 1920, height: 1080, ...all };

test("a monitor's work area is what the tool says of that monitor", () => {
    const areas = { "DP-1": { x: 48, y: 30, width: 1552, height: 824 }, "DP-2": { x: 1600, y: 36, width: 1920, height: 1004 }, "": { x: -1920, y: -200, width: 1920, height: 1034 } };
    const tool = { workArea: name => areas[name] };
    assert.deepEqual(monitorWorkArea(tool, left), areas["DP-1"]);
    assert.deepEqual(monitorWorkArea(tool, right), areas["DP-2"]);
    assert.deepEqual(monitorWorkArea(tool, null), areas[""], "without a monitor: the window's own");
});

test("where the tool doesn't know, it is the whole monitor", () => {
    for (const tool of [null, { workArea: () => undefined }, { workArea: () => ({ x: 0, y: 0, width: 0, height: 0 }) }]) {
        assert.deepEqual(monitorWorkArea(tool, left), { x: 0, y: 0, width: 1600, height: 900 });
        assert.deepEqual(monitorWorkArea(tool, right), { x: 1600, y: 0, width: 1920, height: 1080 });
        // A monitor that was unplugged has no size left.
        for (const gone of [null, { name: "", virtualX: 0, virtualY: 0, width: 0, height: 0 }])
            assert.deepEqual(monitorWorkArea(tool, gone), { x: 0, y: 0, width: 1920, height: 1080 });
    }
});

test("a gap leaves the window inside", () => {
    assert.equal(gapInside(35, 600), 35);
    assert.equal(gapInside(-1, 600), 0);
    assert.equal(gapInside(700, 600), 600);
    // (A window larger than the monitor.)
    assert.equal(gapInside(35, -100), 0);
});

test("a point is on the monitor it's shown on", () => {
    for (const [screen, x, y, on] of [
        [left, 0, 0, true], [left, 1599, 899, true], [left, 1600, 500, false], [left, 800, 900, false], [left, -1, 10, false], [left, 10, -1, false],
        [right, 1600, 0, true], [right, 3519, 1079, true], [right, 1599, 500, false], [right, 3520, 500, false],
        [null, 0, 0, false], [{ name: "", virtualX: 0, virtualY: 0, width: 0, height: 0 }, 0, 0, false],
    ])
        assert.equal(isOn(screen, x, y), on, `${screen && screen.name} ${x},${y}`);
});
