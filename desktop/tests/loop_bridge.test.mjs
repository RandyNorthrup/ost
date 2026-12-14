// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The Loop host's bridge (desktop/src/loop_bridge.js, TASK-0591): in an
// isolated world of the host page it holds OST's web channel and passes
// window messages from this same window only (loop_host.js in the main
// world) to OST, and OST's answers back to this window's origin. Node's
// own test runner, no packages: `node --test desktop/tests/`.
//
// The script runs in a sandbox standing in for the host page: a window
// whose postMessage records what was posted, and a web channel whose `ost`
// object records the calls and holds the signals' handlers.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/loop_bridge.js", import.meta.url), "utf8");
const ORIGIN = "https://teams.cloud.microsoft";
// The sandbox's objects as plain ones (another realm's prototypes).
const plain = x => JSON.parse(JSON.stringify(x));

function page({ connect = true } = {}) {
    const posted = [];
    const calls = [];
    const listeners = [];
    const signals = {};
    const signal = name => ({ connect: f => { signals[name] = f } });
    const ost = {
        config: '{"kind":"chat"}',
        theme: "dark",
        request: (kind, id, payload) => calls.push(["request", kind, id, payload]),
        event: (name, json) => calls.push(["event", name, json]),
        reply: signal("reply"),
        themeChanged: signal("themeChanged"),
        askTitle: signal("askTitle"),
        askSerialized: signal("askSerialized"),
        commanding: signal("commanding")
    };
    let channelReady = null;
    const sandbox = {
        location: { origin: ORIGIN },
        qt: { webChannelTransport: {} },
        QWebChannel: function (transport, f) { channelReady = () => f({ objects: { ost } }) },
        addEventListener: (type, f) => { if (type === "message") listeners.push(f) },
        postMessage: (data, origin) => posted.push({ data, origin })
    };
    vm.createContext(sandbox);
    const run = code => vm.runInContext(code, sandbox);
    run("var window = globalThis;");
    run(SOURCE);
    const win = run("window");
    if (connect) channelReady();
    // A message as the page's main world (or another window) posts it.
    const send = (data, source = win) => { for (const f of listeners) f({ data, source, origin: ORIGIN }) };
    return { posted, calls, listeners, signals, send, win, run, connect: () => channelReady() };
}

test("requests and events from this window reach OST", () => {
    const p = page();
    p.send({ ostLoop: true, dir: "request", id: "l1", kind: "token", payload: '{"scopes":["a"]}' });
    p.send({ ostLoop: true, dir: "event", name: "rendered", json: "{}" });
    // A missing payload or json goes as "{}", anything else as a string.
    p.send({ ostLoop: true, dir: "request", id: "l2", kind: "people" });
    p.send({ ostLoop: true, dir: "event", name: "title", json: 5 });
    assert.deepEqual(p.calls, [
        ["request", "token", "l1", '{"scopes":["a"]}'],
        ["event", "rendered", "{}"],
        ["request", "people", "l2", "{}"],
        ["event", "title", "5"]
    ]);
});

test("messages from any other window, or not marked as the host's, are refused", () => {
    const p = page();
    const request = { ostLoop: true, dir: "request", id: "l1", kind: "token", payload: "{}" };
    // The Loop frame (same origin, its own window), another page, none.
    p.send(request, {});
    p.send(request, null);
    // Not the host's: no marker, a marker that isn't true, no data.
    p.send(Object.assign({}, request, { ostLoop: "true" }));
    p.send(Object.assign({}, request, { ostLoop: 1 }));
    p.send({ dir: "request", id: "l1", kind: "token" });
    p.send(null);
    p.send("request");
    assert.deepEqual(p.calls, []);
});

test("requests and events need string ids, kinds and names", () => {
    const p = page();
    p.send({ ostLoop: true, dir: "request", id: 1, kind: "token" });
    p.send({ ostLoop: true, dir: "request", id: "l1", kind: { toString: () => "token" } });
    p.send({ ostLoop: true, dir: "request", kind: "token" });
    p.send({ ostLoop: true, dir: "event", name: ["error"] });
    p.send({ ostLoop: true, dir: "event" });
    p.send({ ostLoop: true, dir: "reply", id: "l1", json: "{}" });
    p.send({ ostLoop: true, dir: "unknown" });
    assert.deepEqual(p.calls, []);
});

test("nothing reaches OST before the channel is up", () => {
    const p = page({ connect: false });
    p.send({ ostLoop: true, dir: "request", id: "l1", kind: "token" });
    p.send({ ostLoop: true, dir: "event", name: "x" });
    p.connect();
    assert.deepEqual(p.calls, []);
});

test("the config goes once the host said hello and the channel is up, to this origin only", () => {
    const p = page({ connect: false });
    p.send({ ostLoop: true, dir: "hello" });
    assert.equal(p.posted.length, 0);
    p.connect();
    assert.deepEqual(plain(p.posted), [{ data: { ostLoop: true, dir: "config", json: '{"kind":"chat"}' }, origin: ORIGIN }]);
    // A hello from another window gets nothing.
    const q = page();
    q.send({ ostLoop: true, dir: "hello" }, {});
    assert.equal(q.posted.length, 0);
    q.send({ ostLoop: true, dir: "hello" });
    assert.equal(q.posted.length, 1);
});

test("OST's replies and signals are posted to this window's origin", () => {
    const p = page();
    p.signals.reply("l1", '{"token":"t"}');
    p.signals.themeChanged();
    p.signals.askTitle();
    p.signals.askSerialized();
    p.signals.commanding('{"seq":1,"op":"dismiss"}');
    p.signals.commanding(undefined);
    assert.deepEqual(p.posted.map(x => x.origin), Array(6).fill(ORIGIN));
    assert.deepEqual(plain(p.posted.map(x => x.data)), [
        { ostLoop: true, dir: "reply", id: "l1", json: '{"token":"t"}' },
        { ostLoop: true, dir: "theme", theme: "dark" },
        { ostLoop: true, dir: "titleText" },
        { ostLoop: true, dir: "serialize" },
        { ostLoop: true, dir: "commanding", json: '{"seq":1,"op":"dismiss"}' },
        { ostLoop: true, dir: "commanding", json: "{}" }
    ]);
});

test("a second copy of the script adds nothing", () => {
    const p = page();
    p.run(SOURCE);
    assert.equal(p.listeners.length, 1);
    p.send({ ostLoop: true, dir: "event", name: "x" });
    assert.equal(p.calls.length, 1);
});
