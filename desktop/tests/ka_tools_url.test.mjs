// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// OneDrive Copilot's knowledge-agent tool addresses: Microsoft's CDN only,
// matched on the parsed URL (desktop/qml/ka_tools_url.mjs, Q25,
// TASK-0566). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { isKaToolsUrl } from "../qml/ka_tools_url.mjs";

test("tools on Microsoft's CDN are kept", () => {
    assert.ok(isKaToolsUrl("https://res-1.public.onecdn.static.microsoft/ka/tools.js"));
    assert.ok(isKaToolsUrl("https://a.b.public.onecdn.static.microsoft/"));
    assert.ok(isKaToolsUrl("https://RES.Public.OneCDN.static.microsoft:443/x"));
});

test("anything else is not", () => {
    for (const u of [
        // The CDN's name in the query, path, fragment or credentials.
        "https://x.example?.public.onecdn.static.microsoft/",
        "https://x.example/.public.onecdn.static.microsoft/",
        "https://x.example#.public.onecdn.static.microsoft/",
        "https://a.public.onecdn.static.microsoft@x.example/",
        "https://user:pw@a.public.onecdn.static.microsoft/",
        // Not on a label boundary, not under it, another port or scheme.
        "https://xpublic.onecdn.static.microsoft/",
        "https://public.onecdn.static.microsoft/",
        "https://a.public.onecdn.static.microsoft.example/",
        "https://a.public.onecdn.static.microsoft:8443/",
        "http://a.public.onecdn.static.microsoft/",
        "wss://a.public.onecdn.static.microsoft/",
        "not a url", "", null, undefined, {}
    ]) {
        assert.equal(isKaToolsUrl(u), false, String(u));
    }
});
