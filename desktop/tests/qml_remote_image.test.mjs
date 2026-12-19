// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// No QML Image, AnimatedImage or BorderImage loads a remote address itself:
// every remote picture goes through the engine's checked fetch
// (desktop/tests/qml_remote_image.mjs, TASK-0583). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { lintDir, classify, describe } from "./qml_remote_image.mjs";

test("the app's QML: no picture loads a remote address directly, every other source was reviewed", () => {
    const { findings, stale } = lintDir(new URL("../qml", import.meta.url).pathname);
    assert.deepEqual(findings.map(describe), []);
    assert.deepEqual(stale, []);
});

function lint(files, allow = new Map()) {
    const dir = mkdtempSync(join(tmpdir(), "qml-remote-image-"));
    try {
        for (const [name, src] of Object.entries(files)) writeFileSync(join(dir, name), src);
        return lintDir(dir, allow);
    } finally {
        rmSync(dir, { recursive: true, force: true });
    }
}

test("remote literals are findings wherever they sit", () => {
    for (const v of [
        '"https://e.example/a.png"',
        '"HTTP://e.example/a.png"',
        '"//e.example/a.png"',
        'visible ? "https://e.example/a.png" : ""',
        '"https://e.example/" + name + ".png"',
        '"https://e.example/" + "a.png"',
        'x || "https://e.example/a.png"',
        '{ backend.emoticonsVersion; return "https://e.example/a.png" }',
    ])
        assert.equal(classify(v), "remote", v);
});

test("assets, local schemes and checked calls pass", () => {
    for (const v of [
        '""',
        '"../assets/illustrations/a.svg"',
        'visible ? "../assets/a-" + (dark ? "d" : "l") + ".svg" : ""',
        '"image://fluent/" + name',
        '"file://" + path',
        '"data:image/svg+xml;utf8," + encodeURIComponent(svg)',
        "backend.picture(model.icon)",
        '{ backend.emoticonsVersion; return backend.picture("https://e.example/a.png") }',
        '{ backend.emoticonsVersion; return visible ? backend.appPicture(app.icon || "") : "" }',
        "{ backend.emoticonsVersion; return backend.funImage(url) }",
        'a ? backend.cardImage(a) : ""',
        // The same calls on the backend typed through the Backends singleton.
        "Backends.core.picture(model.icon)",
        '{ Backends.core.emoticonsVersion; return visible ? Backends.core.cardImage(a) : "" }',
    ])
        assert.equal(classify(v), "ok", v);
});

test("anything else needs a review", () => {
    for (const v of [
        "model.icon",
        'model.icon || ""',
        'root.cdn + "a.png"',
        "backend.picture(a) + b",
        "Backends.chat.picture(a)",
        'Backends.core.picture("https://e.example/a.png") + b',
        'cond ? backend.picture(a) : other',
        "{ const a = x; return backend.picture(a) }",
        "{ backend.emoticonsVersion; if (x) return y; return backend.picture(z) }",
    ])
        assert.equal(classify(v), "dynamic", v);
});

test("images, image-rooted files and inline components are checked; allowlisted bindings pass", () => {
    const files = {
        "Pic.qml": `import QtQuick
Image { property string url; source: url }
`,
        "A.qml": `import QtQuick
Item {
    component Tile: AnimatedImage { }
    Image { source: model.icon }
    BorderImage {
        // a comment with source: "https://x"
        source: "https://e.example/b.png"
    }
    Tile { source: "../assets/a.gif" }
    Tile { source: gif.url }
    Pic { source: "https://e.example/c.png" }
    Pic { url: "https://e.example/d.png" }
    Rectangle { property url source: "https://e.example/not-a-picture" }
}
`,
    };
    const { findings } = lint(files);
    assert.deepEqual(
        findings.map((f) => [f.file, f.line, f.kind]),
        [
            ["A.qml", 4, "unreviewed"],
            ["A.qml", 7, "remote"],
            ["A.qml", 10, "unreviewed"],
            ["A.qml", 11, "remote"],
            ["Pic.qml", 2, "unreviewed"],
        ],
    );
    const ids = findings.filter((f) => f.kind === "unreviewed").map((f) => `${f.file}#${f.id}`);
    const allowed = lint(files, new Map(ids.map((k) => [k, {}])));
    assert.deepEqual(allowed.findings.map((f) => f.kind), ["remote", "remote"]);
    assert.deepEqual(allowed.stale, []);
    const stale = lint({ "B.qml": "import QtQuick\nItem {}\n" }, new Map([["B.qml#0000000000", {}]]));
    assert.deepEqual(stale.stale, ["B.qml#0000000000"]);
});
