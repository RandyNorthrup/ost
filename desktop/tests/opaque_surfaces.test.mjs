// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// TASK-0860: OST's windows are opaque and commit no alpha channel. The
// default surface format asks for none before the application exists
// (main.rs, native.cpp's ost_opaque_surfaces), and only a window whose
// colour is see-through asks for one (QQuickWindow::setColor gives a colour
// with alpha below 255 eight bits). So every top-level window's colour here
// is opaque, except the five overlays that show what's behind them.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const qml = new URL("../qml/", import.meta.url);
const SEE_THROUGH = ["AnnotationOverlay.qml", "CallMonitorSuggestion.qml", "NotificationBanners.qml", "ShareBorder.qml", "SharingControlBar.qml"];

test("the default surface format asks for no alpha, before the application", () => {
    const main = readFileSync(new URL("../src/main.rs", import.meta.url), "utf8");
    const native = readFileSync(new URL("../src/native.cpp", import.meta.url), "utf8");
    assert.match(native, /void ost_opaque_surfaces\(\) noexcept\s*\{[^}]*setAlphaBufferSize\(0\)[^}]*setDefaultFormat/);
    // Qt's Wayland EGL windows ask for alpha wherever Qt may draw their
    // decorations: turned off where the compositor decorates windows, as
    // it answers a window asked as Qt asks (wayland_decorations.h:
    // unset_mode, then only a server-side answer), and never asked over an
    // inherited WAYLAND_SOCKET (Qt's connection).
    assert.match(native, /#include "wayland_decorations\.h"/);
    assert.match(native, /QT_WAYLAND_DISABLE_WINDOWDECORATION[\s\S]*ost_wayland_decorations::compositor_decorates_windows\(\)/);
    const probe = readFileSync(new URL("../src/wayland_decorations.h", import.meta.url), "utf8");
    assert.match(probe, /"zxdg_decoration_manager_v1"/);
    assert.match(probe, /marshal\(decoration, 2\);\s*\/\/ unset_mode/);
    assert.match(probe, /return mode_the_compositor_picks\(\) == server_side;/);
    assert.match(probe, /getenv\("WAYLAND_SOCKET"\)[\s\S]*if \(\(socket && \*socket\)/);
    const call = main.indexOf("ost_opaque_surfaces() }");
    const app = main.indexOf("QGuiApplication::new()");
    assert.ok(call > 0 && app > call, "ost_opaque_surfaces runs before QGuiApplication::new");
});

test("only the see-through overlays have a window colour with alpha", () => {
    const seeThrough = [];
    for (const f of readdirSync(qml).filter(f => f.endsWith(".qml"))) {
        const text = readFileSync(new URL(f, qml), "utf8");
        if (!/^(Window|ApplicationWindow) \{/m.test(text)) continue;
        const color = (text.match(/^ {4}color: (.*)$/m) || [])[1] || "";
        if (/transparent|Qt\.rgba|#[0-9a-fA-F]{8}\b/.test(color)) seeThrough.push(f);
    }
    assert.deepEqual(seeThrough.sort(), SEE_THROUGH);
});
