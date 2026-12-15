// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The test harness's guard in embedded pages (desktop/src/harness_web_guard.js,
// TASK-0841): in a harness run, a page OST hosts can't change a calendar
// (fetch, XMLHttpRequest, sendBeacon); its reads, its boot and other sites'
// requests go through untouched. Node's own test runner, no packages:
// `node --test desktop/tests/*.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/harness_web_guard.js", import.meta.url), "utf8");

// A page's window with recording fetch, XMLHttpRequest and sendBeacon,
// the guard run in it.
function page() {
    const sent = [];
    class XMLHttpRequest {
        open(method, url) { this.m = method; this.u = url; }
        setRequestHeader() {}
        send() { sent.push(["xhr", this.m, this.u]); }
    }
    const window = {
        fetch: (input, init) => { sent.push(["fetch", (init && init.method) || "GET", String(input)]); return Promise.resolve("ok"); },
        XMLHttpRequest,
        navigator: { sendBeacon: (url) => { sent.push(["beacon", "POST", url]); return true; } },
    };
    const sandbox = { window, URL, location: { href: "https://outlook.office.com/hosted/calendar/" }, console: { warn() {} } };
    sandbox.XMLHttpRequest = XMLHttpRequest;
    vm.createContext(sandbox);
    vm.runInContext(SOURCE, sandbox);
    return { window, sent };
}

const SVC = a => `https://outlook.office.com/owa/service.svc?action=${a}&app=Calendar`;

test("Outlook's actions that change a calendar are refused, its reads go through", async () => {
    const { window, sent } = page();
    await assert.rejects(window.fetch(SVC("CreateCalendarEvent"), { method: "POST" }), /refused/);
    await assert.rejects(window.fetch(SVC("CancelCalendarEvent"), { method: "POST" }), /refused/);
    // (An action this script doesn't know is a change.)
    await assert.rejects(window.fetch(SVC("MadeUpAction"), { method: "POST" }), /refused/);
    // (The action in a header.)
    await assert.rejects(window.fetch("https://outlook.office.com/owa/service.svc", { method: "POST", headers: { Action: "UpdateCalendarEvent" } }), /refused/);
    assert.equal(await window.fetch(SVC("GetCalendarView"), { method: "POST" }), "ok");
    assert.equal(await window.fetch(SVC("LogDatapoint"), { method: "POST" }), "ok");
    assert.equal(await window.fetch("https://outlook.office.com/owa/startupdata.ashx?app=Calendar&n=0", { method: "POST" }), "ok");
    assert.equal(await window.fetch("https://outlook.office.com/ows/v1/OutlookCloudSettings/settings", { method: "POST" }), "ok");
    assert.deepEqual(sent.map(s => s[2].split("?")[0].split("/").pop()), ["service.svc", "service.svc", "startupdata.ashx", "settings"]);
});

test("the gateway's queries go through, its mutations are refused", async () => {
    const { window } = page();
    const gw = "https://outlook.office.com/outlookgatewayb2/graphql";
    const query = JSON.stringify([{ operationName: "GetScheduleWithLocationFWH", query: "query GetScheduleWithLocationFWH { a }" }]);
    const mutation = JSON.stringify([{ operationName: "UpdateFlexibleWorkingHours", query: "mutation U { a }" }]);
    assert.equal(await window.fetch(gw, { method: "POST", body: query }), "ok");
    await assert.rejects(window.fetch(gw, { method: "POST", body: mutation }), /refused/);
});

test("Graph's and the middle tier's calendar writes are refused, other sites' and reads aren't", async () => {
    const { window } = page();
    await assert.rejects(window.fetch("https://graph.microsoft.com/v1.0/me/events", { method: "POST" }), /refused/);
    await assert.rejects(window.fetch("https://graph.microsoft.com/v1.0/me/onlineMeetings", { method: "POST" }), /refused/);
    await assert.rejects(window.fetch("https://teams.microsoft.com/api/mt/amer/v2.0/me/calendars/events/x/cancel", { method: "PUT" }), /refused/);
    await assert.rejects(window.fetch("https://teams.live.com/api/mt/v2.0/me/calendars/events", { method: "POST" }), /refused/);
    assert.equal(await window.fetch("https://graph.microsoft.com/v1.0/me/calendar/getSchedule", { method: "POST" }), "ok");
    assert.equal(await window.fetch("https://graph.microsoft.com/v1.0/me/events"), "ok");
    assert.equal(await window.fetch("https://graph.microsoft.com/v1.0/chats/19:a@thread.v2/messages", { method: "POST" }), "ok");
    assert.equal(await window.fetch("https://example.com/form", { method: "POST" }), "ok");
});

test("XMLHttpRequest and sendBeacon are held to the same rule", () => {
    const { window, sent } = page();
    const x = new window.XMLHttpRequest();
    x.open("POST", SVC("RespondToCalendarEvent"));
    assert.throws(() => x.send("{}"), /refused/);
    const r = new window.XMLHttpRequest();
    r.open("POST", SVC("GetCalendarEvent"));
    r.send("{}");
    assert.equal(window.navigator.sendBeacon(SVC("ForwardCalendarEvent")), false);
    assert.equal(window.navigator.sendBeacon(SVC("LogDatapoint")), true);
    assert.deepEqual(sent.map(s => s[0]), ["xhr", "beacon"]);
});
