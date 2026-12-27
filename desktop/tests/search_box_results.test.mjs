// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// What Main.qml does with the title bar's search box as the results page
// comes and goes (TASK-0945); tst_title_bar_search_box.qml tests the box
// itself with the same two handlers. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const MAIN = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
function part(from, to) {
    const i = MAIN.indexOf(from);
    assert.ok(i >= 0, from);
    const j = MAIN.indexOf(to, i);
    assert.ok(j > i, to);
    return MAIN.slice(i, j);
}

test("leaving the results page empties the box, whatever has the keyboard", () => {
    const page = part("id: searchHolder", "sourceComponent");
    assert.match(page, /shown: rail\.current === "search"\n/);
    assert.match(page, /onShownChanged: if \(!shown\) titleBar\.leaveResults\(true\)\n/);
});

test("another app's switch leaves a box you type in alone", () => {
    assert.match(MAIN, /if \(current !== "search"\) titleBar\.leaveResults\(false\)\n/);
    assert.equal(MAIN.split("titleBar.leaveResults(").length, 3);
});

test("Back to the results page puts nothing in the box", () => {
    assert.doesNotMatch(part("function navApply(i)", "function navPlace(e)"), /titleBar\./);
});
