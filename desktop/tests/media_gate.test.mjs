// The media gate's camera decision (desktop/src/media_gate.js, review
// L-03): video requests go to Chromium only when the view's own script
// opened the gate with this run's key, never because of anything the page
// itself set. Node's own test runner, no packages: `node --test
// desktop/tests/*.test.mjs`.
//
// The gate runs in a sandbox standing in for a page's window: a
// MediaDevices whose getUserMedia records what reached "Chromium", and
// the permissions API answering "prompt" (the page holds nothing yet).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/media_gate.js", import.meta.url), "utf8");
const KEY = "k".repeat(64);
// As backend media_gate_source / media_allow_source make them.
const GATE = SOURCE.replace("\"__OST_MEDIA_KEY__\"", JSON.stringify(KEY));
const ALLOW = key => `typeof window.__ostMediaAllow === "function" && window.__ostMediaAllow(${JSON.stringify(key)});`;

function page() {
    const reached = [];
    class MediaDevices {
        getUserMedia(c) { reached.push(c); return Promise.resolve({ stream: true }) }
        enumerateDevices() { return Promise.resolve([]) }
    }
    class EventTarget {
        addEventListener() {}
        removeEventListener() {}
    }
    class DOMException extends Error {
        constructor(message, name) { super(message); this.name = name }
    }
    const sandbox = {
        MediaDevices, EventTarget, DOMException, Promise, Object, JSON, String, setTimeout,
        MediaDeviceInfo: function () {},
        console: { warn() {}, log() {} },
        location: { origin: "https://app.example", href: "https://app.example/" },
        navigator: { mediaDevices: new MediaDevices(), permissions: { query: () => Promise.resolve({ state: "prompt" }) } }
    };
    vm.createContext(sandbox);
    vm.runInContext("var window = globalThis;", sandbox);
    const run = code => vm.runInContext(code, sandbox);
    const video = () => run("navigator.mediaDevices.getUserMedia({ video: true })").then(() => "granted", e => e.name);
    return { run, video, reached };
}

test("video is refused until the view's script opens the gate", async () => {
    const p = page();
    p.run(GATE);
    assert.equal(await p.video(), "NotAllowedError");
    assert.equal(p.reached.length, 0, "Chromium never saw it");
    p.run(ALLOW(KEY));
    assert.equal(await p.video(), "granted");
    assert.equal(p.reached.length, 1);
});

test("the page can't open the gate itself (L-03)", async () => {
    const p = page();
    p.run(GATE);
    // The old marker, a wrong key, a replaced or redefined hook: all fail.
    p.run("window.__ostMediaApp = true;");
    assert.equal(await p.video(), "NotAllowedError");
    p.run(ALLOW("guess"));
    p.run(ALLOW(""));
    p.run("window.__ostMediaAllow(undefined);");
    assert.equal(await p.video(), "NotAllowedError");
    p.run("window.__ostMediaAllow = () => {}; try { Object.defineProperty(window, '__ostMediaAllow', { value: () => {} }) } catch (e) {}");
    p.run(ALLOW(KEY));
    assert.equal(await p.video(), "granted", "the gate's own hook is still the one called");
    assert.equal(p.reached.length, 1);
});

test("the hook's text doesn't give the key away", () => {
    const p = page();
    p.run(GATE);
    assert.ok(!p.run("String(window.__ostMediaAllow)").includes(KEY));
    assert.ok(!p.run("Object.keys(window).join(' ')").includes("__ostMediaAllow"), "not enumerable either");
});

test("an unfilled gate opens for no key", async () => {
    const p = page();
    p.run(SOURCE);
    p.run(ALLOW("__OST_MEDIA_KEY__"));
    assert.equal(await p.video(), "NotAllowedError");
});

test("microphone-only requests go through", async () => {
    const p = page();
    p.run(GATE);
    assert.equal(await p.run("navigator.mediaDevices.getUserMedia({ audio: true })").then(() => "granted", e => e.name), "granted");
});
