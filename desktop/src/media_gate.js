// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Cameras for embedded web pages (every page in OST's web profile, every
// frame, from document creation, in the page's own world).
//
// Qt WebEngine's Chromium finds cameras by opening every /dev/video* node
// (V4L2) — not through PipeWire or the camera portal, as OST itself does —
// whenever a page lists its media devices or asks for a camera, and it does
// so before the permission is decided: a hosted app that only lists devices
// (Teams' Avatars app, as it starts) opened the laptop's camera for a moment
// with every camera off (TASK-0334). Teams grants a hosted app its camera,
// microphone and speakers together (the app's Media permission), so here:
// - enumerateDevices() goes to Chromium only once this page holds the camera
//   or microphone (a stream it was given, or a permission it was granted);
//   before that it gets the answer Chromium gives a page without permission,
//   one entry per kind with no id or label, and nothing is opened;
// - devicechange listeners wait (kept here) until then too: adding one makes
//   Chromium list the devices at once;
// - getUserMedia() asking for video is refused (NotAllowedError, as a refusal
//   reads) unless the app's Media permission is on: then the view's own
//   script (backend media_allow_script, WebApp.qml markMedia), which runs
//   right after this one and before any of the page's, calls
//   __ostMediaAllow with the key OST bakes into both scripts for this run.
//   The decision lives in this script's closure: nothing the page can set
//   or read turns it on (a page-writable global did before, review L-03).
//   The view's script runs in every frame of the view, so it names the
//   app's pages (the origins OST's permission handler would let have the
//   camera, app_host.rs device_origin_allowed) and the gate opens only in a
//   frame on one of them (Q25, TASK-0572): a frame from another site in an
//   app with the Media permission stays closed.
//   OST's permission handler still decides every request that gets through
//   (WebApp.qml decidePermission).
// Microphone-only requests don't touch cameras and go through as they are.
// Each window (realm) has its own MediaDevices: the page's, and those of
// frames and windows a page makes and reaches into before any script of
// ours runs there (an about:blank frame it lists devices in, a window it
// opens with window.open("")), gated as the page reaches them: through the
// frame element (contentWindow, contentDocument), through window[n] or
// frames[n] (each frame is gated as the call that added it returns: the DOM
// methods that insert nodes or markup; a frame's load event and a mutation
// observer catch the rarer ways in), or as window.open returns it (Q25,
// TASK-0572). Such a frame or window goes by its maker's decision.
// Every built-in the gate decides with is taken as this script starts,
// before any of the page's (Q25, TASK-0566): the permissions query and the
// state it reads, Promise's then, Reflect.apply for calling the originals
// (so a page's Function.prototype.call never sees them), and a
// getUserMedia request's audio and video, read once into a plain object
// that is what Chromium gets.
(() => {
    const { apply } = Reflect;
    const { defineProperty, getOwnPropertyDescriptor } = Object;
    const P = Promise;
    const then = Promise.prototype.then;
    const { isArray } = Array;
    const U = URL;
    const R = RegExp;
    const { exec } = RegExp.prototype;
    const { toLowerCase, replace, split, endsWith, indexOf } = String.prototype;
    const { join } = Array.prototype;
    const lower = s => apply(toLowerCase, String(s), []);
    const test = (re, s) => apply(exec, re, [s]) !== null;
    const IPV4 = /^[0-9]+(\.[0-9]+){3}$/;
    // Whether a page at `origin` is one of the app's, as app_host.rs
    // device_origin_allowed decides: https, on one of `rules.domains`
    // (Teams' isValidOriginForApp: `^https://<domain>((/|\?).*)?$` against
    // the origin's address, `*` standing for one label, without case) or,
    // for Microsoft's own apps, on `rules.microsoft`: a service domain or
    // one of its subdomains, an exact host, or the `.microsoft` top-level
    // domain (token_hosts.rs redirect_allowed).
    const onAppPage = (origin, rules) => {
        try {
            if (!rules || typeof rules !== "object") return false;
            const u = new U(String(origin));
            if (u.protocol !== "https:" || u.username || u.password) return false;
            const href = lower(u.href);
            const domains = isArray(rules.domains) ? rules.domains : [];
            for (let i = 0; i < domains.length; i++) {
                const d = lower(domains[i] || "");
                if (!d || apply(indexOf, d, ["/"]) >= 0 || apply(endsWith, d, ["*"])) continue;
                const parts = apply(split, d, ["*"]);
                const esc = [];
                for (let j = 0; j < parts.length; j++) esc[j] = apply(replace, parts[j], [/[.+?^${}()|[\]\\]/g, "\\$&"]);
                if (test(new R("^https://" + apply(join, esc, ["[^/^.]+"]) + "((/|\\?).*)?$"), href)) return true;
            }
            const ms = rules.microsoft;
            if (!ms || typeof ms !== "object") return false;
            const host = lower(u.hostname);
            if (!host || apply(endsWith, host, ["."]) || host[0] === "[" || test(IPV4, host)) return false;
            const under = d => typeof d === "string" && (host === d || apply(endsWith, host, ["." + d]));
            const msDomains = isArray(ms.domains) ? ms.domains : [], msHosts = isArray(ms.hosts) ? ms.hosts : [];
            for (let i = 0; i < msDomains.length; i++) if (under(msDomains[i])) return true;
            for (let i = 0; i < msHosts.length; i++) if (host === msHosts[i]) return true;
            const labels = apply(split, host, ["."]);
            return typeof ms.tld === "string" && labels.length > 1 && labels[labels.length - 1] === ms.tld;
        } catch (e) {
            return false;
        }
    };
    // A request's audio and video, each read once: the object Chromium
    // gets, and whether it asks for a camera (as Chromium reads it: any
    // object, document.all too, or a truthy value).
    const request = c => {
        if (c === null || (typeof c !== "object" && typeof c !== "function")) return { constraints: c, video: false };
        const audio = c.audio, video = c.video;
        const off = video === undefined || video === null || video === false || video === 0 || video === "" || video !== video;
        return { constraints: { audio, video }, video: !off };
    };
    const LOG = typeof __OST_MEDIA_LOG !== "undefined" && __OST_MEDIA_LOG;
    // This run's key (backend media_gate_script fills it in). Unfilled, no
    // key opens the gate.
    const KEY = "__OST_MEDIA_KEY__";
    const KEYED = KEY !== "__OST_" + "MEDIA_KEY__" && KEY.length >= 32;
    // The gated windows of this page (a list of {closedOf, settle, next}), and
    // settling them all: windows that have closed (a frame removed) leave
    // the list.
    let realms = null;
    const settleAll = args => {
        let prev = null;
        for (let r = realms; r; r = r.next) {
            let closed = true;
            try { closed = r.closedOf() === true } catch (e) {}
            if (closed) {
                if (prev) prev.next = r.next; else realms = r.next;
                continue;
            }
            try { r.settle(args) } catch (e) {}
            prev = r;
        }
    };
    const install = (win, how, inherited, inheritedState) => {
        let md;
        // The app's Media permission is on for this window.
        let allowed = false;
        try {
            if (win.__ostMediaGate) return;
            defineProperty(win, "__ostMediaGate", { value: true });
            // The view's script calls this in the window's own document,
            // before any of the page's scripts, with the run's key and the
            // app's pages. A window made by script goes by its maker's
            // decision (the view's script may run there only after the
            // page has).
            const allow = inherited ? () => {} : (k, rules) => {
                if (KEYED && k === KEY && onAppPage(win.location.origin, rules)) allowed = true;
            };
            defineProperty(win, "__ostMediaAllow", { value: allow });
            if (!win.MediaDevices || !win.navigator.mediaDevices) return;
            md = win.navigator.mediaDevices;
        } catch (e) {
            return;
        }
        // (The console as it is now: pages may silence theirs later.)
        const warn = win.console.warn.bind(win.console);
        const log = (what, answer) => { if (LOG) warn("OSTMEDIA " + win.location.origin + " " + what + " -> " + answer) };
        log("installed " + how, String(win.location.href).slice(0, 80));
        const proto = win.MediaDevices.prototype;
        const enumerate = proto.enumerateDevices;
        const getUserMedia = proto.getUserMedia;
        // This page was given a stream from a camera or microphone.
        let given = false;
        // Whether the permission `name` is granted, to `done` (false on any
        // failure). A frame made by script asks its maker's (same origin).
        let state = inheritedState;
        if (!state) {
            let perms = null, query = null, stateOf = null;
            try {
                perms = win.navigator.permissions;
                query = perms && perms.query;
                const d = win.PermissionStatus && getOwnPropertyDescriptor(win.PermissionStatus.prototype, "state");
                stateOf = d && d.get;
            } catch (e) {}
            state = (name, done) => {
                try {
                    apply(then, apply(query, perms, [{ name }]), [s => {
                        let g = false;
                        try { g = apply(stateOf, s, []) === "granted" } catch (e) {}
                        done(g);
                    }, () => done(false)]);
                } catch (e) {
                    done(false);
                }
            };
        }
        // Whether this page holds the camera or microphone, to `done`.
        const holds = done => {
            if (given) return done(true);
            let left = 2, any = false;
            const one = g => { any = any || g; if (--left === 0) done(any) };
            state("camera", one);
            state("microphone", one);
        };
        // Listening for devicechange makes Chromium list the devices at once
        // (to compare later lists with), so a page's devicechange listeners
        // are kept here until it holds the camera or microphone, then handed
        // to Chromium (Teams' Avatars app listens as it starts).
        const et = win.EventTarget.prototype;
        const held = [];
        let heldHandler = null;
        let open = false;
        const ondc = getOwnPropertyDescriptor(proto, "ondevicechange");
        const release = () => {
            if (open) return;
            open = true;
            for (const a of held.splice(0)) apply(et.addEventListener, md, a);
            if (heldHandler && ondc && ondc.set) apply(ondc.set, md, [heldHandler]);
            heldHandler = null;
            log("devicechange listeners", "handed over");
        };
        const own = (name, value) => defineProperty(md, name, { value, writable: true, configurable: true });
        own("addEventListener", function (type, listener, options) {
            if (this === md && type === "devicechange" && !open) {
                if (listener && !held.some(a => a[1] === listener)) held.push([type, listener, options]);
                log("addEventListener devicechange", "held");
                return;
            }
            return apply(et.addEventListener, this, arguments);
        });
        own("removeEventListener", function (type, listener) {
            if (this === md && type === "devicechange" && !open) {
                const i = held.findIndex(a => a[1] === listener);
                if (i >= 0) held.splice(i, 1);
                return;
            }
            return apply(et.removeEventListener, this, arguments);
        });
        if (ondc && ondc.set) {
            defineProperty(md, "ondevicechange", {
                configurable: true,
                get() { return open ? apply(ondc.get, md, []) : heldHandler; },
                set(v) { if (open) apply(ondc.set, md, [v]); else { heldHandler = typeof v === "function" ? v : null; log("ondevicechange", "held"); } }
            });
        }
        // A page that already holds them (a permission granted before).
        holds(ok => { if (ok) release(); });
        // Chromium's answer to a page without permission (each kind once, no
        // id, group or label).
        const placeholder = () => ["audioinput", "videoinput", "audiooutput"].map(kind => {
            const p = kind === "audiooutput" || !win.InputDeviceInfo ? win.MediaDeviceInfo.prototype : win.InputDeviceInfo.prototype;
            const fields = { deviceId: "", kind, label: "", groupId: "" };
            const o = Object.create(p);
            for (const [k, v] of Object.entries(fields)) Object.defineProperty(o, k, { value: v, enumerable: true });
            Object.defineProperty(o, "toJSON", { value: () => Object.assign({}, fields) });
            if (p !== win.MediaDeviceInfo.prototype) Object.defineProperty(o, "getCapabilities", { value: () => ({}) });
            return o;
        });
        // The app's Media permission is on (the view's own script said so;
        // a frame made by script goes by its maker's decision).
        const appAllows = () => allowed || (typeof inherited === "function" && inherited());
        const denied = () => new win.DOMException("Permission denied", "NotAllowedError");
        const wrap = (name, fn) => {
            defineProperty(fn, "name", { value: name });
            defineProperty(proto, name, { value: fn, writable: true, configurable: true, enumerable: true });
        };
        wrap("enumerateDevices", function () {
            if (this !== md) return apply(enumerate, this, arguments);
            return new P(answer => holds(ok => {
                log("enumerateDevices", ok ? "devices" : "placeholder");
                if (ok) release();
                answer(ok ? apply(enumerate, md, []) : placeholder());
            }));
        });
        wrap("getUserMedia", function (constraints) {
            if (this !== md) return apply(getUserMedia, this, arguments);
            const r = request(constraints);
            if (r.video && !appAllows()) {
                log("getUserMedia video", "refused");
                return new P((_, fail) => fail(denied()));
            }
            log("getUserMedia " + (r.video ? "video" : "audio"), "asked");
            return apply(then, apply(getUserMedia, md, [r.constraints]), [s => { given = true; release(); return s; }]);
        });
        // The old callback forms.
        for (const name of ["getUserMedia", "webkitGetUserMedia"]) {
            const old = win.navigator[name];
            if (typeof old !== "function") continue;
            defineProperty(win.navigator, name, {
                configurable: true, writable: true,
                value: function (constraints, ok, fail) {
                    const r = request(constraints);
                    if (r.video && !appAllows()) {
                        log(name + " video", "refused");
                        if (typeof fail === "function") win.setTimeout(() => fail(denied()), 0);
                        return;
                    }
                    return apply(old, win.navigator, [r.constraints, s => { given = true; release(); if (typeof ok === "function") ok(s) }, fail]);
                }
            });
        }
        // Frames this window makes: gated when the page first reaches their
        // window or document.
        const child = w => { try { if (w) install(w, "child", appAllows, state); } catch (e) {} };
        const hooks = [["HTMLIFrameElement", "contentWindow", w => w], ["HTMLIFrameElement", "contentDocument", d => d && d.defaultView],
                       ["HTMLFrameElement", "contentWindow", w => w], ["HTMLObjectElement", "contentWindow", w => w],
                       ["HTMLObjectElement", "contentDocument", d => d && d.defaultView]];
        for (const [type, prop, toWin] of hooks) {
            const T = win[type];
            const d = T && getOwnPropertyDescriptor(T.prototype, prop);
            if (!d || !d.get) continue;
            defineProperty(T.prototype, prop, {
                configurable: true, enumerable: d.enumerable,
                get() {
                    const v = apply(d.get, this, []);
                    try { child(toWin(v)); } catch (e) {}
                    return v;
                }
            });
        }
        // ...and through window[n] / frames[n] (Q25, TASK-0572): the
        // window's frames are gated as a call that may have added one
        // returns. A frame is reached by index only once it is in the
        // document, so the DOM's ways of putting nodes or markup there are
        // watched; a frame's load event and a mutation observer catch the
        // rest. The window's frame count is read with its own getter, taken
        // now (a page may shadow `length`).
        const reader = name => {
            const d = getOwnPropertyDescriptor(win, name);
            return d && d.get ? () => apply(d.get, win, []) : () => win[name];
        };
        const lengthOf = reader("length"), closedOf = reader("closed");
        let counted = -1;
        const adopt = () => {
            let n;
            try { n = lengthOf() } catch (e) { return }
            counted = n;
            for (let i = 0; i < n; i++) {
                let w = null;
                try { w = win[i] } catch (e) {}
                child(w);
            }
        };
        // querySelector by node type: element, document, fragment.
        const qs = {};
        for (const [type, T] of [[1, win.Element], [9, win.Document], [11, win.DocumentFragment]]) {
            const f = T && T.prototype && T.prototype.querySelector;
            if (typeof f === "function") qs[type] = f;
        }
        const FRAME_TAG = /^(i?frame|object|embed)$/i, FRAME_MARKUP = /<(i?frame|object|embed)[\s/>]/i;
        // Whether a call's arguments can hold a frame (a frame element, a
        // node with one inside, or markup naming one).
        const holdsFrame = args => {
            for (let i = 0; i < args.length; i++) {
                const a = args[i];
                if (typeof a === "string") { if (test(FRAME_MARKUP, a)) return true; continue; }
                if (!a || typeof a !== "object") continue;
                try {
                    if (typeof a.nodeName === "string" && test(FRAME_TAG, a.nodeName)) return true;
                    const f = qs[a.nodeType];
                    if (f && apply(f, a, ["iframe,frame,object,embed"])) return true;
                } catch (e) {}
            }
            return false;
        };
        // After the call: the frames gated when it may have added one or
        // the frame count changed.
        const settle = args => {
            let n = counted;
            try { n = lengthOf() } catch (e) {}
            if (n !== counted || (n > 0 && holdsFrame(args))) adopt();
        };
        // A method borrowed from another of the page's windows can insert
        // into this one, so every gated window settles after any watched
        // call.
        realms = { closedOf, settle, next: realms };
        const watch = (T, name) => {
            const p = T && T.prototype;
            const d = p && getOwnPropertyDescriptor(p, name);
            if (!d) return;
            const settle = settleAll;
            if (typeof d.value === "function") {
                const f = d.value;
                const g = function () { try { return apply(f, this, arguments) } finally { settle(arguments) } };
                defineProperty(g, "name", { value: name });
                defineProperty(g, "length", { value: f.length });
                defineProperty(p, name, { value: g, writable: d.writable, enumerable: d.enumerable, configurable: true });
            } else if (d.set) {
                defineProperty(p, name, {
                    configurable: true, enumerable: d.enumerable, get: d.get,
                    set: function (v) { try { apply(d.set, this, [v]) } finally { settle([v]) } }
                });
            }
        };
        const PARENT = ["append", "prepend", "replaceChildren", "moveBefore"], CHILD = ["after", "before", "replaceWith"];
        for (const [type, names] of [
            ["Node", ["appendChild", "insertBefore", "replaceChild"]],
            ["Element", PARENT.concat(CHILD, ["insertAdjacentElement", "insertAdjacentHTML", "setHTMLUnsafe", "innerHTML", "outerHTML"])],
            ["Document", PARENT.concat(["write", "writeln", "execCommand", "body"])],
            ["DocumentFragment", PARENT],
            ["ShadowRoot", ["innerHTML", "setHTMLUnsafe"]],
            ["CharacterData", CHILD],
            ["DocumentType", CHILD],
            ["Range", ["insertNode", "surroundContents"]],
            ["HTMLTableElement", ["caption", "tHead", "tFoot"]],
            ["HTMLSelectElement", ["add"]],
            ["HTMLOptionsCollection", ["add"]]
        ]) for (const name of names) watch(win[type], name);
        // Windows it opens (window.open, document.open with a window's
        // arguments): as they're returned.
        const isWindow = v => { try { return v !== null && typeof v === "object" && v.window === v } catch (e) { return false } };
        const openOf = (target, name) => {
            const d = target && getOwnPropertyDescriptor(target, name);
            if (!d || typeof d.value !== "function") return;
            const f = d.value;
            const g = function () {
                const w = apply(f, this, arguments);
                if (isWindow(w)) child(w);
                settle(arguments);
                return w;
            };
            defineProperty(g, "name", { value: name });
            defineProperty(g, "length", { value: f.length });
            defineProperty(target, name, { value: g, writable: d.writable, enumerable: d.enumerable, configurable: true });
        };
        openOf(getOwnPropertyDescriptor(win, "open") ? win : win.Window && win.Window.prototype, "open");
        openOf(win.Document && win.Document.prototype, "open");
        // A frame's first document loads as it is inserted (by the parser
        // too): its load event, seen first here, and every change to the
        // document, a moment later.
        try { apply(et.addEventListener, win, ["load", e => { try { if (e && e.target && e.target !== win.document) settle([e.target]) } catch (x) {} }, true]) } catch (e) {}
        try {
            new win.MutationObserver(records => {
                const added = [];
                for (let i = 0; i < records.length; i++) {
                    const nodes = records[i].addedNodes;
                    for (let j = 0; j < nodes.length; j++) added[added.length] = nodes[j];
                }
                settle(added);
            }).observe(win.document, { childList: true, subtree: true });
        } catch (e) {}
        adopt();
    };
    install(window, "page");
})();
