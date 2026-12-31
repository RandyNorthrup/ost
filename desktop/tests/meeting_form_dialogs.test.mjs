// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The meeting form's popups against the table test's lists
// (meeting_form_dialogs.mjs, TASK-0857.03): a popup added to MeetingForm.qml
// that is in no list is red, and so is a listed one that's gone.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { mismatches, popupIds, popupTypes, dialogs, ownFile, nextPr, notDialogs, pressedElsewhere } from "./meeting_form_dialogs.mjs";

const form = readFileSync(new URL("../qml/MeetingForm.qml", import.meta.url), "utf8");

test("every popup of the meeting form is in one list", () => {
    const m = mismatches(form);
    assert.deepEqual(m.unlisted, [], "popups in no list (a dialog: into `dialogs` and the table test)");
    assert.deepEqual(m.gone, [], "listed but not in MeetingForm.qml");
});

test("no popup is in two lists", () => {
    const all = dialogs.concat(Object.keys(ownFile), Object.keys(nextPr), Object.keys(notDialogs));
    assert.deepEqual(all.filter((id, i) => all.indexOf(id) !== i), []);
});

test("a new dialog missing from the lists is red", () => {
    const more = form + "\n    Popup {\n        id: brandNewDialog\n        modal: true\n    }\n";
    assert.ok(mismatches(more).unlisted.includes("brandNewDialog"), "the new popup is reported");
    // (One declared on a single line too.)
    const oneLine = form + "\n    DiscardEventDialog { id: secondDiscard }\n";
    assert.ok(mismatches(oneLine).unlisted.includes("secondDiscard"), "the one-line one too");
});

test("the count: 56 popups today", () => {
    assert.equal(popupIds(form).length, 56);
});

test("every test named in pressedElsewhere exists", () => {
    const missing = pressedElsewhere.filter(e => {
        const [file, fn] = e.test.split(" ");
        const src = readFileSync(new URL(file, import.meta.url), "utf8");
        return !src.includes(`function ${fn}(`);
    });
    assert.deepEqual(missing.map(e => e.test), []);
});

test("every file named in ownFile exists", () => {
    assert.deepEqual(Object.values(ownFile).filter(f => !existsSync(new URL(f, import.meta.url))), []);
});

// The files of desktop/qml whose root object is a popup, directly or
// through another such file: the form's own dialog types.
function popupFileTypes() {
    const dir = new URL("../qml/", import.meta.url);
    const roots = {};
    for (const f of readdirSync(dir).filter(f => /^[A-Z]\w*\.qml$/.test(f))) {
        const body = readFileSync(new URL(f, dir), "utf8").split("\n")
            .filter(l => l.trim() && !/^\s*(\/\/|import\b|pragma\b)/.test(l));
        const m = body.length ? body[0].match(/^([A-Z][\w.]*)\s*\{/) : null;
        if (m) roots[f.slice(0, -4)] = m[1];
    }
    const isPopup = (t, seen = []) => t === "Popup" || t === "Dialog" || t === "FileDialog"
        || (roots[t] !== undefined && seen.indexOf(t) < 0 && isPopup(roots[t], seen.concat([t])));
    return Object.keys(roots).filter(t => isPopup(t));
}

test("every popup type the form uses is in popupTypes", () => {
    const used = [...new Set([...form.matchAll(/^\s*([A-Z]\w*)\s*\{/gm)].map(m => m[1]))];
    const types = popupFileTypes();
    assert.ok(types.includes("MenuPopup") && types.includes("TabAboutDialog"), "the root scan finds the form's popup types");
    assert.deepEqual(used.filter(t => types.includes(t) && !popupTypes.includes(t)), []);
});
