// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The navigation rule of the views kept on one site (desktop/qml/
// pinned_nav.mjs, TASK-0483). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { navigation, originOf } from "../qml/pinned_nav.mjs";

const PLAYER = "https://contoso-my.sharepoint.com/personal/x/_layouts/15/embed.aspx?UniqueId=1";
const ORIGIN = originOf(PLAYER);

test("the origin is the https origin only", () => {
    assert.equal(ORIGIN, "https://contoso-my.sharepoint.com");
    assert.equal(originOf("https://A.Example.com:8443/x?y#z"), "https://a.example.com:8443");
    assert.equal(originOf("http://contoso-my.sharepoint.com/"), "");
    assert.equal(originOf("file:///etc/passwd"), "");
    assert.equal(originOf(""), "");
    assert.equal(originOf("not a url"), "");
});

test("the page stays on its origin", () => {
    assert.equal(navigation(PLAYER, true, ORIGIN), "load");
    assert.equal(navigation("https://contoso-my.sharepoint.com/other", true, ORIGIN), "load");
    assert.equal(navigation("about:blank", true, ORIGIN), "load");
    for (const u of [
        "https://evil.example/",
        "https://contoso-my.sharepoint.com.evil.example/",
        "https://contoso-my.sharepoint.com@evil.example/",
        "https://contoso-my.sharepoint.com:444/",
        "http://contoso-my.sharepoint.com/",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/html,x",
    ]) {
        assert.equal(navigation(u, true, ORIGIN), "reject", u);
    }
    // Not pinned anywhere yet (no https address): nothing loads.
    assert.equal(navigation(PLAYER, true, ""), "reject");
});

test("frames load web pages, nothing else", () => {
    for (const u of ["https://evil.example/", "about:srcdoc", "blob:https://x/1", "data:text/html,x"]) {
        assert.equal(navigation(u, false, ORIGIN), "load", u);
    }
    for (const u of ["http://x/", "file:///etc/passwd", "javascript:alert(1)", "msteams:/l/x"]) {
        assert.equal(navigation(u, false, ORIGIN), "reject", u);
    }
});
