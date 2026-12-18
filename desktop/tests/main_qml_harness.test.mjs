// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The test harness's QML stays out of Main.qml (TASK-0589): its timers,
// connections, state and loaders live in HarnessTimers.qml and
// HarnessTests.qml, which only test-harness builds have and make
// (desktop/build.rs, docs/desktop.md "Test harness"), so a release build
// makes none of them. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = rel => readFileSync(new URL(rel, import.meta.url), "utf8");
const main = read("../qml/Main.qml");
const buildRs = read("../build.rs");

/// The launch flags Main.qml itself may read, each a line of product code
/// (not a block of its own), with why it stays. Every other flag is the
/// harness's and is read in HarnessTimers.qml or HarnessTests.qml.
const inlineFlags = new Map([
    ["--size=", "the window's first size (a capture's)"],
    ["--media-gate-log", "the media gate script's own logging"],
    ["--theme=", "the theme a capture is made in"],
    ["--tray", "the tray icon in a run with arguments"],
    ["--autostart", "Auto-start's launch: Open application in background keeps the window in the tray"],
    ["--assume-focused", "the backend's windowActive offscreen"],
    ["--call-window=", "the call window's size, as it's made"],
    ["--view=", "the rail's first app, as it's made"],
    ["--new-chat", "the new chat form open at start"],
    ["--no-lazy-preload", "the idle preload timer's own switch"],
    ["--preload-log", "the idle preload timer's log line"],
]);

/// Main.qml without its comments (a flag named in a comment is no read).
const code = main
    .split("\n")
    .map(l => l.replace(/^\s*\/\/.*$/, "").replace(/\s\/\/ .*$/, ""))
    .join("\n");

/// The lines where a pattern is found.
const where = re =>
    code
        .split("\n")
        .map((l, i) => (re.test(l) ? `Main.qml:${i + 1}: ${l.trim().slice(0, 120)}` : ""))
        .filter(Boolean);

test("Main.qml reads no launch flag but its few inline ones", () => {
    const flags = [...new Set([...code.matchAll(/["'`](--[a-z0-9][a-z0-9-]*=?)/g)].map(m => m[1]))];
    const harness = flags.filter(f => !inlineFlags.has(f));
    assert.deepEqual(harness, [], "a harness flag's block goes in its own HarnessMode_<flag>.qml (or HarnessTests.qml for a test file's loader), not Main.qml");
});

test("Main.qml declares no --*-test or --*-check block", () => {
    assert.deepEqual(where(/--[a-z0-9-]+-(test|check)\b/), []);
});

test("Main.qml declares no *ForTest function, KeyTyper or harness file loader", () => {
    assert.deepEqual(where(/\bfunction\s+\w+ForTests?\s*\(/), [], "a test helper goes in HarnessTimers.qml");
    assert.deepEqual(where(/\bKeyTyper\s*\{/), [], "the harness's key typers live in HarnessTimers.qml");
    const harnessFiles = [...buildRs.matchAll(/"qml\/(\w+\.qml)"/g)]
        .map(m => m[1])
        .filter(f => buildRs.indexOf(`"qml/${f}"`) > buildRs.indexOf("let harness_qml"));
    assert.ok(harnessFiles.includes("HarnessTimers.qml") && harnessFiles.includes("HarnessTests.qml"), "both are harness-only in build.rs");
    // Main.qml names a harness file only to create the two harness objects.
    const named = harnessFiles.filter(f => code.includes(`"${f}"`));
    assert.deepEqual(named.sort(), ["HarnessTests.qml", "HarnessTimers.qml"]);
    for (const f of named) {
        const uses = where(new RegExp(`"${f.replace(".", "\\.")}"`));
        assert.equal(uses.length, 1, `${f} is named once`);
        assert.match(uses[0], /backend\.testHarness\(\)|createHarness\(/, `${f} is made only in a test-harness build`);
    }
});

test("the harness objects are made only in a test-harness build", () => {
    for (const p of ["harnessTimers", "harnessTests"]) {
        const m = code.match(new RegExp(`readonly property QtObject ${p}: ([^\\n]*(?:\\n\\s+&&[^\\n]*)?)`));
        assert.ok(m, `Main.qml declares ${p}`);
        assert.match(m[1], /^backend\.testHarness\(\)/, `${p} is gated on backend.testHarness()`);
    }
});
