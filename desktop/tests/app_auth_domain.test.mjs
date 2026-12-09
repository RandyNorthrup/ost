// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// AppAuthWindow.qml's validDomains check (desktop/qml/app_auth_domain.mjs,
// TASK-0483). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { OK_DOMAIN_SOURCE } from "../qml/app_auth_domain.mjs";

// As the host page runs it.
const okDomain = new Function(`${OK_DOMAIN_SOURCE}\nreturn okDomain;`)();

test("addresses on the app's domains pass", () => {
    const d = ["*.contoso.com", "auth.fabrikam.com", "https://login.example.org/"];
    for (const u of [
        "https://app.contoso.com",
        "https://app.contoso.com/",
        "https://APP.Contoso.com/signin?width=600&height=535",
        "https://app.contoso.com?x=1",
        "https://auth.fabrikam.com/start",
        "https://login.example.org/x",
        "https://local.teams.office.com/anything",
    ]) {
        assert.equal(okDomain(u, d), true, u);
    }
});

test("the reviewer's bypasses and look-alikes are refused", () => {
    const d = ["*.contoso.com"];
    for (const u of [
        // new URL makes these 192.168.1.1, localhost and [::1].
        "https://3232235777#.contoso.com",
        "https://localhost?.contoso.com",
        "https://[::1]?.contoso.com",
        "https://evil.com/.contoso.com",
        "https://evil.com#app.contoso.com",
        "https://app.contoso.com@evil.com/",
        "https://user:pw@app.contoso.com/",
        "https://contoso.com/",
        "https://a.b.contoso.com/",
        "https://app.contoso.com.evil.com/",
        "https://appcontoso.com/",
        "https://app.contoso.com:8443/",
        "http://app.contoso.com/",
        "javascript:alert(1)//.contoso.com",
        "not a url",
        "",
    ]) {
        assert.equal(okDomain(u, d), false, u);
    }
});

test("a wildcard stands for one label or part of one", () => {
    assert.equal(okDomain("https://app-eu.contoso.com/", ["app-*.contoso.com"]), true);
    assert.equal(okDomain("https://app-.contoso.com/", ["app-*.contoso.com"]), false);
    assert.equal(okDomain("https://x.y.contoso.com/", ["*.*.contoso.com"]), true);
    assert.equal(okDomain("https://y.contoso.com/", ["*.*.contoso.com"]), false);
    // A domain entry that isn't a plain host pattern matches nothing.
    assert.equal(okDomain("https://a.contoso.com/", ["(.*).contoso.com"]), false);
    assert.equal(okDomain("https://a.contoso.com/", ["", null, 7]), false);
});

test("a port or path in a domain is kept to", () => {
    assert.equal(okDomain("https://contoso.com:8443/x", ["contoso.com:8443"]), true);
    assert.equal(okDomain("https://contoso.com/x", ["contoso.com:8443"]), false);
    assert.equal(okDomain("https://contoso.com/x", ["contoso.com:443"]), true);
    assert.equal(okDomain("https://contoso.com/app", ["contoso.com/app"]), true);
    assert.equal(okDomain("https://contoso.com/app/sign?x=1", ["contoso.com/app"]), true);
    assert.equal(okDomain("https://contoso.com/application", ["contoso.com/app"]), false);
    assert.equal(okDomain("https://contoso.com/", ["contoso.com/app"]), false);
});

test("message origins are checked the same way", () => {
    assert.equal(okDomain("https://app.contoso.com", ["*.contoso.com"]), true);
    assert.equal(okDomain("https://192.168.1.1", ["*.contoso.com"]), false);
    assert.equal(okDomain("null", ["*.contoso.com"]), false);
});

test("a message origin passes a path-qualified domain on host and port alone", () => {
    // The page at contoso.com/app/signin posts from https://contoso.com.
    assert.equal(okDomain("https://contoso.com", ["contoso.com/app"]), false);
    assert.equal(okDomain("https://contoso.com", ["contoso.com/app"], true), true);
    assert.equal(okDomain("https://contoso.com:8443", ["contoso.com/app"], true), false);
    assert.equal(okDomain("https://evil.com", ["contoso.com/app"], true), false);
    assert.equal(okDomain("https://192.168.1.1", ["*.contoso.com/app"], true), false);
});
