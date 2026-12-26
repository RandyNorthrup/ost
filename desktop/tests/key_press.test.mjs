// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A control's Enter, Return or Space acts once a press, only while it is on
// (key_press.mjs, TASK-1095). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { acts } from "../qml/key_press.mjs";

const press = (isAutoRepeat = false) => ({ key: 0x01000004, modifiers: 0, isAutoRepeat });

test("a press acts, a held key's repeats don't", () => {
    assert.equal(acts(press()), true);
    assert.equal(acts(press(true)), false, "Send held down sends once");
    assert.equal(acts(press(true), true), false);
});

test("a control turned off takes no more presses", () => {
    assert.equal(acts(press(), true), true);
    assert.equal(acts(press(), false), false, "turned off after its first press");
    assert.equal(acts(null), false);
});

// MeetingForm's tab stops: each object with `property bool tabStop`, as its
// lines (the object's own, nested objects included).
function stops(text) {
    const lines = text.split("\n"), out = [];
    const indent = l => l.length - l.trimStart().length;
    lines.forEach((l, i) => {
        if (!/^\s*property bool tabStop:/.test(l)) return;
        let j = i - 1;
        while (j >= 0 && !(lines[j].trim() && indent(lines[j]) < indent(l) && lines[j].trimEnd().endsWith("{"))) j--;
        let k = j + 1;
        while (k < lines.length && !(lines[k].trim() === "}" && indent(lines[k]) === indent(lines[j]))) k++;
        out.push({ at: i + 1, head: lines[j].trim(), body: lines.slice(j, k + 1) });
    });
    return out;
}

test("every stop of the meeting form takes its keys through acts()", () => {
    const text = readFileSync(new URL("../qml/MeetingForm.qml", import.meta.url), "utf8");
    const all = stops(text);
    assert.ok(all.length >= 30, `the form's stops: ${all.length}`);
    const wrong = [];
    // (A text field's Return takes what was typed, and its Space types: not
    // a push button's.)
    for (const s of all.filter(s => !/^(TextInput|TextEdit) \{/.test(s.head))) {
        // (Only the stop's own handlers: not a nested object's.)
        const own = s.body.filter(l => l.length - l.trimStart().length === s.body[1].length - s.body[1].trimStart().length);
        const keys = own.filter(l => /Keys\.on(Return|Enter|Space)Pressed:/.test(l));
        const pressed = own.filter(l => /Keys\.onPressed:/.test(l));
        const offable = own.some(l => /property bool enabledState/.test(l));
        for (const l of keys) {
            if (!/KeyPress\.acts\(e[,)]/.test(l)) wrong.push(`${s.at} ${s.head}: ${l.trim()}`);
            else if (offable && !/KeyPress\.acts\(e, \w+\.enabledState\)/.test(l)) wrong.push(`${s.at} ${s.head}: not off when off: ${l.trim()}`);
        }
        for (const l of pressed) if (!/root\.pressKey\(e,|KeyPress\.acts\(e|root\.tabStep|Qt\.Key_Tab/.test(l)) wrong.push(`${s.at} ${s.head}: ${l.trim()}`);
    }
    assert.deepEqual(wrong, []);
    // root.pressKey (the stops with a Keys.onPressed) goes through it too.
    const pk = text.slice(text.indexOf("    function pressKey(e, act) {"), text.indexOf("    function requestClose()"));
    assert.match(pk, /if \(KeyPress\.acts\(e\)\) act\(\)/);
});
