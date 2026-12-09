// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// WebView2's texture streams in a video app's frame (desktop/src/
// video_app_frame.js, TASK-0591): only in frames of the app's origin right
// under OST's host page; it takes frames only from that parent on the host
// origin, of a stream the app asked for and of a bounded size, and posts
// the app's frames to the host origin only. Node's own test runner, no
// packages: `node --test desktop/tests/`.
//
// The script runs in a sandbox standing in for the app's frame, with
// stand-ins for WebCodecs' VideoFrame and the media stream track
// generator and processor that record what they're given.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/video_app_frame.js", import.meta.url), "utf8");
const APP = "https://mesh.public.onecdn.static.microsoft";
const HOST = "https://teams.cloud.microsoft";
const settle = () => new Promise(r => setImmediate(r));

function frame({ origin = APP, ancestors = [HOST], top = false, tracks = true } = {}) {
    const listeners = [];
    const written = [];
    const posted = [];
    const parent = { postMessage: (data, targetOrigin, transfer) => posted.push({ data, targetOrigin, transfer }) };
    const sandbox = {
        location: { origin, ancestorOrigins: ancestors },
        performance: { now: () => 0 },
        addEventListener: (type, f) => { if (type === "message") listeners.push(f) },
        MediaStream: function (tracks) { this.tracks = tracks },
        VideoFrame: function (data, init) { this.data = data; this.init = init }
    };
    if (tracks) {
        sandbox.MediaStreamTrackGenerator = function () {
            this.writable = { getWriter: () => ({ write: f => { written.push(f); return Promise.resolve() }, close: () => Promise.resolve() }) };
        };
        // A track the app draws: the frames it yields, then done.
        sandbox.MediaStreamTrackProcessor = function ({ track }) {
            const queue = track.frames.slice();
            this.readable = { getReader: () => ({ read: async () => queue.length ? { value: queue.shift(), done: false } : { done: true } }) };
        };
    }
    vm.createContext(sandbox);
    const run = code => vm.runInContext(code, sandbox);
    run("var window = globalThis;");
    const win = run("window");
    sandbox.parent = top ? win : parent;
    run(SOURCE);
    const webview = run("window.chrome && window.chrome.webview");
    const header = (bytes = 16) => run(`new ArrayBuffer(${bytes})`);
    // A frame as the host page posts it (from the parent on the host origin by default).
    const send = (data, { source = parent, from = HOST } = {}) => { for (const f of listeners) f({ data, source, origin: from }) };
    const input = (streamId, extra = {}) => Object.assign({ ostTexture: "in", streamId, width: 8, height: 4, timestamp: 1, header: header() }, extra);
    return { webview, listeners, written, posted, parent, win, send, input, header, run };
}

test("the texture streams are only offered in the app's frame under OST's host page", () => {
    assert.ok(frame().webview.getTextureStream);
    assert.equal(frame({ origin: "https://evil.example" }).webview, undefined);
    assert.equal(frame({ ancestors: ["https://evil.example", HOST] }).webview, undefined);
    assert.equal(frame({ ancestors: [] }).webview, undefined);
    assert.equal(frame({ top: true }).webview, undefined);
    assert.equal(frame({ tracks: false }).webview, undefined);
    assert.equal(frame({ origin: "https://evil.example" }).listeners.length, 0);
});

test("the host's frames feed a stream the app asked for", async () => {
    const f = frame();
    await f.webview.getTextureStream("s1");
    f.send(f.input("s1", { timestamp: 7 }));
    assert.equal(f.written.length, 1);
    const [v] = f.written;
    assert.deepEqual({ ...v.init }, { format: "NV12", codedWidth: 8, codedHeight: 4, timestamp: 7 });
    // The header rows over a blank (black) NV12 picture.
    assert.equal(v.data.byteLength, 8 * 4 * 3 / 2);
    const px = new Uint8Array(v.data);
    assert.equal(px[16], 16);
    assert.equal(px[8 * 4], 128);
});

test("frames from another window or origin, or for no stream asked for, are refused", async () => {
    const f = frame();
    await f.webview.getTextureStream("s1");
    f.send(f.input("s1"), { from: "https://evil.example" });
    f.send(f.input("s1"), { from: APP });
    f.send(f.input("s1"), { source: {} });
    f.send(f.input("s1"), { source: f.win });
    f.send(f.input("s1"), { source: null });
    f.send(f.input("s2"));
    f.send(f.input("s1", { ostTexture: "out" }));
    f.send(f.input("s1", { header: new Uint8Array(16) }));
    f.send(f.input("s1", { header: null }));
    f.send(null);
    assert.equal(f.written.length, 0);
    // A stream the app let go of takes none either.
    await f.webview.unregisterTextureStream("s1");
    f.send(f.input("s1"));
    assert.equal(f.written.length, 0);
});

test("frames of no size, of parts of pixels or over 4096 a side are refused", async () => {
    const f = frame();
    await f.webview.getTextureStream("s1");
    for (const [width, height] of [[0, 4], [8, 0], [-8, 4], [8.5, 4], [4097, 4], [8, 4097], [1e6, 1e6], ["8", 4], [NaN, 4], [Infinity, 4]])
        f.send(f.input("s1", { width, height }));
    // A header bigger than the picture.
    f.send(f.input("s1", { header: f.header(8 * 4 + 1) }));
    assert.equal(f.written.length, 0);
    f.send(f.input("s1", { width: 4096, height: 2, header: f.header(4096) }));
    assert.equal(f.written.length, 1);
});

test("the app's frames go to the parent for the host origin only, NV12 only", async () => {
    const f = frame();
    const closed = [];
    const drawn = (format, ts) => ({
        format, timestamp: ts, displayWidth: 4, displayHeight: 2,
        copyTo: async (data, opts) => { new Uint8Array(data)[20] = 9; return opts },
        close: () => closed.push(ts)
    });
    await f.webview.registerTextureStream("out1", { frames: [drawn("NV12", 1), drawn("I420", 2), drawn("NV12", 3)] });
    await settle();
    assert.deepEqual(f.posted.map(p => p.targetOrigin), [HOST, HOST]);
    assert.deepEqual(f.posted.map(p => [p.data.ostTexture, p.data.streamId, p.data.timestamp, p.data.width, p.data.height, p.data.format]),
                     [["out", "out1", 1, 4, 2, "NV12"], ["out", "out1", 3, 4, 2, "NV12"]]);
    // After the 20 bytes the host page fills in, handed over, not copied.
    assert.equal(f.posted[0].data.data.byteLength, 20 + 4 * 2 * 3 / 2);
    assert.equal(new Uint8Array(f.posted[0].data.data)[20], 9);
    assert.equal(f.posted[0].transfer[0], f.posted[0].data.data);
    // Every frame is let go of, sent or not.
    assert.deepEqual(closed, [1, 2, 3]);
});
