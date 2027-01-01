// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// TASK-0854: every view in Main.qml sits below the top banners and the
// status line (statusBar, under appBanner), so no scroll viewport runs
// under either; nothing anchors to the status line's top, as when it sat
// at the window's bottom and Settings, Calendar and Calls scrolled under
// it. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
// The status line's own block, to its closing brace.
const at = main.indexOf("id: statusBar");
const block = main.slice(at, main.indexOf("\n    }\n", at));

test("views anchor below the status line, which sits under the app banner", () => {
    const tops = [...main.matchAll(/anchors\s*\{[^}]*\btop:\s*([A-Za-z]+)\.bottom/g)].map(m => m[1]);
    assert.ok(tops.filter(t => t === "statusBar").length >= 30, "views below statusBar: " + tops.filter(t => t === "statusBar").length);
    // only the status line itself hangs from the app banner
    assert.equal(tops.filter(t => t === "appBanner").length, 1);
    assert.match(main, /StatusBanner\s*\{\s*id:\s*statusBar\s*anchors\s*\{\s*top:\s*appBanner\.bottom/);
});

test("nothing is anchored to the status line's top, or keeps it at the window's bottom", () => {
    assert.doesNotMatch(main, /statusBar\.top/);
    assert.doesNotMatch(block, /bottom:\s*parent\.bottom/);
});

// Issue #671's dismiss, carried onto the line at the top (#694 had its own
// button on the bottom line): Main's StatusBanner is dismissible and its
// button clears the line through the backend.
test("the status line can be dismissed, through the backend", () => {
    assert.match(block, /\bdismissible:\s*true\b/);
    assert.match(block, /onDismissRequested:\s*backend\.dismissStatus\(\)/);
});

// TASK-1214: Teams' title for an error shows only while the text it came
// with is the one shown (so another status drops it without clearing it).
test("the status line's title belongs to its own text", () => {
    assert.match(block, /\btitle:\s*!backend\.errorsQuiet\s*&&\s*backend\.statusTitleFor\s*===\s*backend\.statusText\s*\?\s*backend\.statusTitle\s*:\s*""/);
});

// TASK-1205: while OST restarts for another account's sign-in the line says
// that alone, not the errors of the requests refused for it (nor, above,
// their title).
test("while OST restarts for another account the status line says only that", () => {
    assert.match(block, /\btext:\s*backend\.errorsQuiet\s*\?\s*backend\.restartStatus\s*:\s*backend\.statusText\n/);
});
