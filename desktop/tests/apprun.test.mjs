// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The AppImage's AppRun (written by desktop/packaging/build-appimage.sh): its
// OpenSSL 3 hint. When the system's loader says libssl.so.3 or libcrypto.so.3
// is missing (Fedora 45 and Ubuntu 26.10 ship OpenSSL 4), it names the package
// on stderr and through the first of notify-send, zenity or kdialog, and then
// starts OST exactly as before; anything else the loader says, or no loader at
// its place, changes nothing. The AppRun is taken from build-appimage.sh with
// the loader paths pointed at a stand-in that prints $LDOUT.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync, rmSync, chmodSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const build = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../packaging/build-appimage.sh"), "utf8");
const appRun = build.match(/^cat > AppDir\/AppRun <<'EOF'\n([\s\S]*?)^EOF$/m)[1];
const LOADERS = ["/lib64/ld-linux-x86-64.so.2", "/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2"];

function setup({ loader = true, gui = [] } = {}) {
    const w = mkdtempSync(join(tmpdir(), "ost-apprun-"));
    const exe = (p, body) => { writeFileSync(p, `#!/bin/sh\n${body}\n`); chmodSync(p, 0o755); };
    mkdirSync(join(w, "usr/bin"), { recursive: true });
    mkdirSync(join(w, "path"));
    // The binaries record how they were started and exit 7.
    for (const b of ["ost-desktop", "teams-cli"]) exe(join(w, "usr/bin", b), `echo "${b} $*" >> "$MARK"; exit 7`);
    // The stand-in loader prints what a real one would for --list.
    const ld = join(w, "ld");
    if (loader) exe(ld, 'printf "%s\\n" "$LDOUT"; [ -n "$LDRC" ] && exit "$LDRC"; exit 0');
    for (const t of gui) exe(join(w, "path", t), `echo "${t} $*" >> "$GUIMARK"`);
    for (const t of ["dirname", "readlink", "basename", "printf", "cat", "sleep"]) {
        const r = spawnSync("sh", ["-c", `command -v ${t}`], { encoding: "utf8" }).stdout.trim();
        if (r.startsWith("/")) exe(join(w, "path", t), `exec ${r} "$@"`);
    }
    let script = appRun;
    for (const l of LOADERS) script = script.split(l).join(loader ? ld : join(w, "no-such-loader"));
    writeFileSync(join(w, "AppRun"), script);
    chmodSync(join(w, "AppRun"), 0o755);
    return w;
}

function run(w, { ldout = "", ldrc = "", args = [], argv0 } = {}) {
    const env = { PATH: join(w, "path"), MARK: join(w, "mark"), GUIMARK: join(w, "gui"), LDOUT: ldout, LDRC: ldrc };
    if (argv0) env.ARGV0 = argv0;
    const r = spawnSync("/bin/sh", [join(w, "AppRun"), ...args], { encoding: "utf8", env });
    // The GUI tool runs in the background: give it a moment to write.
    spawnSync("sleep", ["0.2"]);
    const read = (f) => (existsSync(join(w, f)) ? readFileSync(join(w, f), "utf8") : "");
    return { status: r.status, stderr: r.stderr, started: read("mark"), gui: read("gui") };
}

const MISSING_SSL = "\tlibssl.so.3 => not found\n\tlibz.so.1 => /lib64/libz.so.1";
const HINT = /OST needs OpenSSL 3 \(libssl\.so\.3\).*dnf install openssl3-libs.*apt install libssl3t64/;

test("OpenSSL 3 missing: the hint, then OST starts as before", (t) => {
    const w = setup({ gui: ["notify-send", "zenity", "kdialog"] });
    t.after(() => rmSync(w, { recursive: true, force: true }));
    for (const ldout of [
        MISSING_SSL,
        "\tlibcrypto.so.3 => not found",
        "ld-linux-x86-64.so.2: error while loading shared libraries: libssl.so.3: cannot open shared object file: No such file or directory",
        "ld-linux-x86-64.so.2: error while loading shared libraries: libcrypto.so.3: cannot open shared object file: No such file or directory",
    ]) {
        rmSync(join(w, "mark"), { force: true });
        rmSync(join(w, "gui"), { force: true });
        const r = run(w, { ldout, ldrc: ldout.includes("error") ? "127" : "", args: ["--check-web", "a b"] });
        assert.match(r.stderr, HINT, ldout);
        assert.equal(r.started, "ost-desktop --check-web a b\n", "started anyway, with its arguments");
        assert.equal(r.status, 7, "OST's own exit status");
        // Only the first GUI tool there is.
        assert.match(r.gui, /^notify-send OST OST needs OpenSSL 3/);
        assert.doesNotMatch(r.gui, /zenity|kdialog/);
    }
});

test("the first GUI tool there is: zenity, then kdialog, or none", (t) => {
    for (const [gui, want] of [[["zenity", "kdialog"], /^zenity --warning --title=OST --text=OST needs/], [["kdialog"], /^kdialog --title OST --sorry OST needs/], [[], /^$/]]) {
        const w = setup({ gui });
        t.after(() => rmSync(w, { recursive: true, force: true }));
        const r = run(w, { ldout: MISSING_SSL });
        assert.match(r.gui, want, gui.join(","));
        assert.match(r.stderr, HINT);
        assert.equal(r.started, "ost-desktop \n");
    }
});

test("anything else: silent, and OST starts as before", (t) => {
    const w = setup({ gui: ["notify-send"] });
    t.after(() => rmSync(w, { recursive: true, force: true }));
    for (const [ldout, ldrc] of [
        ["\tlibssl.so.3 => /lib64/libssl.so.3\n\tlibcrypto.so.3 => /lib64/libcrypto.so.3", ""],
        ["ld-linux-x86-64.so.2: error while loading shared libraries: libpipewire-0.3.so.0: cannot open shared object file: No such file or directory", "127"],
        ["\tlibsndfile.so.3 => not found\n\tlibssl.so.4 => /lib64/libssl.so.4", ""],
        ["", "1"],
    ]) {
        rmSync(join(w, "mark"), { force: true });
        const r = run(w, { ldout, ldrc, args: ["x"] });
        assert.equal(r.stderr, "", ldout);
        assert.equal(r.gui, "");
        assert.equal(r.started, "ost-desktop x\n");
        assert.equal(r.status, 7);
    }
});

test("no loader at either place: silent, and OST starts as before", (t) => {
    const w = setup({ loader: false, gui: ["notify-send"] });
    t.after(() => rmSync(w, { recursive: true, force: true }));
    const r = run(w, { args: ["y"] });
    assert.equal(r.stderr, "");
    assert.equal(r.gui, "");
    assert.equal(r.started, "ost-desktop y\n");
    assert.equal(r.status, 7);
});

test("teams-cli: by its first argument or by the AppImage's name, checked the same way", (t) => {
    const w = setup();
    t.after(() => rmSync(w, { recursive: true, force: true }));
    let r = run(w, { args: ["teams-cli", "--version"] });
    assert.equal(r.started, "teams-cli --version\n");
    rmSync(join(w, "mark"));
    r = run(w, { args: ["--version"], argv0: "/home/u/bin/teams-cli" });
    assert.equal(r.started, "teams-cli --version\n");
    rmSync(join(w, "mark"));
    r = run(w, { args: ["teams-cli"], ldout: MISSING_SSL });
    assert.match(r.stderr, HINT);
    assert.equal(r.started, "teams-cli \n");
});
