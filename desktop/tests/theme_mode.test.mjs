// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (p) => readFileSync(new URL(p, import.meta.url), "utf8");

// tst_theme_mode.qml tests the window theme's mode with Main.qml's own
// bindings, copied: they must stay the same lines (TASK-0666).
test("tst_theme_mode.qml binds the window theme as Main.qml does", () => {
  const main = read("../qml/Main.qml");
  const block = main.split(/\n    Theme \{\n        id: theme\n/)[1]?.split(/\n    \}\n/)[0];
  assert.ok(block, "Main.qml's window Theme { id: theme ... }");
  const lines = block.split("\n").map((l) => l.trim()).filter((l) => /^(forced|mode|dark|classic|highContrast):/.test(l));
  assert.deepEqual(lines.map((l) => l.split(":")[0]), ["forced", "mode", "dark", "classic", "highContrast"]);
  const test = read("./tst_theme_mode.qml");
  for (const l of lines) assert.ok(test.includes("        " + l + "\n"), `tst_theme_mode.qml lacks Main.qml's line: ${l}`);
});

test("Theme.qml declares forced and mode, and no Theme instance redeclares them", () => {
  assert.match(read("../qml/Theme.qml"), /\n    property string forced: ""\n    property string mode: ""\n/);
  assert.doesNotMatch(read("../qml/Main.qml"), /property string (forced|mode)\b/);
});
