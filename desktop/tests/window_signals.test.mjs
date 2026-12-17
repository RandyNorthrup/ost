// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Windows keep their own signals (TASK-0815): a QML file whose root is a
// Window may not declare a signal Window already has. Qt lets the QML signal
// shadow the Window one and warns "Duplicate signal name: invalid override"
// (qt.qml.invalidOverride) each time it makes one; anything that reads the
// object as a Window then gets the wrong signal. AudioRecapPlayer's
// `signal closing()` did this. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, basename } from "node:path";

const QML = new URL("../qml/", import.meta.url).pathname;

// Window's signals in Qt 6.10 (QtQuick's plugins.qmltypes: QQuickWindowQmlImpl,
// QQuickWindow and QWindow, and QObject's).
export const WINDOW_SIGNALS = new Set([
    // QQuickWindow
    "activeFocusItemChanged", "afterAnimating", "afterFrameEnd", "afterRenderPassRecording",
    "afterRendering", "afterSynchronizing", "beforeFrameBegin", "beforeRenderPassRecording",
    "beforeRendering", "beforeSynchronizing", "closing", "colorChanged", "devicePixelRatioChanged",
    "frameSwapped", "paletteChanged", "paletteCreated", "sceneGraphAboutToStop", "sceneGraphError",
    "sceneGraphInitialized", "sceneGraphInvalidated",
    // QWindow
    "activeChanged", "contentOrientationChanged", "flagsChanged", "focusObjectChanged",
    "heightChanged", "maximumHeightChanged", "maximumWidthChanged", "minimumHeightChanged",
    "minimumWidthChanged", "modalityChanged", "opacityChanged", "screenChanged",
    "transientParentChanged", "visibilityChanged", "visibleChanged", "widthChanged",
    "windowStateChanged", "windowTitleChanged", "xChanged", "yChanged",
    // QObject
    "destroyed", "objectNameChanged",
]);
const QT_WINDOWS = new Set(["Window", "ApplicationWindow"]);

function qmlFiles(dir) {
    return readdirSync(dir).flatMap(n => {
        const p = join(dir, n);
        return statSync(p).isDirectory() ? qmlFiles(p) : n.endsWith(".qml") ? [p] : [];
    });
}

/// The source without comments or string contents (so braces in them don't count).
function code(src) {
    return src
        .replace(/\/\*[\s\S]*?\*\//g, m => m.replace(/[^\n]/g, " "))
        .replace(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`/g, m => '"' + " ".repeat(Math.max(0, m.length - 2)) + '"')
        .replace(/\/\/[^\n]*/g, "");
}

/// The root object's type, and the signals it declares itself (not those of
/// its children or inline components).
export function rootSignals(src) {
    const c = code(src);
    const m = /^\s*([A-Z][\w.]*)\s*\{/m.exec(c.replace(/^\s*(import|pragma)\b[^\n]*$/gm, ""));
    if (!m) return { root: null, signals: [] };
    const start = c.indexOf("{", c.indexOf(m[1], c.search(/^\s*[A-Z][\w.]*\s*\{/m)));
    const signals = [];
    let depth = 0;
    for (let i = start; i < c.length; i++) {
        const ch = c[i];
        if (ch === "{") depth++;
        else if (ch === "}") { if (--depth === 0) break; }
        else if (depth === 1 && ch === "s" && /^signal\s/.test(c.slice(i, i + 7)) && /(^|[\s;])$/.test(c.slice(Math.max(0, i - 1), i))) {
            const s = /^signal\s+(\w+)/.exec(c.slice(i));
            if (s) signals.push(s[1]);
        }
    }
    return { root: m[1], signals };
}

const files = new Map(qmlFiles(QML).map(p => [basename(p, ".qml"), p]));
const parsed = new Map([...files].map(([n, p]) => [n, rootSignals(readFileSync(p, "utf8"))]));
/// Whether a file's root is a Window, through the tree's own types.
function isWindow(name, seen = new Set()) {
    const r = parsed.get(name)?.root;
    if (!r || seen.has(name)) return false;
    if (QT_WINDOWS.has(r)) return true;
    seen.add(name);
    return files.has(r) && isWindow(r, seen);
}

test("the checker finds a Window's own signal redeclared at its root, and only there", () => {
    const src = 'import QtQuick\nWindow {\n    id: w\n    signal closing()\n    signal dismissed()\n    // signal xChanged()\n    Item { signal visibleChanged() }\n    property string s: "signal activeChanged()"\n}\n';
    assert.deepEqual(rootSignals(src), { root: "Window", signals: ["closing", "dismissed"] });
});

test("the Windows in the tree are found", () => {
    const windows = [...parsed.keys()].filter(n => isWindow(n));
    assert.ok(windows.length >= 20, `found ${windows.length}`);
    assert.ok(windows.includes("AudioRecapPlayer"), "AudioRecapPlayer is a Window");
});

test("no Window redeclares one of Window's own signals", () => {
    const bad = [...parsed].filter(([n]) => isWindow(n))
        .flatMap(([n, r]) => r.signals.filter(s => WINDOW_SIGNALS.has(s)).map(s => `${n}.qml: signal ${s}`));
    assert.deepEqual(bad, []);
});
