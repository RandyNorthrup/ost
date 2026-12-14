// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Dialog overlays (TASK-0806): Teams dims the window behind a dialog with
// Fluent v9's colorBackgroundOverlay, blackAlpha[40] (rgba(0, 0, 0, 0.4)) in
// light and blackAlpha[50] (rgba(0, 0, 0, 0.5)) in High contrast
// (packages/tokens/src/alias/highContrastColor.ts), so the window stays
// visible behind it. No dialog's Overlay.modal may hide the window with an
// opaque black. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const QML = new URL("../qml/", import.meta.url).pathname;
function qmlFiles(dir) {
    return readdirSync(dir).flatMap(n => {
        const p = join(dir, n);
        return statSync(p).isDirectory() ? qmlFiles(p) : n.endsWith(".qml") ? [p] : [];
    });
}
// Every Overlay.modal's colour expression, with where it is.
const overlays = qmlFiles(QML).flatMap(p => {
    const src = readFileSync(p, "utf8");
    return [...src.matchAll(/Overlay\.modal:\s*Rectangle\s*\{\s*color:\s*([^}\n]*?)\s*\}/g)].map(m => ({
        file: p.slice(QML.length),
        line: src.slice(0, m.index).split("\n").length,
        color: m[1],
    }));
});

// An opaque black, however it's written.
const OPAQUE_BLACK = [
    /"#000000"/i, /"#ff000000"/i, /"#000"/, /"black"/i,
    /Qt\.rgba\(\s*0\s*,\s*0\s*,\s*0\s*,\s*1(\.0*)?\s*\)/,
];

test("the dialogs' overlays are found", () => {
    assert.ok(overlays.length >= 100, `found ${overlays.length}`);
});

test("no dialog overlay hides the window with an opaque black", () => {
    const bad = overlays.filter(o => OPAQUE_BLACK.some(re => re.test(o.color)));
    assert.deepEqual(bad.map(o => `${o.file}:${o.line} ${o.color}`), []);
});

test("High contrast overlays through hc() use Teams' 40% / 50% black", () => {
    const hc = overlays.filter(o => /\.hc\(/.test(o.color));
    assert.ok(hc.length >= 26, `found ${hc.length}`);
    for (const o of hc)
        assert.match(o.color, /\.hc\("#66000000",\s*"#80000000"\)/, `${o.file}:${o.line}`);
});

test("the opaque-black check catches each spelling", () => {
    for (const c of ['theme.hc("#66000000", "#000000")', '"#FF000000"', '"black"', "Qt.rgba(0, 0, 0, 1)", "Qt.rgba(0,0,0,1.0)"])
        assert.ok(OPAQUE_BLACK.some(re => re.test(c)), c);
    for (const c of ['theme.hc("#66000000", "#80000000")', "Qt.rgba(0, 0, 0, 0.4)", '"transparent"', "Qt.rgba(37 / 255, 36 / 255, 36 / 255, 0.75)"])
        assert.ok(!OPAQUE_BLACK.some(re => re.test(c)), c);
});
