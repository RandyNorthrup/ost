// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// PowerPoint Live's host (desktop/src/ppt_host.js, TASK-0591): it takes
// messages only from its slide show frame's window on the pods origin, and
// posts to that frame only for that origin (a page the frame navigated to
// gets nothing). Node's own test runner, no packages: `node --test
// desktop/tests/`.
//
// The script runs in a sandbox standing in for the host page: elements
// that record what is set on them, a slide show frame whose window records
// what is posted to it, and a web channel whose `ost` object records the
// events and holds the signals' handlers.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/ppt_host.js", import.meta.url), "utf8");
const PODS = "https://usc.pods.officeapps.live.com/";
const PODS_ORIGIN = "https://usc.pods.officeapps.live.com";
const CONFIG = {
    hostSessionId: "s1", pods: PODS, fileName: "Deck.pptx", presenter: true, fileUrl: "https://x.sharepoint.com/Deck.pptx",
    fields: [["access_token", "t"], ["wdOrigin", "TEAMS"]], layout: "ContentOnly", attendees: 3
};
// The sandbox's objects as plain ones (another realm's prototypes).
const plain = x => JSON.parse(JSON.stringify(x));

function host(config = CONFIG) {
    const events = [];
    const logs = [];
    const listeners = [];
    const signals = {};
    const elements = [];
    const sockets = [];
    const posted = [];
    const frameWindow = { postMessage: (data, origin, transfer) => posted.push({ data, origin, transfer }) };
    const element = tag => {
        const e = { tag, style: {}, attrs: {}, children: [], setAttribute(k, v) { this.attrs[k] = v }, appendChild(c) { this.children.push(c) }, submit() { this.submitted = true } };
        if (tag === "iframe") e.contentWindow = frameWindow;
        elements.push(e);
        return e;
    };
    const signal = name => ({ connect: f => { signals[name] = f } });
    const ost = {
        config: typeof config === "string" ? config : JSON.stringify(config),
        log: t => logs.push(t),
        event: (name, json) => events.push([name, JSON.parse(json)]),
        goToSlide: signal("goToSlide"), command: signal("command"), layoutChanged: signal("layoutChanged"),
        cameo: signal("cameo"), token: signal("token")
    };
    function WebSocket(url) { this.url = url; this.readyState = 1; this.sent = []; this.send = m => this.sent.push(m); this.close = () => { this.closed = true }; sockets.push(this) }
    const sandbox = {
        qt: { webChannelTransport: {} },
        QWebChannel: function (transport, f) { f({ objects: { ost } }) },
        document: { createElement: element, body: { appendChild() {} } },
        addEventListener: (type, f) => { if (type === "message") listeners.push(f) },
        WebSocket, URL, devicePixelRatio: 1
    };
    vm.createContext(sandbox);
    const run = code => vm.runInContext(code, sandbox);
    run("var window = globalThis;");
    run(SOURCE);
    // A message from `source` on `origin` (the frame on the pods origin by default).
    const send = (data, { source = frameWindow, origin = PODS_ORIGIN } = {}) => { for (const f of listeners) f({ data, source, origin }) };
    // What the host posted to the frame, as messages.
    const sent = () => posted.map(p => typeof p.data === "string" ? JSON.parse(p.data) : plain(p.data));
    const types = () => sent().map(m => m.m_type);
    const ready = () => { send(JSON.stringify({ m_type: 0 })); posted.length = 0; events.length = 0 };
    return { events, logs, signals, elements, sockets, posted, frameWindow, send, sent, types, ready, run };
}

test("the slide show is form-posted into a sandboxed frame of the pods host", () => {
    const h = host();
    const [frame, form, ...inputs] = h.elements;
    assert.equal(frame.tag, "iframe");
    assert.equal(frame.name, "slideshowframe-pptframe-s1");
    assert.equal(frame.attrs.sandbox, "allow-same-origin allow-scripts allow-popups allow-popups-to-escape-sandbox allow-forms");
    assert.equal(form.action, PODS + "slideshow.aspx");
    assert.equal(form.method, "post");
    assert.equal(form.target, frame.name);
    assert.ok(form.submitted);
    assert.deepEqual(inputs.map(i => [i.type, i.name, i.value]), [["hidden", "access_token", "t"], ["hidden", "wdOrigin", "TEAMS"]]);
    assert.deepEqual(h.events, [["posted", {}]]);
});

test("an unreadable config makes no frame", () => {
    const h = host("{not json");
    assert.equal(h.elements.length, 0);
    assert.deepEqual(h.logs, ["bad config"]);
});

test("the frame's messages on the pods origin are taken, as JSON text or objects", () => {
    const h = host();
    h.send(JSON.stringify({ m_type: 38 }));
    h.send({ m_type: 1, m_slidesCount: 12 });
    h.send(JSON.stringify({ m_type: 49, m_resourceId: "https://x.sharepoint.com" }));
    assert.deepEqual(h.events.slice(1), [
        ["pageLoaded", {}],
        ["slideCount", { count: 12 }],
        ["tokenRequest", { resource: "https://x.sharepoint.com" }]
    ]);
});

test("messages from another window or origin, or that aren't PowerPoint's, are refused", () => {
    const h = host();
    const m = JSON.stringify({ m_type: 38 });
    // The right window after it navigated elsewhere, or a look-alike host.
    h.send(m, { origin: "https://evil.example" });
    h.send(m, { origin: "https://usc.pods.officeapps.live.com.evil.example" });
    h.send(m, { origin: "http://usc.pods.officeapps.live.com" });
    h.send(m, { origin: "null" });
    // Another window on the pods origin (a popup, a frame in the frame), none.
    h.send(m, { source: {} });
    h.send(m, { source: null });
    h.send(m, { source: h.run("window") });
    // Not PowerPoint's: no number type, unreadable, nothing.
    h.send(JSON.stringify({ m_type: "38" }));
    h.send({ m_type: null });
    h.send("{not json");
    h.send(null);
    h.send(38);
    assert.deepEqual(h.events, [["posted", {}]]);
    assert.equal(h.posted.length, 0);
});

test("the handshake answers only to the pods origin", () => {
    const h = host();
    h.send(JSON.stringify({ m_type: 28 }));
    assert.deepEqual(h.types(), [0, 26]);
    assert.ok(h.posted.every(p => p.origin === PODS_ORIGIN));
    const init = h.sent()[0];
    assert.equal(init.m_id, "s1");
    assert.equal(init.m_hostName, "MSTeams");
    assert.equal(init.m_fileUrl, CONFIG.fileUrl);
    h.send(JSON.stringify({ m_type: 69 }));
    assert.deepEqual(h.sent().at(-1), { m_type: 65, m_isTrusted: true });
    h.posted.length = 0;
    h.send(JSON.stringify({ m_type: 0 }));
    assert.deepEqual(h.types(), [79, 1, 3, 31, 34, 47, 62, 46, 76, 80, 75, 111, 112]);
    assert.ok(h.posted.every(p => p.origin === PODS_ORIGIN));
    assert.deepEqual(h.events.at(-1), ["ready", {}]);
});

test("OST's slide moves, commands and tokens go only once the viewer is ready", () => {
    const h = host();
    h.signals.goToSlide(JSON.stringify({ slideIndex: 3 }));
    h.signals.command(JSON.stringify({ m_type: 12 }));
    h.signals.token("https://x.sharepoint.com", "secret");
    assert.equal(h.posted.length, 0);
    // The slide move waits; the command and the token before it are gone.
    h.send(JSON.stringify({ m_type: 0 }));
    assert.deepEqual(h.sent().at(-1), { m_type: 9, m_slideIndex: 3, m_timeLineMappings: [], m_metadata: null });
    h.posted.length = 0;
    h.signals.token("https://x.sharepoint.com", "secret");
    h.signals.command(JSON.stringify({ m_type: 12, m_x: 1 }));
    h.signals.command(JSON.stringify({ m_type: "12" }));
    h.signals.command("{not json");
    h.signals.goToSlide("{not json");
    h.signals.goToSlide("null");
    assert.deepEqual(h.sent(), [
        { m_type: 49, m_token: "secret", m_resourceId: "https://x.sharepoint.com" },
        { m_type: 12, m_x: 1 }
    ]);
    assert.ok(h.posted.every(p => p.origin === PODS_ORIGIN));
});

test("cameo frames go to the frame for the pods origin only, their pixels handed over", () => {
    const h = host();
    h.ready();
    h.signals.cameo(JSON.stringify({ url: "ws://127.0.0.1:1/cameo", key: "k" }));
    const [ws] = h.sockets;
    assert.equal(ws.url, "ws://127.0.0.1:1/cameo");
    assert.equal(ws.binaryType, "arraybuffer");
    // Only binary frames once ready, as width, height, then BGRA.
    const buf = h.run("(() => { const b = new ArrayBuffer(8 + 2 * 1 * 4); const v = new DataView(b); v.setUint32(0, 2, true); v.setUint32(4, 1, true); return b })()");
    ws.onmessage({ data: "text" });
    assert.equal(h.posted.length, 0);
    ws.onmessage({ data: buf });
    assert.equal(h.posted.length, 1);
    const [p] = h.posted;
    assert.equal(p.origin, PODS_ORIGIN);
    assert.equal(p.data.arrayBuffer.byteLength, 8);
    assert.deepEqual(JSON.parse(p.data.bufferMetadata), { sharedArrayBuffer: false, width: 2, height: 1, format: "BGRA" });
    assert.equal(p.transfer[0], p.data.arrayBuffer);
    // Stopping closes the socket and clears the stream (so does JSON
    // that names no stream).
    h.signals.cameo("{}");
    assert.ok(ws.closed);
    h.signals.cameo("null");
    h.signals.cameo("{not json");
    assert.equal(h.sockets.length, 1);
});

test("the slide-view size the frame reports is what the cameo stream asks for", () => {
    const h = host();
    h.ready();
    h.signals.cameo(JSON.stringify({ url: "ws://127.0.0.1:1/cameo", key: "k" }));
    const [ws] = h.sockets;
    ws.onopen();
    h.send(JSON.stringify({ m_type: 48, m_slideViewBounds: { left: 0, top: 0, right: 640.4, bottom: 360 } }));
    // Not from the frame: no change.
    h.send(JSON.stringify({ m_type: 48, m_slideViewBounds: { left: 0, top: 0, right: 4000, bottom: 4000 } }), { source: {} });
    h.send(JSON.stringify({ m_type: 48, m_slideViewBounds: { left: 0, top: 0, right: -5, bottom: 4000 } }));
    assert.deepEqual(ws.sent.map(s => JSON.parse(s)), [
        { key: "k", width: 0, height: 0 },
        { key: "k", width: 640, height: 360 }
    ]);
});
