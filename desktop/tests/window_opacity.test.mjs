// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// OST's windows are opaque (Randy 2026-12-16: a compositor that blends an ARGB window over what's
// behind it, as Smithay's does on his MacBook Air, shows the desktop through any pixel OST draws
// below full alpha; Teams' windows are opaque). A static check over the sources:
//  - every Window / ApplicationWindow's `color` is opaque: no "transparent", no #AARRGGBB below
//    FF, no Qt.rgba / Qt.hsla below 1, no Qt.alpha; a theme colour it names (theme.surface,
//    th.menu, ...) is defined in Theme.qml from opaque values only. Only the windows listed in
//    SEE_THROUGH below draw over the desktop on purpose;
//  - nothing asks for an alpha buffer for every window (QQuickWindow::setDefaultAlphaBuffer,
//    QSurfaceFormat::setAlphaBufferSize above 0, QSG_ / QT_WAYLAND_ environment that does).
// What a window's frame really holds is measured live by the overlap scan's window grab
// (OverlapScan.qml windowAlpha, src/native.cpp ost_item_window_alpha).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const here = path.dirname(new URL(import.meta.url).pathname);
const qmlDir = path.join(here, "..", "qml");
const srcDir = path.join(here, "..", "src");

// The windows that are see-through by design, as Teams' own are: overlays drawn over the
// desktop or over another app, whose empty parts must show what's under them.
export const SEE_THROUGH = Object.freeze({
    "AnnotationOverlay.qml": "the annotation board laid over a shared screen",
    "CallMonitorSuggestion.qml": "a floating card with a shadow margin around it",
    "NotificationBanners.qml": "toast banners stacked in a screen corner, with shadows",
    "ShareBorder.qml": "the red frame around a shared screen or window",
    "SharingControlBar.qml": "the floating sharing bar over the shared screen",
});

/** Each Window / ApplicationWindow object in a QML file: { line, color } (its own `color:`
 * expression, or null when it sets none: Qt's default, opaque white). */
export function windowsIn(source) {
    const lines = source.split("\n"), out = [];
    for (let i = 0; i < lines.length; i++) {
        if (!/^\s*(Window|ApplicationWindow)\s*\{/.test(lines[i])) continue;
        let depth = 0, color = null;
        for (let j = i; j < lines.length; j++) {
            const l = lines[j].replace(/\/\/.*$/, "").replace(/"(?:[^"\\]|\\.)*"/g, s => s.replace(/[{}]/g, ""));
            if (depth === 1 && color === null) {
                const m = /^\s*color:\s*(.+?)\s*;?\s*$/.exec(lines[j].replace(/\/\/.*$/, ""));
                if (m && j > i) color = m[1];
            }
            depth += (l.match(/\{/g) || []).length - (l.match(/\}/g) || []).length;
            if (depth <= 0) break;
        }
        out.push({ line: i + 1, color });
    }
    return out;
}

/** The see-through parts of a colour expression's literals ([] when they're all opaque). */
export function translucentLiterals(expr) {
    const bad = [];
    if (/"transparent"|'transparent'/.test(expr)) bad.push("transparent");
    for (const m of expr.matchAll(/["']#([0-9a-fA-F]{8})["']/g)) if (m[1].slice(0, 2).toLowerCase() !== "ff") bad.push("#" + m[1]);
    for (const m of expr.matchAll(/["']#([0-9a-fA-F]{4})["']/g)) if (m[1][0].toLowerCase() !== "f") bad.push("#" + m[1]);
    for (const m of expr.matchAll(/Qt\.(rgba|hsla|hsva)\(([^)]*)\)/g)) {
        const a = Number(m[2].split(",").pop());
        if (!(a >= 1)) bad.push(m[0]);
    }
    if (/Qt\.alpha\(|Qt\.tint\(/.test(expr)) bad.push("Qt.alpha/Qt.tint");
    return bad;
}

/** Theme.qml's colour properties: name -> its definition. */
function themeColors() {
    const out = {};
    const src = fs.readFileSync(path.join(qmlDir, "Theme.qml"), "utf8");
    for (const m of src.matchAll(/property color (\w+):\s*(.+)$/gm)) out[m[1]] = m[2].replace(/\/\/.*$/, "");
    return out;
}

test("a window's colour expression: transparent and alpha literals are caught, opaque ones aren't", () => {
    assert.deepEqual(translucentLiterals('"transparent"'), ["transparent"]);
    assert.deepEqual(translucentLiterals('"#80FFFFFF"'), ["#80FFFFFF"]);
    assert.deepEqual(translucentLiterals('Qt.rgba(1, 1, 1, 0.9)'), ["Qt.rgba(1, 1, 1, 0.9)"]);
    assert.deepEqual(translucentLiterals('pick("#FFFFFF", "#1F1F1F", "#000000")'), []);
    assert.deepEqual(translucentLiterals('"#FFF5F5F5"'), []);
    assert.deepEqual(windowsIn('Window {\n    id: w\n    color: "transparent"\n    Rectangle { color: "red" }\n}\n'), [{ line: 1, color: '"transparent"' }]);
    assert.deepEqual(windowsIn('ApplicationWindow {\n    Item { color: "#000" }\n}\n'), [{ line: 1, color: null }]);
});

test("every window OST opens is opaque, but the overlays that draw over the desktop on purpose", () => {
    const theme = themeColors();
    const found = [], seeThrough = new Set();
    for (const f of fs.readdirSync(qmlDir).filter(f => f.endsWith(".qml"))) {
        for (const w of windowsIn(fs.readFileSync(path.join(qmlDir, f), "utf8"))) {
            if (w.color === null) continue;
            let bad = translucentLiterals(w.color);
            // a theme colour it names: its definition's literals
            for (const m of w.color.matchAll(/\b(?:theme|th)\.(\w+)\b/g))
                if (theme[m[1]] !== undefined) bad = bad.concat(translucentLiterals(theme[m[1]]).map(b => m[1] + ": " + b));
            if (!bad.length) continue;
            if (SEE_THROUGH[f]) { seeThrough.add(f); continue }
            found.push(`${f}:${w.line} color ${w.color} (${bad.join(", ")})`);
        }
    }
    assert.deepEqual(found, [], "windows that would let the desktop through");
    // (the list stays true: each window on it still is see-through)
    assert.deepEqual([...seeThrough].sort(), Object.keys(SEE_THROUGH).sort());
});

test("nothing asks for an alpha buffer for every window", () => {
    const hits = [];
    const files = fs.readdirSync(srcDir).filter(f => /\.(rs|cpp|h)$/.test(f)).map(f => path.join(srcDir, f))
        .concat(fs.readdirSync(qmlDir).filter(f => /\.(qml|mjs|js)$/.test(f)).map(f => path.join(qmlDir, f)));
    for (const p of files) {
        const src = fs.readFileSync(p, "utf8").split("\n");
        src.forEach((l, i) => {
            const code = l.replace(/\/\/.*$/, "");
            if (/setDefaultAlphaBuffer\s*\(\s*true|setAlphaBufferSize\s*\(\s*[1-9]|QSG_TRANSPARENT|QT_WAYLAND_.*ALPHA/.test(code))
                hits.push(path.basename(p) + ":" + (i + 1) + " " + l.trim());
        });
    }
    assert.deepEqual(hits, []);
});
