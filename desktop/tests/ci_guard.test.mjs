// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// tools/perf/ci_guard.sh, CI's startup guard: a stand-in ost-desktop that
// logs its timings and then exits with a given status. A crash or hang on
// the way out fails the guard even though the timings were logged, and so
// does a quit that didn't close the web views (no line in its log). The
// launch's time origin is right under uutils' date, and a time before the
// launch fails rather than counting.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, chmodSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const guard = join(dirname(fileURLToPath(import.meta.url)), "../../tools/perf/ci_guard.sh");

// `qml` and `frame`: the times the stand-in logs. `uutilsDate`: a `date`
// first on PATH that answers as uutils' 0.10 (Ubuntu 26.04) does at 0.000275
// s past a second: %N in full, but %3N "275" (its leading zeros dropped).
// The stand-in writes the --perf-t0 it was given to the work folder's
// t0.txt (`t0` in the result).
function run(exit, { quitLog = true, qml = "1200", frame = "1500", uutilsDate = false } = {}) {
    const w = mkdtempSync(join(tmpdir(), "ost-guard-"));
    try {
        const bin = join(w, "ost-desktop");
        // Its log file (in the guard's fresh XDG_STATE_HOME) has the quit's
        // web teardown line unless `quitLog` is false.
        const log = quitLog ? `mkdir -p "$XDG_STATE_HOME/ost"\necho "INFO ost_desktop: quit: web views and profiles closed views=0 profiles=1 left=0" > "$XDG_STATE_HOME/ost/ost-desktop.log"\n` : "";
        const t0 = `for a; do case $a in --perf-t0=*) echo "\${a#--perf-t0=}" > "${w}/t0.txt";; esac; done\n`;
        writeFileSync(bin, `#!/bin/sh\n${t0}echo "qml: PERF qml_ready ${qml}"\necho "qml: PERF first_frame ${frame}"\n${log}exit ${exit}\n`);
        chmodSync(bin, 0o755);
        let path = process.env.PATH;
        if (uutilsDate) {
            mkdirSync(join(w, "bin"));
            const date = join(w, "bin", "date");
            writeFileSync(date, `#!/bin/sh\ncase "$1" in\n  +%s%N) echo 1796757591000275100;;\n  +%s%3N) echo 1796757591275;;\n  *) echo "fake date: $1?" >&2; exit 1;;\nesac\n`);
            chmodSync(date, 0o755);
            path = `${join(w, "bin")}:${path}`;
        }
        const r = spawnSync("sh", [guard, bin], { encoding: "utf8", env: { PATH: path } });
        let sent = null;
        try { sent = readFileSync(join(w, "t0.txt"), "utf8").trim(); } catch { /* no launch */ }
        return { status: r.status, out: r.stdout + r.stderr, t0: sent };
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
}

test("a clean exit after the timings passes", () => {
    const r = run(0);
    assert.equal(r.status, 0, r.out);
    assert.match(r.out, /median first_frame: 1500 ms/);
});

test("a crash on the way out fails", () => {
    const r = run(139);
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /exited 139/);
});

test("a hang on the way out (timeout's 124) fails", () => {
    const r = run(124);
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /exited 124/);
});

test("a quit that didn't close the web views fails", () => {
    const r = run(0, { quitLog: false });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /quit: web views and profiles closed/);
});

test("the launch is timed from the right millisecond under uutils' date", () => {
    // 1796757591.000275100 s: 1796757591000 ms, not 1796757591275 (%3N).
    const r = run(0, { uutilsDate: true });
    assert.equal(r.status, 0, r.out);
    assert.equal(r.t0, "1796757591000");
});

test("a real launch's --perf-t0 is now, in epoch milliseconds", () => {
    const before = Date.now();
    const r = run(0);
    const after = Date.now();
    assert.equal(r.status, 0, r.out);
    assert.match(r.t0, /^[0-9]{13}$/);
    assert.ok(Number(r.t0) >= before - 1 && Number(r.t0) <= after, `${r.t0} not in ${before}..${after}`);
});

test("a qml_ready before the launch fails as a wrong origin, not a missing time", () => {
    const r = run(0, { qml: "-69", frame: "164" });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /run 1: exit 0, qml_ready -69 ms, first_frame 164 ms/);
    assert.match(r.out, /the time origin is wrong/);
    assert.doesNotMatch(r.out, /logged no qml_ready/);
});

test("a negative first_frame fails too", () => {
    const r = run(0, { frame: "-5" });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /the time origin is wrong/);
});

test("a slow startup still fails over its limit", () => {
    const r = run(0, { qml: "61000", frame: "62000" });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /startup regression: Main.qml took 61000 ms/);
});
