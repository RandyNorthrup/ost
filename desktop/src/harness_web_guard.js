// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The test harness's guard in embedded pages (TASK-0841). OST adds this
// script to every page and frame in a harness run only (a test-harness
// build started with a harness flag). The requests OST itself sends pass
// its own check (src/api/harness_guard.rs); a page's go out from Qt
// WebEngine, which that check doesn't see, so this holds a page's calendar
// changes to the same rule as far as a page can tell:
//  - everyone the request's body names (any shape: addresses under any
//    key, a person known only by an MRI or a directory id) must be an OST
//    test account (ost-…@scnetsolutions.com, or OST_HARNESS_ACCOUNTS's),
//    else refused; a person named by id (a user MRI, a directory id under
//    an attendee- or participant-like key) is refused, since a page can't
//    look them up;
//  - a body that can't be read (not JSON, a Blob, FormData) is refused;
//  - a change to an existing event (an Outlook ItemId, a Graph or middle
//    tier event id): the people already on it can't be read from a page,
//    so the guard asks OST (TASK-0844). The request goes, as the page would
//    send it, to the frame's host (app_host.js, in the top page's isolated
//    world), which asks OST's own check (src/api/harness_guard.rs
//    check_page); the answer, for this question only and signed with this
//    run's key, lets that one request through or not. No answer (no host,
//    a closed page, 15 s), a wrong signature or a synchronous request
//    (XMLHttpRequest's, sendBeacon) refuses it;
//  - a new event naming only test accounts goes through (Outlook's hosted
//    New event saves as Teams' does).
// Calendar changes: Outlook's service.svc actions other than reads and
// telemetry, its gateway's GraphQL mutations and other calendar writes,
// Graph's calendar and Teams meeting writes, Teams' middle tier's calendar
// writes. Anything else goes through untouched.
//
// What a page can still do between the question and OST's answer, and what
// holds (TASK-0844, Codex on #926):
//  - fetch: the request is copied (a Request made from its arguments:
//    address, method, headers, body bytes) before it is checked, and that
//    copy is what is sent; a Request object, a Headers object or a body
//    the page changes afterwards changes nothing. A body stream or
//    FormData can't be read and is refused.
//  - XMLHttpRequest: open() again or abort() drops the request (an abort
//    ends it for the page as one after send() does); the guard keeps
//    each request's state where the page can't reach it;
//    setRequestHeader() and withCredentials throw and drop it; the body's
//    bytes were copied at send(). responseType, overrideMimeType and
//    upload listeners shape only the answer the page gets back; a timeout
//    counts from send(), the wait for OST included.
//  - sendBeacon and synchronous XMLHttpRequest can't wait: a change that
//    would need asking is refused at once.
//  - a form posted to a calendar change (its submit event, form.submit()):
//    form fields can't be checked, refused.
//  - the answer: only a real message (isTrusted) from the top page, for a
//    question asked and not yet answered; signed over the question's id,
//    the verdict and the request itself, so a yes OST gave another
//    request, even under the same id, doesn't verify. OST answers an id
//    asked before with a no. The crypto functions are bound when the guard
//    starts, before the page's scripts.
//  - frames: OST adds the guard to every frame of a page.
// Out of reach of a script in the page's own world, and not seen from
// Outlook's or Teams' pages: requests a Worker or service worker sends
// itself, a frame the page makes without the guard (about:blank written
// by script), and a page replacing the JavaScript built-ins (Promise,
// Function.prototype, typed arrays) on purpose before or around the
// guard's calls. The guard holds a page's own requests to the rule; it is
// not a sandbox against a page written to get round it.
(function () {
    "use strict";
    const READ_ACTIONS = /^(Get|Find|Subscribe|Unsubscribe|Log|Ping|KeepAlive)/;

    // A header's value in any form fetch takes: a Headers, [name, value]
    // pairs, or a plain object.
    function header(headers, name) {
        if (!headers) return "";
        if (typeof headers.get === "function") return headers.get(name) || "";
        if (Array.isArray(headers)) {
            for (const h of headers)
                if (Array.isArray(h) && String(h[0]).toLowerCase() === name) return String(h[1]);
            return "";
        }
        for (const k of Object.keys(headers))
            if (k.toLowerCase() === name) return String(headers[k]);
        return "";
    }

    // Whether a GraphQL body only reads (every operation a query).
    function graphqlReads(body) {
        let v;
        try { v = JSON.parse(String(body)); } catch (e) { return false; }
        const ops = Array.isArray(v) ? v : [v];
        return ops.length > 0 && ops.every(o => o && typeof o.query === "string" && /^\s*(query\b|\{)/.test(o.query));
    }

    // The test accounts besides the test tenant's (OST fills this in).
    const EXTRA = "__OST_HARNESS_ACCOUNTS__";
    // The key OST signs its answers with (OST fills this in: TASK-0844).
    const KEY = "__OST_HARNESS_KEY__";
    const ADDRESS_KEYS = ["address", "email", "emailaddress", "mail", "upn", "userprincipalname", "organizeraddress", "emailaddressstring"];
    const EVENT_ID_KEYS = ["EventId", "ItemId", "ParentItemId", "CalendarItemId", "AssociatedCalendarItemId"];

    function isTestAccount(a) {
        a = String(a).trim().replace(/^(mailto|smtp):/i, "").toLowerCase();
        if (Array.isArray(EXTRA) && EXTRA.indexOf(a) >= 0) return true;
        const at = a.indexOf("@");
        return at > 4 && a.slice(at + 1) === "scnetsolutions.com" && /^ost-[a-z0-9-]+$/.test(a.slice(0, at));
    }

    function mailLike(s) {
        s = String(s).trim().replace(/^mailto:/i, "");
        const at = s.indexOf("@");
        if (at <= 0 || /\s/.test(s)) return false;
        const local = s.slice(0, at), domain = s.slice(at + 1);
        return local.indexOf(":") < 0 && domain.indexOf(".") >= 0 && !/^(thread|unq)\./.test(domain);
    }

    function hasAddress(o) {
        return Object.keys(o).some(k => ADDRESS_KEYS.indexOf(k.toLowerCase()) >= 0 && typeof o[k] === "string" && o[k].indexOf("@") >= 0);
    }

    // Keys whose value lists or describes people (as the Rust guard's
    // PEOPLE_KEY_PARTS and PEOPLE_KEYS_EXACT).
    const PEOPLE_KEY_PARTS = ["attendee", "participant", "organizer", "invitee", "guest", "recipient", "member", "people", "presenter"];
    const PEOPLE_KEYS_EXACT = ["to", "cc", "bcc", "required", "optional", "resources", "identity", "user", "mailbox"];
    const GUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
    function idKey(k) { return ["id", "objectid", "oid", "userid", "aadobjectid", "tenantuserid"].indexOf(k) >= 0 || /ids$/.test(k); }

    // How many people a value names by id (user MRIs 8:…, directory ids
    // under an id key) inside an attendee- or participant-like value.
    function personIds(v) {
        let n = 0;
        (function walk(x, inPeople, key) {
            if (typeof x === "string") {
                if (inPeople && (/^8:./.test(x.trim()) || (idKey(key) && GUID.test(x.trim())))) n++;
            } else if (Array.isArray(x)) {
                for (const y of x) walk(y, inPeople, key);
            } else if (x && typeof x === "object") {
                for (const k of Object.keys(x)) {
                    const l = k.toLowerCase();
                    walk(x[k], inPeople || PEOPLE_KEYS_EXACT.indexOf(l) >= 0 || PEOPLE_KEY_PARTS.some(p => l.indexOf(p) >= 0), l);
                }
            }
        })(v, false, "");
        return n;
    }

    // How many people a JSON value names who aren't OST test accounts.
    function nonTest(v) {
        let n = 0;
        (function walk(x) {
            if (Array.isArray(x)) {
                for (const y of x) {
                    if (typeof y === "string") { if (mailLike(y) && !isTestAccount(y)) n++; }
                    else walk(y);
                }
            } else if (x && typeof x === "object") {
                if (typeof x.mri === "string" && x.mri.indexOf("8:") === 0 && !hasAddress(x)) n++;
                if (x.identity && typeof x.identity === "object" && x.identity.user && !hasAddress(x)) n++;
                for (const k of Object.keys(x)) {
                    const y = x[k];
                    if (typeof y === "string") {
                        if (ADDRESS_KEYS.indexOf(k.toLowerCase()) >= 0) { if (y.indexOf("@") >= 0 && !isTestAccount(y)) n++; }
                        else if (mailLike(y) && !isTestAccount(y)) n++;
                    } else walk(y);
                }
            }
        })(v);
        return n;
    }

    // Whether an Outlook body names an existing event (an ItemId under
    // an event's field).
    function namesEvent(v) {
        let found = false;
        (function walk(x, key) {
            if (found || !x || typeof x !== "object") return;
            if (!Array.isArray(x) && EVENT_ID_KEYS.indexOf(key) >= 0 && x.__type === "ItemId:#Exchange" && x.Id) { found = true; return; }
            for (const k of Object.keys(x)) walk(x[k], Array.isArray(x) ? key : k);
        })(v, "");
        return found;
    }

    // A request's body as JSON: its body, or Outlook's x-owa-urlpostdata.
    function bodyJson(body, postData) {
        for (const t of [body, postData ? (() => { try { return decodeURIComponent(postData); } catch (e) { return ""; } })() : ""]) {
            if (typeof t !== "string" || !t) continue;
            try { return JSON.parse(t); } catch (e) { /* not JSON */ }
        }
        return null;
    }

    // The address a relative one is resolved against: the document's base
    // URL (a <base href> included), as native fetch and XMLHttpRequest
    // resolve it (Codex on #926), else the page's own address. (Its getter
    // is kept now, before the page's scripts run.)
    const baseDesc = typeof Node === "function" && Node.prototype ? Object.getOwnPropertyDescriptor(Node.prototype, "baseURI") : null;
    function base() {
        try {
            const b = baseDesc && typeof baseDesc.get === "function" && typeof document === "object" && document ? baseDesc.get.call(document) : "";
            if (b) return String(b);
        } catch (e) { /* no document here */ }
        return location.href;
    }

    // What a page's request is: null when it isn't a calendar change, else
    // { event }: whether it changes an existing event.
    function calendarChange(method, url, action, body) {
        method = String(method || "GET").toUpperCase();
        if (method === "GET" || method === "HEAD" || method === "OPTIONS") return null;
        let u;
        try { u = new URL(String(url), base()); } catch (e) { return null; }
        const host = u.hostname.toLowerCase(), path = u.pathname.toLowerCase();
        if (/^outlook\.(office|office365|live)\.com$/.test(host)) {
            if (/\/(startupdata|sessiondata)\.ashx$|\/lang\.owa$|findmeetingtimes$/.test(path)) return null;
            if (path.indexOf("/service.svc") >= 0)
                return READ_ACTIONS.test(u.searchParams.get("action") || action || "") ? null : { event: false };
            if (path.indexOf("graphql") >= 0) return graphqlReads(body) ? null : { event: false };
            // (Its other writes: those of a calendar or its events.)
            return /calendar|event|meeting/.test(path) ? { event: false } : null;
        }
        if (host === "graph.microsoft.com") {
            if (!/\/(events|calendar|calendars|calendarview|calendargroups|onlinemeetings)(\/|$)/.test(path) || /\/(getschedule|findmeetingtimes)$/.test(path)) return null;
            return { event: /\/events\/[^/]+/.test(path) || /\/onlinemeetings\/[^/]+/.test(path) };
        }
        if (/(^|\.)teams\.(microsoft\.com|cloud\.microsoft|live\.com)$/.test(host) && path.indexOf("/api/mt/") >= 0) {
            if (!/\/(calendars|groups)\//.test(path) || /\/(schedules|findmeetingtimes)$/.test(path)) return null;
            return { event: /\/events\/[^/]+/.test(path) || /\/groups\//.test(path) };
        }
        return null;
    }

    // A body that can't be read as text where it's checked (a Blob or
    // FormData given to XMLHttpRequest or sendBeacon): a calendar change
    // with one is refused, since its people can't be checked.
    const UNREADABLE = {};

    // A body as text, at once: a string, URL parameters, bytes; else
    // UNREADABLE ("" for none).
    function bodyText(body) {
        if (body === undefined || body === null) return "";
        if (typeof body === "string") return body;
        if (typeof URLSearchParams === "function" && body instanceof URLSearchParams) return String(body);
        try {
            if (typeof ArrayBuffer === "function" && (body instanceof ArrayBuffer || ArrayBuffer.isView(body)))
                return new TextDecoder().decode(body);
        } catch (e) { /* not bytes */ }
        return UNREADABLE;
    }

    // Whether a fetch's own body is one the guard reads: none, text, bytes
    // or a Blob (else, a FormData or a stream, it is refused as unreadable).
    function readableBody(init) {
        const body = init && "body" in init ? init.body : undefined;
        if (body === undefined || body === null) return true;
        if (typeof body.text === "function" && typeof body.arrayBuffer === "function") return true;
        return bodyText(body) !== UNREADABLE;
    }

    // What becomes of a page's request (see the top): "pass", "refuse",
    // or "ask" (a change to an existing event whose body names only test
    // accounts: OST reads the people already on it).
    function verdict(method, url, action, body, postData) {
        const change = calendarChange(method, url, action, body === UNREADABLE ? "" : body);
        if (!change) return "pass";
        if (body === UNREADABLE) return "refuse";
        const json = bodyJson(body, postData);
        // A body that isn't JSON (form fields, text): its people can't be
        // checked (fail closed).
        if (json === null && typeof body === "string" && body.trim() !== "") return "refuse";
        if (json && (nonTest(json) > 0 || personIds(json) > 0)) return "refuse";
        return change.event || (json !== null && namesEvent(json)) ? "ask" : "pass";
    }

    // ── Asking OST about a change to an existing event (TASK-0844) ──────
    // What the page could replace later is kept now: the guard runs before
    // any of the page's own scripts.
    const ASK_MS = 15000;
    const ASK_MAX_BODY = 1024 * 1024;
    const top = window.top;
    const subtle = window.crypto && window.crypto.subtle;
    // (Bound now: a page replacing SubtleCrypto's methods later changes
    // nothing here.)
    const importKey = subtle && typeof subtle.importKey === "function" ? subtle.importKey.bind(subtle) : null;
    const hmac = subtle && typeof subtle.sign === "function" ? subtle.sign.bind(subtle) : null;
    const random = window.crypto && typeof window.crypto.getRandomValues === "function" ? window.crypto.getRandomValues.bind(window.crypto) : null;
    const listen = typeof window.addEventListener === "function" ? window.addEventListener.bind(window) : null;
    const setTimer = typeof window.setTimeout === "function" ? window.setTimeout.bind(window) : null;
    const Encoder = typeof TextEncoder === "function" ? TextEncoder : null;
    const Bytes = Uint8Array;
    // The questions waiting for an answer, by id (an object with no
    // prototype: nothing a page can hook).
    const asked = Object.create(null);
    let keyed = null;
    const HEX = "0123456789abcdef";

    // `n` bytes as lowercase hex (indexing only, no method a page could
    // replace).
    function hex(bytes, n) {
        const u = new Bytes(bytes);
        let s = "";
        for (let i = 0; i < n; i++) s += HEX[u[i] >> 4] + HEX[u[i] & 15];
        return s;
    }

    // What OST signs for an answer: the question's id, the verdict and the
    // request itself (method, address, action, x-owa-urlpostdata, body,
    // each as its length and text), so a yes is good for that request only
    // (Codex on #926). Rust's page_answer_sig makes the same text.
    function signedText(id, ok, q) {
        let t = "ost-harness-check|" + id + "|" + (ok ? "ok" : "no");
        for (const f of [q.method, q.url, q.action, q.postData, q.body]) t += "|" + f.length + ":" + f;
        return t;
    }

    // Whether `sig` is OST's signature (HMAC-SHA-256 under KEY, lowercase
    // hex) on answer `ok` to question `q`.
    function signed(q, ok, sig) {
        if (typeof KEY !== "string" || !KEY || typeof sig !== "string" || sig.length !== 64) return Promise.resolve(false);
        const enc = new Encoder();
        keyed = keyed || importKey("raw", enc.encode(KEY), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
        return keyed
            .then(k => hmac("HMAC", k, enc.encode(signedText(q.id, ok, q))))
            .then(m => hex(m, 32) === sig, () => false);
    }

    if (listen) listen("message", e => {
        const a = e && e.data && e.data.ostHarnessAnswer;
        // (Only the top page's host answers, in a real message, not one a
        // page dispatched; and only a question asked.)
        if (!e.isTrusted || !a || typeof a !== "object" || e.source !== top || typeof a.id !== "string") return;
        const w = asked[a.id];
        if (!w) return;
        delete asked[a.id];
        const ok = a.ok === true;
        signed(w.q, ok, a.sig).then(good => w.resolve(ok && good));
    });

    // OST's answer to whether this change may go: true or false, never
    // an error.
    function ask(method, url, action, body, postData) {
        if (!top || typeof top.postMessage !== "function" || !importKey || !hmac || !random || !listen || !setTimer || !Encoder) return Promise.resolve(false);
        if (typeof body !== "string" || body.length > ASK_MAX_BODY) return Promise.resolve(false);
        let href;
        try { href = new URL(String(url), base()).href; } catch (e) { return Promise.resolve(false); }
        const id = hex(random(new Bytes(16)), 16);
        const q = { id: id, method: String(method).toUpperCase(), url: href, action: String(action || ""), postData: String(postData || ""), body: body };
        return new Promise(resolve => {
            asked[id] = { q: q, resolve: resolve };
            setTimer(() => { if (asked[id]) { delete asked[id]; resolve(false); } }, ASK_MS);
            try {
                top.postMessage({ ostHarnessCheck: q }, "*");
            } catch (e) {
                delete asked[id];
                resolve(false);
            }
        });
    }

    function refused(method, url) {
        console.warn("OST harness: refused a calendar change from a page: " + String(method).toUpperCase() + " " + String(url).split("?")[0]);
    }

    // (Kept now, before the page's scripts run: the abort listener the
    // wait for OST adds to a request's signal.)
    const ET = typeof EventTarget === "function" ? EventTarget.prototype : null;
    const onSignal = ET && typeof ET.addEventListener === "function" ? ET.addEventListener : null;
    const offSignal = ET && typeof ET.removeEventListener === "function" ? ET.removeEventListener : null;

    const fetch0 = window.fetch;
    if (typeof fetch0 === "function") {
        window.fetch = function (input, init) {
            const req = input && typeof input === "object" && "url" in input ? input : null;
            const method = (init && init.method) || (req && req.method) || "GET";
            const url = req ? req.url : input;
            const action = header(init && init.headers, "action") || header(req && req.headers, "action");
            // Decided first from the method, the address and the action
            // header alone: a request that can't be a calendar change goes to
            // native fetch untouched, with the page's own arguments (no copy,
            // no Request of the guard's), so it behaves exactly as native
            // (Codex on #926). (A GraphQL post can't be told from a read
            // without its body: it counts as a change here and is read.)
            if (!calendarChange(method, url, action, "")) return fetch0.apply(this, arguments);
            // The request as it is now, copied (its body's bytes and its
            // headers): what is checked and, if it may go, what is sent.
            // A body the page changes afterwards changes nothing (Codex on
            // #926).
            let snap;
            try {
                snap = new Request(req || new URL(String(url), base()).href, init);
            } catch (e) {
                refused(method, url);
                return Promise.reject(new TypeError("OST harness: a calendar change from a page is refused"));
            }
            const self = this;
            const m = snap.method, u = snap.url;
            const a = snap.headers.get("action") || "", pd = snap.headers.get("x-owa-urlpostdata") || "";
            // An abort, before or while the guard reads the body and asks OST,
            // ends the request at once with the signal's reason, as native
            // fetch does; nothing is sent when the answer comes. (Once sent,
            // native fetch has the signal itself.)
            const signal = snap.signal;
            if (signal && signal.aborted) return Promise.reject(signal.reason);
            let gone = false, stop = null;
            const aborted = new Promise((_, reject) => {
                if (!signal || !onSignal) return;
                stop = () => { gone = true; reject(signal.reason); };
                onSignal.call(signal, "abort", stop);
            });
            const read = readableBody(init) ? snap.clone().text().catch(() => UNREADABLE) : Promise.resolve(UNREADABLE);
            const work = read.then(text => {
                const v = verdict(m, u, a, text, pd);
                return v === "ask" ? ask(m, u, a, text, pd).then(ok => ok ? "pass" : "refuse") : v;
            }).then(v => {
                if (stop && offSignal) offSignal.call(signal, "abort", stop);
                if (gone) return undefined;
                if (v !== "pass") {
                    refused(m, u);
                    throw new TypeError("OST harness: a calendar change from a page is refused");
                }
                return fetch0.call(self, snap);
            });
            // (The page hears of whichever comes first; an abort's rejection
            // of the work, when it lost, is not left unhandled.)
            work.catch(() => undefined);
            aborted.catch(() => undefined);
            return Promise.race([work, aborted]);
        };
    }

    const XHR = window.XMLHttpRequest;
    if (typeof XHR === "function") {
        const open0 = XHR.prototype.open, header0 = XHR.prototype.setRequestHeader, send0 = XHR.prototype.send;
        const abort0 = XHR.prototype.abort;
        // Each request's state (address, the action and x-owa-urlpostdata
        // headers as set, asked, dropped) is kept here, where the page
        // can't reach it: what OST is asked about is what native XHR has
        // (Codex on #926).
        const STATE = new WeakMap();
        const state = WeakMap.prototype.get.bind(STATE), keep = WeakMap.prototype.set.bind(STATE);
        // The state a refused request was left in (see failed below): an
        // open() starts afresh.
        const FAILED_STATE = ["readyState", "status", "statusText", "response", "responseText", "responseURL"];
        // (The native timeout, read before the guard's own below replaces it.)
        const tmo = Object.getOwnPropertyDescriptor(XHR.prototype, "timeout");
        XHR.prototype.open = function (method, url, async) {
            const was = state(this);
            if (was && was.failed) for (const k of FAILED_STATE) delete this[k];
            // (The page's own timeout back in the native property: a yes
            // in time left what was left of it there.)
            if (was && was.pageTimeout !== undefined && tmo && typeof tmo.set === "function") {
                try { tmo.set.call(this, was.pageTimeout); } catch (e) { /* as it was */ }
            }
            keep(this, { method: method, url: url, action: "", postData: "", sync: arguments.length > 2 && !async });
            return open0.apply(this, arguments);
        };
        // A refused request ends as a network error does: DONE (readyState
        // 4, status 0), then readystatechange, error and loadend, so a page
        // waiting for readyState 4 hears of it (Codex on #926). One aborted
        // while OST is asked ends as an abort after send() does: DONE,
        // readystatechange, abort, loadend, then UNSENT. Native send()
        // never ran, so the state is the guard's own.
        function ended(xhr, h, how) {
            h.failed = true;
            const done = { readyState: 4, status: 0, statusText: "", response: "", responseText: "", responseURL: "" };
            for (const k of FAILED_STATE) {
                try { Object.defineProperty(xhr, k, { configurable: true, enumerable: false, get: () => done[k] }); } catch (e) { /* kept as it was */ }
            }
            const events = [() => new Event("readystatechange"), () => new ProgressEvent(how), () => new ProgressEvent("loadend")];
            for (const make of events) {
                try { xhr.dispatchEvent(make()); } catch (e) { /* no events here */ }
            }
            if (how === "abort") done.readyState = 0;
        }
        XHR.prototype.setRequestHeader = function (name, value) {
            // A header added while OST is asked would go unchecked: as a
            // sent request's would, it throws, and the request is dropped
            // (Codex on #926).
            const h = state(this);
            if (h && h.asked) {
                h.dropped = true;
                refused(h.method, h.url);
                throw new TypeError("OST harness: a header added after send() is refused");
            }
            const n = String(name).toLowerCase();
            if (h && n === "action") h.action = String(value);
            if (h && n === "x-owa-urlpostdata") h.postData = String(value);
            return header0.apply(this, arguments);
        };
        // withCredentials (which cookies go) changed while OST is asked:
        // refused the same way. (What else a page may still set then,
        // responseType, overrideMimeType, upload listeners, only shapes
        // the answer it gets back, not the request; a timeout, below.)
        const creds = Object.getOwnPropertyDescriptor(XHR.prototype, "withCredentials");
        if (creds && typeof creds.set === "function" && creds.configurable) {
            Object.defineProperty(XHR.prototype, "withCredentials", {
                configurable: true, enumerable: creds.enumerable, get: creds.get,
                set: function (v) {
                    const h = state(this);
                    if (h && h.asked) {
                        h.dropped = true;
                        refused(h.method, h.url);
                        throw new TypeError("OST harness: withCredentials changed after send() is refused");
                    }
                    creds.set.call(this, v);
                },
            });
        }
        // The page's timeout counts from its send(), the wait for OST
        // included (Codex on #926): a request whose timeout runs out while
        // OST is asked ends as a timeout does (DONE, readystatechange,
        // timeout, loadend) and isn't sent on a later yes; one answered yes
        // in time goes with what is left of it. A timeout the page sets
        // while OST is asked is read when it is set; the page reads back
        // the value it set.
        const now = typeof Date.now === "function" ? Date.now.bind(Date) : () => new Date().getTime();
        function timeoutOf(xhr, h) {
            let t = h.pageTimeout;
            if (t === undefined) { try { t = Number(xhr.timeout); } catch (e) { t = 0; } }
            return t > 0 ? t : 0;
        }
        function expiry(xhr, h) {
            if (state(xhr) !== h || h.dropped || h.sent || h.failed || !setTimer) return;
            const t = timeoutOf(xhr, h);
            if (!t) return;
            const left = h.since + t - now();
            if (left > 0) { setTimer(() => expiry(xhr, h), left); return; }
            h.dropped = true;
            ended(xhr, h, "timeout");
        }
        if (tmo && typeof tmo.set === "function" && tmo.configurable) {
            Object.defineProperty(XHR.prototype, "timeout", {
                configurable: true, enumerable: tmo.enumerable,
                get: function () { const h = state(this); return h && h.pageTimeout !== undefined ? h.pageTimeout : tmo.get.call(this); },
                set: function (v) {
                    const h = state(this);
                    if (h && h.asked && !h.sent) { h.pageTimeout = Number(v) > 0 ? Number(v) : 0; expiry(this, h); return; }
                    // Set after a yes sent it: one deadline, the page's
                    // send() + the value, though native XHR counts from its
                    // own later send (Codex on #926); one already past is
                    // native's own timeout at once (1 ms, long gone).
                    if (h && h.asked && h.sent) {
                        const t = Number(v) > 0 ? Number(v) : 0;
                        h.pageTimeout = t;
                        tmo.set.call(this, t ? Math.max(1, h.since + t - h.nativeAt) : 0);
                        return;
                    }
                    if (h) h.pageTimeout = undefined;
                    tmo.set.call(this, v);
                },
            });
        }
        // An abort while OST is asked drops the request: nothing is sent
        // when the answer comes.
        if (typeof abort0 === "function") {
            XHR.prototype.abort = function () {
                const h = state(this);
                // (Waiting for OST: native send() never ran, so native
                // abort() would end it silently; the page hears of it as
                // after a send.)
                const waiting = h && h.asked && !h.sent && !h.dropped && !h.failed;
                if (h) h.dropped = true;
                const r = abort0.apply(this, arguments);
                if (waiting) ended(this, h, "abort");
                return r;
            };
        }
        // A copy of a body XMLHttpRequest can send, as it is now: what is
        // checked and, once OST says yes, what is sent (Codex on #926).
        function copyBody(b) {
            if (typeof URLSearchParams === "function" && b instanceof URLSearchParams) return new URLSearchParams(b);
            try {
                if (typeof ArrayBuffer === "function" && b instanceof ArrayBuffer) return b.slice(0);
                if (typeof ArrayBuffer === "function" && ArrayBuffer.isView(b)) return new Uint8Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
            } catch (e) { /* not bytes */ }
            return b;
        }
        XHR.prototype.send = function (body) {
            const h = state(this);
            // (Decided first from the method, the address and the action
            // header: one that can't be a calendar change goes to native
            // send() untouched, as fetch's does.)
            if (!h || !calendarChange(h.method, h.url, h.action, "")) return send0.apply(this, arguments);
            const sent = copyBody(body);
            const text = bodyText(sent);
            const v = verdict(h.method, h.url, h.action, text, h.postData);
            // (A synchronous request can't wait for OST's answer.)
            if (v === "refuse" || (v === "ask" && h.sync)) {
                refused(h.method, h.url);
                throw new TypeError("OST harness: a calendar change from a page is refused");
            }
            if (v === "pass") return send0.apply(this, arguments);
            // Sent once OST says it may go; else it fails as a network
            // error does (error, then loadend).
            const xhr = this;
            h.asked = true;
            h.since = now();
            expiry(xhr, h);
            ask(h.method, h.url, h.action, text, h.postData).then(ok => {
                // Only the request OST was asked about: not one the page
                // has opened since, nor one it aborted or that timed out;
                // and its body as checked.
                if (state(xhr) !== h || h.dropped) return undefined;
                if (ok) {
                    // (The native timeout always written: what is left of
                    // the page's, or 0 when it has none, also one it
                    // cleared while OST was asked.)
                    const t = timeoutOf(xhr, h), at = now();
                    const left = t ? h.since + t - at : 0;
                    if (t && left <= 0) { h.dropped = true; ended(xhr, h, "timeout"); return undefined; }
                    h.pageTimeout = t;
                    try { if (tmo && typeof tmo.set === "function") tmo.set.call(xhr, left); } catch (e) { /* as it was */ }
                    h.sent = true;
                    h.nativeAt = at;
                    return send0.call(xhr, sent);
                }
                refused(h.method, h.url);
                ended(xhr, h, "error");
            });
            return undefined;
        };
    }

    // A form posted to a calendar change: its body (form fields) can't be
    // checked, so it is refused, whether sent by its submit event
    // (requestSubmit, a submit button) or by form.submit(), which fires
    // none.
    function formChange(form) {
        if (!form || typeof form !== "object") return false;
        const method = String(form.method || "get").toUpperCase();
        return method === "POST" && verdict(method, form.action, "", UNREADABLE, "") !== "pass";
    }
    if (listen) listen("submit", e => {
        const form = e && e.target;
        if (!formChange(form)) return;
        e.preventDefault();
        refused("POST", form.action);
    }, true);
    const Form = window.HTMLFormElement;
    if (typeof Form === "function" && typeof Form.prototype.submit === "function") {
        const submit0 = Form.prototype.submit;
        Form.prototype.submit = function () {
            if (formChange(this)) {
                refused("POST", this.action);
                throw new TypeError("OST harness: a calendar change from a page is refused");
            }
            return submit0.apply(this, arguments);
        };
    }

    const nav = window.navigator;
    if (nav && typeof nav.sendBeacon === "function") {
        const beacon0 = nav.sendBeacon;
        nav.sendBeacon = function (url, data) {
            // (A beacon can't wait for OST's answer.)
            if (verdict("POST", url, "", bodyText(data), "") !== "pass") {
                refused("POST", url);
                return false;
            }
            return beacon0.apply(this, arguments);
        };
    }
})();
