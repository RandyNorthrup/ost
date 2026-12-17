// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Two always-on Shortcuts with the same key in one window are ambiguous to
// Qt: neither fires (activatedAmbiguously), so the key silently does
// nothing. Main.qml had Ctrl+Alt+Z twice, and Clear all filters never ran
// (TASK-0594). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

/// The keys bound more than once by Shortcuts with no `enabled:` condition
/// (a conditional pair, such as Shift+Esc in the chat list or Activity,
/// can't both be on).
export function ambiguous(qml) {
    const seen = new Map();
    const twice = [];
    qml.split("\n").forEach((line, i) => {
        const m = /\bShortcut\s*\{.*\bsequence:\s*"([^"]+)"/.exec(line);
        if (!m || /\benabled:/.test(line)) return;
        if (seen.has(m[1])) twice.push(`${m[1]} (lines ${seen.get(m[1])} and ${i + 1})`);
        else seen.set(m[1], i + 1);
    });
    return twice;
}

test("Main.qml binds no key twice with always-on Shortcuts", () => {
    assert.deepEqual(ambiguous(readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8")), []);
});

test("the check finds a key bound twice, not a conditional pair", () => {
    const qml = [
        'Shortcut { sequence: "Ctrl+Alt+Z"; onActivated: chatList.clearFilters() }',
        'Shortcut { sequence: "Shift+Esc"; enabled: chatList.visible; onActivated: a() }',
        'Shortcut { sequence: "Shift+Esc"; enabled: activityView.visible; onActivated: b() }',
        'Shortcut { sequence: "Ctrl+Alt+Z"; onActivated: { rail.current = "chat"; chatList.clearFilters() } }',
    ].join("\n");
    assert.deepEqual(ambiguous(qml), ["Ctrl+Alt+Z (lines 1 and 4)"]);
});
