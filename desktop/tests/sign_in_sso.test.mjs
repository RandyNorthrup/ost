// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The sign-in page's wait for the identity broker (qml/sign_in_sso.mjs,
// TASK-0773). The harness's --sso-wait-test runs the same function with
// the real WebSso object.
import { test } from "node:test";
import assert from "node:assert/strict";
import { waitsForSharePoint, whenLookedUp } from "../qml/sign_in_sso.mjs";

function timer() {
    const t = { started: false, handlers: [] };
    t.triggered = { connect: f => t.handlers.push(f) };
    t.start = () => { t.started = true; };
    t.fire = () => t.handlers.forEach(f => f());
    return t;
}

test("no broker object, or a look already done: the page shows at once", () => {
    let shown = 0;
    assert.equal(whenLookedUp(null, () => shown++, timer()), "now");
    assert.equal(whenLookedUp({ lookedUp: true }, () => shown++, timer()), "now");
    assert.equal(shown, 2);
});

test("a look pending: the page shows when it ends, or when the wait runs out", () => {
    const handlers = [];
    const sso = { lookedUp: false, lookedUpChanged: { connect: f => handlers.push(f) } };
    let shown = 0;
    const t = timer();
    assert.equal(whenLookedUp(sso, () => shown++, t), "waiting");
    assert.equal(shown, 0);
    assert.ok(t.started);
    handlers.forEach(f => f());
    assert.equal(shown, 1);
    // The wait running out alone shows it too.
    const t2 = timer();
    let shown2 = 0;
    whenLookedUp({ lookedUp: false, lookedUpChanged: { connect: () => {} } }, () => shown2++, t2);
    t2.fire();
    assert.equal(shown2, 1);
});

test("an object without the change signal is an error, not a silent wait", () => {
    assert.throws(() => whenLookedUp({ lookedUp: false }, () => {}, timer()), TypeError);
});

test("a SharePoint page waits while its sign-in is being fetched, and only then", () => {
    const pages = [
        "https://contoso.sharepoint.com/sites/x/_layouts/15/embed.aspx?UniqueId=1",
        "https://contoso-my.sharepoint.com/personal/a",
        "https://CONTOSO.SHAREPOINT.COM/",
        "https://{teamSiteDomain}{teamSitePath}/_layouts/15/listhome.aspx",
        "https://{mySiteDomain}/_layouts/15/teamslogon.aspx",
        // An app's page that takes the person on to SharePoint.
        "https://example.com/frame?dest=https%3A%2F%2Fcontoso.sharepoint.com%2F",
    ];
    for (const p of pages) {
        assert.equal(waitsForSharePoint({ sharePointPending: true }, p), true, p);
        assert.equal(waitsForSharePoint({ sharePointPending: false }, p), false, p);
        assert.equal(waitsForSharePoint(null, p), false, p);
    }
    for (const p of ["https://forms.office.com/x", "https://loop.cloud.microsoft/", "https://sharepoint.com.example/", "", undefined])
        assert.equal(waitsForSharePoint({ sharePointPending: true }, p), false, String(p));
});
