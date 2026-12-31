// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A test file that makes a folder in the system's temporary folder removes
// it again. /tmp is memory on many systems, and two of these files left
// theirs there on every run until it was full (TASK-1390). A QML test can't
// remove a file: it writes into the folder its runner gives it and removes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

test("each test file that makes a temporary folder removes it", () => {
  const here = new URL("./", import.meta.url);
  const makes = readdirSync(here)
    .filter((f) => f.endsWith(".test.mjs"))
    .map((f) => [f, readFileSync(new URL(f, here), "utf8")])
    .filter(([, text]) => /= mkdtempSync\(|\(mkdtempSync\(/.test(text));
  assert.ok(makes.length >= 10, `only ${makes.length} found: the pattern no longer fits`);
  const leaves = makes.filter(([, text]) => !/\brmSync\([^;]*recursive: true/.test(text));
  assert.deepEqual(leaves.map(([f]) => f), []);
});

test("each QML test that writes a file writes it where its runner clears up", () => {
  const here = new URL("./", import.meta.url);
  const writes = readdirSync(here)
    .filter((f) => /^tst_.*\.qml$/.test(f))
    .map((f) => [f, readFileSync(new URL(f, here), "utf8")])
    .filter(([, text]) => /\.saveToFile\(/.test(text));
  assert.ok(writes.length >= 1, "none found: the pattern no longer fits");
  const elsewhere = writes.filter(([, text]) => !text.includes("StandardPaths.TempLocation"));
  assert.deepEqual(elsewhere.map(([f]) => f), []);
});
