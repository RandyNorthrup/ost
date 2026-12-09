// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// desktop/packaging/compare-builds.sh: a release's downloaded files against
// a rebuild (docs/security/reproducible-builds.md). GitHub publishes "~" in
// a file name as ".", so a downloaded .deb (1.ubuntu26.04) is the rebuild's
// (1~ubuntu26.04); a file only on one side fails either way.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const script = join(dirname(fileURLToPath(import.meta.url)), "../packaging/compare-builds.sh");

function dirs(a, b) {
    const w = mkdtempSync(join(tmpdir(), "ost-compare-"));
    for (const [name, files] of [["a", a], ["b", b]]) {
        mkdirSync(join(w, name));
        for (const [f, body] of Object.entries(files)) writeFileSync(join(w, name, f), body);
    }
    return w;
}

function compare(a, b) {
    const w = dirs(a, b);
    try {
        // (No diffoscope run: the report folder is inside the work folder.)
        const r = spawnSync("sh", [script, join(w, "a"), join(w, "b"), join(w, "report")], {
            encoding: "utf8",
            env: { PATH: "/usr/bin:/bin" },
        });
        return { status: r.status, out: r.stdout + r.stderr };
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
}

const DEB = "ost-desktop_0.5.0-1~ubuntu26.04_amd64.deb";
const PUBLISHED = "ost-desktop_0.5.0-1.ubuntu26.04_amd64.deb";

test("the same files pass", () => {
    const r = compare({ [DEB]: "x", "OST.AppImage": "y" }, { [DEB]: "x", "OST.AppImage": "y" });
    assert.equal(r.status, 0, r.out);
    assert.match(r.out, /all 2 files are bit-for-bit the same/);
});

test("a downloaded .deb (~ published as .) matches the rebuild's", () => {
    const r = compare({ [PUBLISHED]: "x" }, { [DEB]: "x" });
    assert.equal(r.status, 0, r.out);
    assert.match(r.out, /SAME/);
    // And the other way round.
    assert.equal(compare({ [DEB]: "x" }, { [PUBLISHED]: "x" }).status, 0);
});

test("a .deb whose bytes differ fails, under either name", () => {
    const r = compare({ [PUBLISHED]: "x" }, { [DEB]: "z" });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /DIFFERS/);
});

test("a file missing from the second folder fails", () => {
    const r = compare({ [DEB]: "x", "OST.AppImage": "y" }, { [DEB]: "x" });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /MISSING {2}OST\.AppImage/);
});

test("a file only in the second folder fails", () => {
    const r = compare({ [DEB]: "x" }, { [DEB]: "x", "extra.tar.gz": "q" });
    assert.equal(r.status, 1, r.out);
    assert.match(r.out, /EXTRA {4}extra\.tar\.gz/);
});

test("a rebuild's .buildinfo and .changes aren't extra files", () => {
    const r = compare(
        { [PUBLISHED]: "x" },
        { [DEB]: "x", "ost-desktop_0.5.0-1~ubuntu26.04_amd64.buildinfo": "b", "ost-desktop_0.5.0-1~ubuntu26.04_amd64.changes": "c" },
    );
    assert.equal(r.status, 0, r.out);
});
