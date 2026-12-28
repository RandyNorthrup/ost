// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Endless animations and repeating timers don't run on behind a hidden item
// (TASK-1230). An animation or a Timer has no `parent`: written in its
// `running`, the bare name is looked up in the component and gives the parent
// of the component's root, so a hidden loading skeleton pulsed on. Each one
// reads its item by id instead, and an endless animation always reads whether
// something shows (`.visible`) or is open (`.opened`): a state alone ("it's
// loading") stays true behind another page. tst_hidden_animations.qml runs the
// views this was found in. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const dir = new URL("../qml/", import.meta.url);

/// The source with its comments blanked (same length, same lines).
const code = s => s
    .replace(/\/\*[\s\S]*?\*\//g, c => c.replace(/[^\n]/g, " "))
    .replace(/(^|[ \t{;}])\/\/[^\n]*/gm, (c, before) => before + " ".repeat(c.length - before.length));

/// An object's own text, from its "{" on: its children's blocks left out.
function own(s, open) {
    let depth = 0, text = "";
    for (let i = open; i < s.length; i++) {
        if (s[i] === "{") depth++;
        else if (s[i] === "}") { if (--depth === 0) break; }
        else if (depth === 1) text += s[i];
    }
    return text;
}

/// Every endless animation and repeating Timer of a source:
/// { line, type, endless, running } (running: null when code starts it).
function runners(source) {
    const s = code(source), found = [];
    for (const m of s.matchAll(/\b([A-Z]\w*)(?:\s+on\s+[\w.]+)?\s*\{/g)) {
        if (!/^(?:\w*Animation|\w*Animator|Timer)$/.test(m[1])) continue;
        const text = own(s, m.index + m[0].length - 1);
        const endless = /\bloops\s*:\s*(?:\w+\.Infinite|-1)/.test(text);
        if (!endless && !(m[1] === "Timer" && /\brepeat\s*:\s*(?!false)/.test(text))) continue;
        const running = /\brunning\s*:\s*([^;\n]*)/.exec(text);
        found.push({ line: s.slice(0, m.index).split("\n").length, type: m[1], endless, running: running ? running[1].trim() : null });
    }
    return found;
}

/// What is wrong with one of them, or "".
function wrong(r) {
    if (r.running !== null && /(?<![\w.])parent\b/.test(r.running)) return "reads a bare parent";
    if (r.endless && r.running === "true") return "always runs";
    if (r.endless && r.running === null) return "has no running";
    if (r.endless && !/\w\.(?:visible|opened)\b/.test(r.running)) return "doesn't read whether it shows";
    return "";
}

test("no endless animation or repeating timer reads a bare parent, and every endless animation reads whether it shows", () => {
    const bad = [];
    let animations = 0, timers = 0;
    for (const f of readdirSync(dir).filter(f => f.endsWith(".qml"))) {
        for (const r of runners(readFileSync(new URL(f, dir), "utf8"))) {
            if (r.endless) animations++; else timers++;
            if (wrong(r)) bad.push(`${f}:${r.line} ${r.type} ${wrong(r)} (running: ${r.running})`);
        }
    }
    assert.deepEqual(bad, []);
    // (The reader finds them at all.)
    assert.ok(animations >= 10, `only ${animations} endless animations found`);
    assert.ok(timers >= 50, `only ${timers} repeating timers found`);
});

test("the reader sees each wrong form, and passes the right one", () => {
    const of = s => runners(s).map(wrong);
    assert.deepEqual(of("SequentialAnimation on opacity { running: parent.visible; loops: Animation.Infinite; NumberAnimation { to: 1 } }"), ["reads a bare parent"]);
    assert.deepEqual(of("RotationAnimator on rotation {\n from: 0\n loops: Animation.Infinite\n running: root.on && parent.visible\n}"), ["reads a bare parent"]);
    assert.deepEqual(of("Timer { interval: 100; repeat: true; running: parent.visible }"), ["reads a bare parent"]);
    assert.deepEqual(of("NumberAnimation on x { running: true; loops: Animation.Infinite }"), ["always runs"]);
    assert.deepEqual(of("NumberAnimation on x { loops: Animation.Infinite; running: true }"), ["always runs"]);
    assert.deepEqual(of("NumberAnimation on x { loops: Animation.Infinite }"), ["has no running"]);
    assert.deepEqual(of("NumberAnimation on x { running: bar.parent.visible; loops: Animation.Infinite }"), [""]);
    assert.deepEqual(of("NumberAnimation on x { running: root.loading; loops: Animation.Infinite }"), ["doesn't read whether it shows"]);
    assert.deepEqual(of("NumberAnimation on x { running: root.loading && root.opened; loops: Animation.Infinite }"), [""]);
    assert.deepEqual(of("Timer { interval: 100; repeat: true; running: root.loading }"), [""]);
    assert.deepEqual(of("// NumberAnimation on x { running: parent.visible; loops: Animation.Infinite }"), []);
    assert.deepEqual(of("NumberAnimation on x { running: parent.visible; to: 1 }"), []);
});
