// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// TASK-0839: signed out, OST keeps its tray icon (Open, Help ›, Quit) and
// closing the window leaves it running there, as Teams 26334 does; with no
// tray to come back to, closing quits. desktop/qml/lifecycle.mjs, and Main.qml
// using it. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as L from "../qml/lifecycle.mjs";

test("the tray shows for a plain launch, --tray and the autostart, signed in or not", () => {
    assert.equal(L.trayShown(["ost-desktop"], false), true);
    assert.equal(L.trayShown(["ost-desktop", "--tray"], false), true);
    assert.equal(L.trayShown(["ost-desktop", "--autostart"], true), true);
    assert.equal(L.trayShown(["ost-desktop", "--some-test"], false), false);
    assert.equal(L.trayKind(true, "busy"), "busy");
    assert.equal(L.trayKind(false, "busy"), "signedout");
});

test("closing hides only with keep-running on, a plain launch and a tray to come back to", () => {
    // signed in or out alike: a plain launch with its tray hides
    assert.equal(L.closeHides("true", false, true, false), true);
    assert.equal(L.closeHides(undefined, false, true, false), true);
    // Settings' "On close, keep the application running" off: quits
    assert.equal(L.closeHides("false", false, true, false), false);
    // a launch with arguments quits on close, as before
    assert.equal(L.closeHides("true", true, false, false), false);
    // no tray host: nothing to come back to or quit from, so it quits
    assert.equal(L.closeHides("true", false, true, true), false);
});

test("Main.qml closes and shows its tray through lifecycle.mjs, not only while signed in", () => {
    const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
    assert.match(main, /import "lifecycle\.mjs" as Lifecycle/);
    assert.match(main, /onClosing: close => \{\s*if \(Lifecycle\.closeHides\(settingsBackend\.setting\("keepRunning"\), window\.reallyQuit, window\.trayShown, backend\.trayMissing\)\)/);
    assert.match(main, /readonly property bool trayShown: Lifecycle\.trayShown\(Qt\.application\.arguments, autostarted\)/);
    assert.doesNotMatch(main, /readonly property bool trayShown: backend\.signedIn/);
    assert.match(main, /backend\.updateTray\(trayShownKind,/);
});
