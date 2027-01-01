// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// QML opens no connection of its own (desktop/src/netguard.cpp), so an
// editor shows an emoji's or a sticker's picture only when it has an
// `ostPicture(url)` that hands over the engine's cached copy. What OST
// itself copied pastes into every rich editor with its pictures, so each of
// them needs one; without it the pasted emoji is a gap. This reads the
// app's QML for editors that take rich text: a TextEdit or TextArea whose
// textFormat isn't plain and that isn't always read-only.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { mask, objects, childProps, lineOf } from "./qml_text_format.mjs";

// The rich editors in a QML file: { id, line, asks } each, `asks` being
// what its own ostPicture returns ("" without one).
export function richEditors(raw) {
    if (!/\b(?:TextEdit|TextArea) \{/.test(raw)) return [];
    const src = mask(raw, true);
    const m = mask(raw);
    const all = objects(src, m).filter((o) => /^(?:\w+\.)?(?:TextEdit|TextArea)$/.test(o.type));
    return all.flatMap((o) => {
        const props = Object.fromEntries(childProps(src, m, o.open, o.close).map((p) => [p.name, p.value]));
        const format = props.textFormat || "TextEdit.PlainText";
        if (/^\w+\.PlainText$/.test(format) || props.readOnly === "true") return [];
        const own = src.slice(o.open, o.close);
        const asks = /function ostPicture\(url\) \{ return ([^}]*?) \}/.exec(own);
        return [{ id: props.id || "", line: lineOf(raw, o.typeAt), asks: asks ? asks[1] : "" }];
    });
}

test("every editor that takes rich text asks the engine for its pictures", () => {
    const dir = new URL("../qml/", import.meta.url);
    const found = readdirSync(dir)
        .filter((f) => f.endsWith(".qml"))
        .sort()
        .flatMap((f) => richEditors(readFileSync(new URL(f, dir), "utf8")).map((e) => ({ file: f, ...e })));
    // (The message box, and the six that take the same emoji by a paste.)
    assert.ok(found.length >= 7, `only ${found.length} found`);
    const without = found.filter((e) => !/^(?:root\.app|Backends\.core)\.boxPicture\(url\)$/.test(e.asks));
    assert.deepEqual(
        without.map((e) => `${e.file}:${e.line}: ${e.id} shows a gap for a pasted emoji: give it ostPicture(url)`),
        [],
    );
});

test("which editors count", () => {
    const ids = (qml) => richEditors(qml).map((e) => `${e.id}=${e.asks}`);
    assert.deepEqual(ids("Item { TextEdit { id: a; textFormat: TextEdit.RichText } }"), ["a="]);
    assert.deepEqual(ids("Item { C.TextArea { id: b; textFormat: root.rich ? TextEdit.RichText : TextEdit.PlainText } }"), ["b="]);
    assert.deepEqual(ids("Item { TextEdit { id: c; textFormat: TextEdit.RichText; readOnly: true } }"), []);
    assert.deepEqual(ids("Item { TextEdit { id: d } TextEdit { id: e; textFormat: TextEdit.PlainText } }"), []);
    assert.deepEqual(
        ids("Item { TextEdit { id: f; textFormat: TextEdit.RichText\nfunction ostPicture(url) { return Backends.core.boxPicture(url) } } }"),
        ["f=Backends.core.boxPicture(url)"],
    );
});
