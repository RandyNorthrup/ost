// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Every `backend.X` and `<domain>Backend.X` QML reads, writes or calls is a
// member its QObject exposes: a #[qproperty] (and its xChanged signal), a
// #[qinvokable] or a #[qsignal] in the cxx-qt bridge. A call to anything
// else throws a TypeError at run time, so the toast or copy it meant to
// make never happens (TASK-0595: 21 `backend.toast(…)` calls and a
// `backend.copyToClipboard(…)` that never resolved).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const qmlDir = new URL("../qml/", import.meta.url);
const srcDir = new URL("../src/", import.meta.url);

/// The QML object ids (Main.qml) and harness aliases (HarnessTests.qml),
/// and the bridge file whose QObject each names.
const objects = {
    backend: "backend.rs",
    kBackend: "backend.rs",
    calendarBackend: "backend_calendar.rs",
    kCalendarBackend: "backend_calendar.rs",
    settingsBackend: "backend_settings.rs",
    kSettingsBackend: "backend_settings.rs",
    filesBackend: "backend_files.rs",
    kFilesBackend: "backend_files.rs",
    appHostBackend: "backend_app_host.rs",
    kAppHostBackend: "backend_app_host.rs",
    chatBackend: "backend_chat.rs",
    kChatBackend: "backend_chat.rs",
    callBackend: "backend_calling.rs",
    kCallBackend: "backend_calling.rs",
};

/// What every QObject has from Qt itself.
const qobjectMembers = ["objectName", "objectNameChanged", "destroyed", "deleteLater", "toString"];

/// cxx-qt's #[auto_cxx_name]: snake_case to camelCase, with a word break
/// between letters and digits too (`call_e2ee` is `callE2Ee`).
export function camel(snake) {
    const words = snake.split("_").filter(Boolean).flatMap(w => w.match(/[A-Za-z]+|[0-9]+/g) || []);
    return words.map((w, i) => (i === 0 ? w.toLowerCase() : w[0].toUpperCase() + w.slice(1).toLowerCase())).join("");
}

/// The names a cxx-qt bridge file's QObject exposes to QML.
export function bridgeMembers(rust) {
    const names = new Set(qobjectMembers);
    // Only the bridge module: its `extern "RustQt"` blocks.
    const start = Math.max(0, rust.indexOf("#[cxx_qt::bridge]"));
    const end = rust.slice(start).search(/^}\s*$/m);
    const bridge = end > 0 ? rust.slice(start, start + end) : rust.slice(start);
    for (const m of bridge.matchAll(/#\[qproperty\(\s*[^,]+,\s*([a-z0-9_]+)([^\]]*)\]/g)) {
        const named = /cxx_name\s*=\s*"([^"]+)"/.exec(m[2]);
        const name = named ? named[1] : camel(m[1]);
        names.add(name);
        names.add(name + "Changed");
    }
    // A function counts when an attribute run above it holds #[qinvokable]
    // or #[qsignal] (doc comments and other attributes may sit between).
    const lines = bridge.split("\n");
    let attrs = [];
    for (const line of lines) {
        const t = line.trim();
        if (t.startsWith("#[") || t.startsWith("///") || t.startsWith("//")) {
            attrs.push(t);
            continue;
        }
        const f = /^(?:pub\s+)?(?:unsafe\s+)?fn\s+([a-z0-9_]+)\s*[(<]/.exec(t);
        if (f && attrs.some(a => /^#\[(qinvokable|qsignal)\b/.test(a))) {
            const named = attrs.map(a => /#\[cxx_name\s*=\s*"([^"]+)"\]/.exec(a)).find(Boolean);
            names.add(named ? named[1] : camel(f[1]));
        }
        if (t !== "") attrs = [];
    }
    return names;
}

/// QML lines that use a member the object doesn't expose:
/// [{file, line, object, member}].
export function unresolved(qmlFiles, membersOf) {
    const found = [];
    const ids = Object.keys(objects).join("|");
    // (`root.refs.kBackend.x` too: the harness reaches the objects through
    // HarnessTests' refs.)
    const use = new RegExp(String.raw`(?<![\w.])(?:(?:\w+\.)*refs\.)?(${ids})\.([A-Za-z_]\w*)`, "g");
    for (const [file, text] of qmlFiles) {
        text.split("\n").forEach((line, i) => {
            // Skip comments (whole-line, and the rest of a line after //
            // that isn't inside a URL such as https://).
            const code = line.replace(/(^|[^:"'])\/\/.*$/, "$1");
            if (/^\s*\*/.test(code)) return;
            for (const m of code.matchAll(use)) {
                if (!membersOf(objects[m[1]]).has(m[2])) found.push({ file, line: i + 1, object: m[1], member: m[2] });
            }
        });
    }
    return found;
}

const cache = new Map();
function membersOf(bridgeFile) {
    if (!cache.has(bridgeFile)) cache.set(bridgeFile, bridgeMembers(readFileSync(new URL(bridgeFile, srcDir), "utf8")));
    return cache.get(bridgeFile);
}

function appQml() {
    return readdirSync(qmlDir)
        .filter(n => n.endsWith(".qml"))
        .map(n => [n, readFileSync(new URL(n, qmlDir), "utf8")]);
}

test("every backend member QML uses is one its QObject exposes", () => {
    const bad = unresolved(appQml(), membersOf).map(u => `${u.file}:${u.line} ${u.object}.${u.member}`);
    assert.deepEqual(bad, []);
});

test("cxx-qt's names: camelCase with a break at digits", () => {
    assert.equal(camel("toast_json"), "toastJson");
    assert.equal(camel("call_e2ee"), "callE2Ee");
    assert.equal(camel("copy_text"), "copyText");
});

test("the check reads properties, invokables and signals, and flags anything else", () => {
    const rust = [
        "#[cxx_qt::bridge]",
        "pub mod qobject {",
        '    extern "RustQt" {',
        "        #[qobject]",
        "        #[qproperty(QString, toast_json)]",
        "        type Backend = super::BackendRust;",
        "    }",
        '    extern "RustQt" {',
        "        /// Put text on the clipboard.",
        "        #[qinvokable]",
        "        fn copy_text(self: Pin<&mut Backend>, text: &QString);",
        "        #[qsignal]",
        "        fn reminders_requested(self: Pin<&mut Backend>);",
        "        fn rust_only(self: &Backend);",
        "    }",
        "}",
        "impl Backend {}",
    ].join("\n");
    const members = bridgeMembers(rust);
    for (const n of ["toastJson", "toastJsonChanged", "copyText", "remindersRequested", "objectName"]) assert.ok(members.has(n), n);
    assert.ok(!members.has("rustOnly"), "a function with no #[qinvokable] isn't QML's");
    const qml = [["X.qml", [
        "backend.toastJson = JSON.stringify(d)",
        'backend.toast(qsTr("Something went wrong"), "error") // the bug',
        "backend.copyToClipboard(url)",
        "backend.copyText(url) // backend.notThis()",
        "// backend.commentedOut()",
        "mybackend.other(); x.backend.other()",
        "root.refs.kBackend.toast(x); refs.kBackend.copyText(x)",
    ].join("\n")]];
    const bad = unresolved(qml, () => members).map(u => `${u.line}:${u.member}`);
    assert.deepEqual(bad, ["2:toast", "3:copyToClipboard", "7:toast"]);
});
