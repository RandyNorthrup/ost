// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The test harness's guard in embedded pages (TASK-0841). OST adds this
// script to every page and frame in a harness run only (a test-harness
// build started with a harness flag): there, a page OST hosts (Outlook's
// hosted calendar and its New event, anything else) can't change a
// calendar, so a harness run can't invite anyone through a page. The
// requests OST itself sends pass its own check (src/api/harness_guard.rs);
// a page's go out from Qt WebEngine, which that check doesn't see, so here
// they're refused outright: Outlook's service.svc actions other than reads
// (Get…, Find…, Subscribe…, the page's Log… telemetry and keep-alives),
// Outlook's gateway GraphQL mutations, its other calendar writes, Graph's calendar
// and Teams meeting writes, and Teams' middle tier's calendar writes.
(function () {
    "use strict";
    const READ_ACTIONS = /^(Get|Find|Subscribe|Unsubscribe|Log|Ping|KeepAlive)/;

    function header(headers, name) {
        if (!headers) return "";
        if (typeof headers.get === "function") return headers.get(name) || "";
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

    // Whether a page's request would change a calendar.
    function refuses(method, url, action, body) {
        method = String(method || "GET").toUpperCase();
        if (method === "GET" || method === "HEAD" || method === "OPTIONS") return false;
        let u;
        try { u = new URL(String(url), location.href); } catch (e) { return false; }
        const host = u.hostname.toLowerCase(), path = u.pathname.toLowerCase();
        if (/^outlook\.(office|office365|live)\.com$/.test(host)) {
            if (/\/(startupdata|sessiondata)\.ashx$|\/lang\.owa$|findmeetingtimes$/.test(path)) return false;
            if (path.indexOf("/service.svc") >= 0)
                return !READ_ACTIONS.test(u.searchParams.get("action") || action || "");
            if (path.indexOf("graphql") >= 0) return !graphqlReads(body);
            // (Its other writes: those of a calendar or its events.)
            return /calendar|event|meeting/.test(path);
        }
        if (host === "graph.microsoft.com")
            return /\/(events|calendar|calendars|calendarview|calendargroups|onlinemeetings)(\/|$)/.test(path)
                && !/\/(getschedule|findmeetingtimes)$/.test(path);
        if (/(^|\.)teams\.(microsoft\.com|cloud\.microsoft|live\.com)$/.test(host) && path.indexOf("/api/mt/") >= 0)
            return /\/(calendars|groups)\//.test(path) && !/\/(schedules|findmeetingtimes)$/.test(path);
        return false;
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
            if (refuses(method, url, action, init && init.body)) {
                refused(method, url);
                return Promise.reject(new TypeError("OST harness: a calendar change from a page is refused"));
            }
            return fetch0.apply(this, arguments);
        };
    }

    const XHR = window.XMLHttpRequest;
    if (typeof XHR === "function") {
        const open0 = XHR.prototype.open, header0 = XHR.prototype.setRequestHeader, send0 = XHR.prototype.send;
        XHR.prototype.open = function (method, url) {
            this.__ostHarness = { method: method, url: url, action: "" };
            return open0.apply(this, arguments);
        };
        XHR.prototype.setRequestHeader = function (name, value) {
            if (this.__ostHarness && String(name).toLowerCase() === "action") this.__ostHarness.action = String(value);
            return header0.apply(this, arguments);
        };
        XHR.prototype.send = function (body) {
            const h = this.__ostHarness;
            if (h && refuses(h.method, h.url, h.action, body)) {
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
            if (refuses("POST", url, "", data)) {
                refused("POST", url);
                return false;
            }
            return beacon0.apply(this, arguments);
        };
    }
})();
