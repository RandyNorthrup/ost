// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A secret QML hands to a page (a console channel's prefix, a nonce) comes
// from the OS's random source (Backend.randomToken), never Math.random,
// which isn't meant to be unguessable (Q25 audit, overall #17.2).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const qmlDir = new URL("../qml/", import.meta.url);
const srcDir = new URL("../src/", import.meta.url);

/// Files whose "nonce" is no secret: PerfTest.qml's marks its own test
/// messages so it can find them again.
const notSecrets = new Set(["PerfTest.qml"]);

/// The lines of the app's QML and page scripts where something named a
/// nonce or a secret is made with Math.random.
function weakNonces() {
    const found = [];
    for (const [dir, ext] of [[qmlDir, ".qml"], [qmlDir, ".mjs"], [srcDir, ".js"]]) {
        for (const name of readdirSync(dir).filter(n => n.endsWith(ext) && !notSecrets.has(n))) {
            readFileSync(new URL(name, dir), "utf8").split("\n").forEach((line, i) => {
                if (/\b(nonce|secret)\b/i.test(line) && /Math\.random/.test(line)) found.push(`${name}:${i + 1}`);
            });
        }
    }
    return found;
}

test("no nonce or secret is made with Math.random", () => {
    assert.deepEqual(weakNonces(), []);
});

test("the OneDrive Copilot pane's console prefix comes from the backend's random source", () => {
    const qml = readFileSync(new URL("OdspCopilotPane.qml", qmlDir), "utf8");
    const line = qml.split("\n").find(l => /property string nonce:/.test(l));
    assert.ok(line, "the pane has its nonce property");
    // (Main.qml's backend, or the same one typed through the Backends singleton.)
    assert.match(line, /(?:\bbackend|\bBackends\.core)\.randomToken\(\)/);
});
