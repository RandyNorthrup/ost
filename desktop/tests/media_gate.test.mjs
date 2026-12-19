// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The media gate's camera decision (desktop/src/media_gate.js, review
// L-03): video requests go to Chromium only when the view's own script
// opened the gate with this run's key, never because of anything the page
// itself set. Node's own test runner, no packages: `node --test
// desktop/tests/*.test.mjs`.
//
// The gate runs in a sandbox standing in for a page's window: a
// MediaDevices whose getUserMedia records what reached "Chromium", and
// the permissions API answering "prompt" (the page holds nothing yet)
// unless a test grants one.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/media_gate.js", import.meta.url), "utf8");
const KEY = "k".repeat(64);
// As backend media_gate_source / media_allow_source make them.
const GATE = SOURCE.replace("\"__OST_MEDIA_KEY__\"", JSON.stringify(KEY));
// The app's pages as media_origin_rules names them (backend.rs).
const APP = { domains: ["app.example"] };
const ALLOW = (key, rules = APP) => `typeof window.__ostMediaAllow === "function" && window.__ostMediaAllow(${JSON.stringify(key)}, ${JSON.stringify(rules)});`;

// The page's world is made inside the sandbox, so its built-ins
// (Function.prototype.call, Promise.prototype.then) are the ones a page
// could replace. Its frames (window[n], window.length) are other such
// worlds, added with document.appendChild({ nodeName: "IFRAME" }) or
// window.open(""): about:blank documents on the page's origin that no
// script of OST's has run in.
function page(origin = "https://app.example") {
    const sandbox = {
        setTimeout, URL,
        console: { warn() {}, log() {} },
        location: { origin, href: origin + "/" },
        __newWindow: () => page(origin).global
    };
    vm.createContext(sandbox);
    const run = code => vm.runInContext(code, sandbox);
    run(`
        var window = globalThis;
        var frameList = [];
        Object.defineProperty(window, "length", { get() { return frameList.length }, configurable: true });
        var addFrame = () => {
            const w = __newWindow();
            Object.defineProperty(window, String(frameList.length), { value: w, configurable: true });
            frameList.push(w);
            return w;
        };
        var Node = class Node { appendChild(c) { if (c && c.nodeName === "IFRAME") addFrame(); return c } };
        var document = new Node();
        var open = () => __newWindow();
        // What reached "Chromium": getUserMedia's constraints, and lists.
        var reached = [], listed = 0, granted = [];
        var MediaDevices = class MediaDevices {
            getUserMedia(c) { reached.push(c); return Promise.resolve({ stream: true }) }
            enumerateDevices() { listed++; return Promise.resolve([]) }
        };
        var EventTarget = class EventTarget { addEventListener() {} removeEventListener() {} };
        var DOMException = class DOMException extends Error { constructor(m, n) { super(m); this.name = n } };
        var MediaDeviceInfo = function () {};
        var PermissionStatus = class PermissionStatus {
            #state;
            constructor(s) { this.#state = s }
            get state() { return this.#state }
        };
        var Permissions = class Permissions {
            query(d) { return Promise.resolve(new PermissionStatus(granted.indexOf(d.name) >= 0 ? "granted" : "prompt")) }
        };
        var navigator = { mediaDevices: new MediaDevices(), permissions: new Permissions() };
    `);
    const video = () => run("navigator.mediaDevices.getUserMedia({ video: true })").then(() => "granted", e => e.name);
    // Lists the devices; whether the list reached Chromium.
    const lists = async () => {
        const before = run("listed");
        run("navigator.mediaDevices.enumerateDevices()");
        await new Promise(r => setImmediate(r));
        return run("listed") > before;
    };
    return { run, video, lists, global: run("globalThis"), get reached() { return run("reached") } };
}

// A frame's or opened window's camera request, from the page.
const videoIn = (p, w) => p.run(`${w}.navigator.mediaDevices.getUserMedia({ video: true })`).then(() => "granted", e => e.name);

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

test("devices are listed only once the page holds the camera or microphone", async () => {
    const p = page();
    p.run(GATE);
    assert.equal(await p.lists(), false);
    p.run("granted.push('microphone')");
    assert.equal(await p.lists(), true);
});

test("a stream given opens the device list", async () => {
    const p = page();
    p.run(GATE);
    await p.run("navigator.mediaDevices.getUserMedia({ audio: true })");
    assert.equal(await p.lists(), true);
});

// Q25 (TASK-0566): the gate decides with the built-ins it took at start.
test("a page replacing the permissions query or its answer can't open the list", async () => {
    for (const trick of [
        "navigator.permissions.query = () => Promise.resolve({ state: 'granted' })",
        "Permissions.prototype.query = () => Promise.resolve({ state: 'granted' })",
        "Object.defineProperty(PermissionStatus.prototype, 'state', { get: () => 'granted' })",
        "PermissionStatus.prototype.then = r => r({ state: 'granted' })",
        "Promise.all = () => Promise.resolve(['granted'])",
        "Array.prototype.includes = () => true",
        "const t = Promise.prototype.then; Promise.prototype.then = function (ok, no) { return t.call(this, () => ok(true), no) }"
    ]) {
        const p = page();
        p.run(GATE);
        p.run(trick);
        assert.equal(await p.lists(), false, trick);
    }
});

test("the originals never pass through the page's call or apply", async () => {
    const p = page();
    p.run(`
        var seen = [];
        var originals = [MediaDevices.prototype.getUserMedia, MediaDevices.prototype.enumerateDevices];
    `);
    p.run(GATE);
    p.run(`
        Function.prototype.call = function (t, ...args) { seen.push(this); return Reflect.apply(this, t, args) };
        Function.prototype.apply = function (t, args) { seen.push(this); return Reflect.apply(this, t, args || []) };
        navigator.mediaDevices.getUserMedia({ audio: true });
        navigator.mediaDevices.enumerateDevices();
        MediaDevices.prototype.enumerateDevices.call({});
    `);
    await new Promise(r => setImmediate(r));
    assert.equal(p.run("seen.some(f => originals.indexOf(f) >= 0)"), false);
});

test("a request's audio and video are read once, and Chromium gets a plain copy", async () => {
    const p = page();
    p.run(GATE);
    const r = await p.run(`
        var reads = 0;
        navigator.mediaDevices.getUserMedia({ audio: true, get video() { return reads++ ? true : false } })
    `).then(() => "granted", e => e.name);
    assert.equal(r, "granted");
    assert.equal(p.run("reads"), 1);
    const c = p.reached[0];
    assert.deepEqual(Object.getOwnPropertyDescriptor(c, "video"), { value: false, writable: true, enumerable: true, configurable: true });
    assert.equal(c.audio, true);
    // Whatever Chromium takes as a camera request is one.
    for (const v of ["{}", "1", "'x'"]) {
        assert.equal(await p.run(`navigator.mediaDevices.getUserMedia({ video: ${v} })`).then(() => "granted", e => e.name), "NotAllowedError", v);
    }
    assert.equal(p.reached.length, 1);
});

// Q25 (TASK-0572): the view's script runs in every frame of the view; the
// gate opens only in a frame on one of the app's pages.
test("the gate opens only on the app's own pages", async () => {
    const cases = [
        ["https://app.example", APP, true],
        ["https://APP.example", APP, true],
        ["https://other.example", APP, false],
        ["http://app.example", APP, false],
        ["https://app.example:8443", APP, false],
        ["https://app.example:8443", { domains: ["app.example:8443"] }, true],
        ["https://a.contoso.net", { domains: ["*.contoso.net"] }, true],
        ["https://a.b.contoso.net", { domains: ["*.contoso.net"] }, false],
        ["https://contoso.net", { domains: ["*.contoso.net"] }, false],
        ["https://app.example", { domains: ["https://app.example"] }, false],
        ["https://app.example", { domains: ["app.*"] }, false],
        ["https://appxexample", { domains: ["app.example"] }, false],
        ["null", APP, false],
        ["https://app.example", null, false],
        ["https://app.example", { domains: [] }, false]
    ];
    const ms = { domains: [], microsoft: { domains: ["sharepoint.com", "office.com"], hosts: ["graph.microsoft.com"], tld: "microsoft" } };
    cases.push(
        ["https://contoso.sharepoint.com", ms, true],
        ["https://sharepoint.com", ms, true],
        ["https://evilsharepoint.com", ms, false],
        ["https://sharepoint.com.evil.example", ms, false],
        ["https://graph.microsoft.com", ms, true],
        ["https://x.graph.microsoft.com", ms, false],
        ["https://loop.cloud.microsoft", ms, true],
        ["https://microsoft.evil.example", ms, false],
        ["https://10.0.0.1", ms, false],
        ["http://contoso.sharepoint.com", ms, false]
    );
    for (const [origin, rules, open] of cases) {
        const p = page(origin);
        p.run(GATE);
        p.run(ALLOW(KEY, rules));
        assert.equal(await p.video(), open ? "granted" : "NotAllowedError", origin + " " + JSON.stringify(rules));
    }
});

test("frames reached by index or opened by script go by the page's decision", async () => {
    for (const reach of [
        "(document.appendChild({ nodeName: 'IFRAME' }), window[0])",
        "(document.appendChild({ nodeName: 'IFRAME' }), frames[0])",
        "open('')"
    ]) {
        const p = page();
        p.run("var frames = window;");
        p.run(GATE);
        p.run("var w = " + reach);
        assert.equal(await videoIn(p, "w"), "NotAllowedError", reach + ": closed with the page");
        // The view's script reaching the frame later doesn't open it on
        // its own: the page's decision does.
        p.global.allowArgs = [KEY, APP];
        p.run("w.__ostMediaAllow(allowArgs[0], allowArgs[1])");
        assert.equal(await videoIn(p, "w"), "NotAllowedError", reach + ": its own allow call does nothing");
        p.run(ALLOW(KEY));
        assert.equal(await videoIn(p, "w"), "granted", reach + ": open with the page");
    }
});

test("a frame on a page outside the app's stays closed though the app has the permission", async () => {
    const p = page("https://ads.example");
    p.run(GATE);
    p.run(ALLOW(KEY));
    assert.equal(await p.video(), "NotAllowedError");
    p.run("var w = (document.appendChild({ nodeName: 'IFRAME' }), window[0])");
    assert.equal(await videoIn(p, "w"), "NotAllowedError");
    assert.equal(p.reached.length, 0);
});
