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
//   OST's permission handler still decides every request that gets through
//   (WebApp.qml decidePermission).
// Microphone-only requests don't touch cameras and go through as they are.
// Each window (realm) has its own MediaDevices: the page's, and those of
// frames a page makes and reaches into before any script of ours runs there
// (an about:blank frame it lists devices in), gated as the page reaches them;
// such a frame goes by its maker's decision.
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
    const install = (win, how, inherited, inheritedState) => {
        let md;
        // The app's Media permission is on for this window.
        let allowed = false;
        try {
            if (win.__ostMediaGate) return;
            defineProperty(win, "__ostMediaGate", { value: true });
            defineProperty(win, "__ostMediaAllow", { value: k => { if (KEYED && k === KEY) allowed = true; } });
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
        const hooks = [["HTMLIFrameElement", "contentWindow", w => w], ["HTMLIFrameElement", "contentDocument", d => d && d.defaultView],
                       ["HTMLFrameElement", "contentWindow", w => w], ["HTMLObjectElement", "contentWindow", w => w]];
        for (const [type, prop, toWin] of hooks) {
            const T = win[type];
            const d = T && getOwnPropertyDescriptor(T.prototype, prop);
            if (!d || !d.get) continue;
            defineProperty(T.prototype, prop, {
                configurable: true, enumerable: d.enumerable,
                get() {
                    const v = apply(d.get, this, []);
                    try { const w = toWin(v); if (w) install(w, "child", appAllows, state); } catch (e) {}
                    return v;
                }
            });
        }
    };
    install(window, "page");
})();
