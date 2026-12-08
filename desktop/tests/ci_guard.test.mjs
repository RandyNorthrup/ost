// tools/perf/ci_guard.sh, CI's startup guard: a stand-in ost-desktop that
// logs its timings and then exits with a given status. A crash or hang on
// the way out fails the guard even though the timings were logged.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync, chmodSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const guard = join(dirname(fileURLToPath(import.meta.url)), "../../tools/perf/ci_guard.sh");

function run(exit) {
    const w = mkdtempSync(join(tmpdir(), "ost-guard-"));
    try {
        const bin = join(w, "ost-desktop");
        writeFileSync(bin, `#!/bin/sh\necho "PERF qml_ready 1200 ms"\necho "PERF first_frame 1500 ms"\nexit ${exit}\n`);
        chmodSync(bin, 0o755);
        const r = spawnSync("sh", [guard, bin], { encoding: "utf8", env: { PATH: process.env.PATH } });
        return { status: r.status, out: r.stdout + r.stderr };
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
