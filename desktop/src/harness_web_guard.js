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
//    tier event id) is refused: the people already on it can't be read
//    from a page;
//  - a new event naming only test accounts goes through (Outlook's hosted
//    New event saves as Teams' does).
// Calendar changes: Outlook's service.svc actions other than reads and
// telemetry, its gateway's GraphQL mutations and other calendar writes,
// Graph's calendar and Teams meeting writes, Teams' middle tier's calendar
// writes. Anything else goes through untouched.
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

    // What a page's request is: null when it isn't a calendar change, else
    // { event }: whether it changes an existing event.
    function calendarChange(method, url, action, body) {
        method = String(method || "GET").toUpperCase();
        if (method === "GET" || method === "HEAD" || method === "OPTIONS") return null;
        let u;
        try { u = new URL(String(url), location.href); } catch (e) { return null; }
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

    // A fetch's body as text, read as the request will send it: its init's
    // body, else the Request's own (a clone's), Blobs included.
    function fetchBodyText(init, req) {
        const body = init && "body" in init ? init.body : undefined;
        if (body !== undefined && body !== null) {
            if (typeof body.text === "function" && typeof body.arrayBuffer === "function") return body.text();
            return Promise.resolve(bodyText(body));
        }
        if (req && typeof req.clone === "function") return req.clone().text().catch(() => UNREADABLE);
        return Promise.resolve("");
    }

    // Whether a page's request is refused (see the top).
    function refuses(method, url, action, body, postData) {
        const change = calendarChange(method, url, action, body === UNREADABLE ? "" : body);
        if (!change) return false;
        if (body === UNREADABLE) return true;
        const json = bodyJson(body, postData);
        // A body that isn't JSON (form fields, text): its people can't be
        // checked (fail closed).
        if (json === null && typeof body === "string" && body.trim() !== "") return true;
        if (json && (nonTest(json) > 0 || personIds(json) > 0)) return true;
        return change.event || (json !== null && namesEvent(json));
    }

    function refused(method, url) {
        console.warn("OST harness: refused a calendar change from a page: " + String(method).toUpperCase() + " " + String(url).split("?")[0]);
    }

    const fetch0 = window.fetch;
    if (typeof fetch0 === "function") {
        window.fetch = function (input, init) {
            const req = input && typeof input === "object" && "url" in input ? input : null;
            const method = (init && init.method) || (req && req.method) || "GET";
            const url = req ? req.url : input;
            const action = header(init && init.headers, "action") || header(req && req.headers, "action");
            const postData = header(init && init.headers, "x-owa-urlpostdata") || header(req && req.headers, "x-owa-urlpostdata");
            // (Only what could be a calendar change waits for its body.)
            if (!calendarChange(method, url, action, "") && String(url).indexOf("graphql") < 0) return fetch0.apply(this, arguments);
            const self = this, args = arguments;
            return fetchBodyText(init, req).then(text => {
                if (refuses(method, url, action, text, postData)) {
                    refused(method, url);
                    throw new TypeError("OST harness: a calendar change from a page is refused");
                }
                return fetch0.apply(self, args);
            });
        };
    }

    const XHR = window.XMLHttpRequest;
    if (typeof XHR === "function") {
        const open0 = XHR.prototype.open, header0 = XHR.prototype.setRequestHeader, send0 = XHR.prototype.send;
        XHR.prototype.open = function (method, url) {
            this.__ostHarness = { method: method, url: url, action: "", postData: "" };
            return open0.apply(this, arguments);
        };
        XHR.prototype.setRequestHeader = function (name, value) {
            const n = String(name).toLowerCase();
            if (this.__ostHarness && n === "action") this.__ostHarness.action = String(value);
            if (this.__ostHarness && n === "x-owa-urlpostdata") this.__ostHarness.postData = String(value);
            return header0.apply(this, arguments);
        };
        XHR.prototype.send = function (body) {
            const h = this.__ostHarness;
            if (h && refuses(h.method, h.url, h.action, bodyText(body), h.postData)) {
                refused(h.method, h.url);
                throw new TypeError("OST harness: a calendar change from a page is refused");
            }
            return send0.apply(this, arguments);
        };
    }

    const nav = window.navigator;
    if (nav && typeof nav.sendBeacon === "function") {
        const beacon0 = nav.sendBeacon;
        nav.sendBeacon = function (url, data) {
            if (refuses("POST", url, "", bodyText(data), "")) {
                refused("POST", url);
                return false;
            }
            return beacon0.apply(this, arguments);
        };
    }
})();
