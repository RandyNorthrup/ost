// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// PowerPoint Live's Cameo stream (desktop/src/ppt_cameo_stream.js, Q25,
// TASK-0566): it draws only frames its host page (the frame's parent)
// posts, as an ArrayBuffer of at most 4096 × 4096. Node's own test runner,
// no packages: `node --test desktop/tests/`.
//
// The script runs in a sandbox standing in for PowerPoint's frame: a
// canvas whose context records what was drawn, and a parent window.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/ppt_cameo_stream.js", import.meta.url), "utf8");

function frame() {
    const drawn = [];
    let listener = null;
    const parent = {};
    const sandbox = {
        location: { hostname: "ppt.officeapps.live.com" },
        parent,
        addEventListener: (type, f) => { if (type === "message") listener = f },
        document: {
            createElement: () => ({
                width: 0, height: 0,
                getContext: () => ({ fillRect() {}, putImageData: img => drawn.push(img) }),
                captureStream: () => ({ stream: true })
            })
        },
        ImageData: function (px, w, h) { this.width = w; this.height = h }
    };
    vm.createContext(sandbox);
    const run = code => vm.runInContext(code, sandbox);
    run("var window = globalThis;");
    run(SOURCE);
    // A frame of w × h (bytes: its buffer's size), posted by `source`.
    const post = (w, h, { source = parent, bytes = w * h * 4, buffer } = {}) => {
        const arrayBuffer = buffer !== undefined ? buffer : run(`new ArrayBuffer(${Math.max(0, bytes)})`);
        listener({ source, data: { bufferMetadata: JSON.stringify({ width: w, height: h, format: "BGRA" }), arrayBuffer } });
    };
    return { post, drawn, run, parent };
}

test("the host page's frames are drawn", () => {
    const f = frame();
    f.post(4, 2);
    assert.equal(f.drawn.length, 1);
    assert.deepEqual([f.drawn[0].width, f.drawn[0].height], [4, 2]);
    f.post(4096, 1);
    assert.equal(f.drawn.length, 2);
});

test("frames from any other window are not", () => {
    const f = frame();
    f.post(4, 2, { source: {} });
    f.post(4, 2, { source: f.run("window") });
    f.post(4, 2, { source: null });
    assert.equal(f.drawn.length, 0);
});

test("only an ArrayBuffer of the stated size, at most 4096 a side", () => {
    const f = frame();
    f.post(4, 2, { buffer: { byteLength: 1e9 } });
    f.post(4, 2, { buffer: f.run("new Uint8Array(32)") });
    f.post(4097, 1);
    f.post(1, 4097);
    f.post(0, 2);
    f.post(-4, -2, { bytes: 32 });
    f.post(4, 2, { bytes: 31 });
    assert.equal(f.drawn.length, 0);
});
