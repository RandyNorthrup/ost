// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// desktop/packaging/check-package-licenses.sh rpm_unpack: the release job
// (which holds the signing key) unpacks an RPM's payload only when every
// member is a plain file or folder inside its own tree (TASK-0584).
// Real cpio archives, with a stand-in rpm2cpio that prints them.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, symlinkSync, linkSync, existsSync, readdirSync, rmSync, chmodSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const script = join(dirname(fileURLToPath(import.meta.url)), "../packaging/check-package-licenses.sh");
const sh = (cmd, args, opts = {}) => spawnSync("sh", ["-c", cmd, "sh", ...args], { encoding: "utf8", ...opts });

// An archive of `names` (relative to `root`, as cpio stores them).
function archive(root, names, out) {
    const r = spawnSync("cpio", ["-o", "-H", "newc", "--quiet"], { cwd: root, input: names.join("\n") + "\n" });
    assert.equal(r.status, 0, String(r.stderr));
    writeFileSync(out, r.stdout);
}

// rpm_unpack <archive> <dir>, as the script defines it.
function unpack(work, file, dir) {
    const bin = join(work, "bin");
    mkdirSync(bin, { recursive: true });
    writeFileSync(join(bin, "rpm2cpio"), "#!/bin/sh\ncat \"$1\"\n");
    chmodSync(join(bin, "rpm2cpio"), 0o755);
    mkdirSync(dir, { recursive: true });
    return sh("eval \"$(sed -n '/^rpm_unpack() {/,/^}/p' \"$1\")\"; rpm_unpack \"$2\" \"$3\"", [script, file, dir],
              { env: { ...process.env, PATH: bin + ":" + process.env.PATH } });
}

test("a payload of plain files and folders unpacks", () => {
    const w = mkdtempSync(join(tmpdir(), "ost-rpm-"));
    try {
        const src = join(w, "src");
        mkdirSync(join(src, "usr/share/doc/ost"), { recursive: true });
        writeFileSync(join(src, "usr/share/doc/ost/LICENSE"), "MIT\n");
        archive(src, ["./usr", "./usr/share", "./usr/share/doc", "./usr/share/doc/ost", "./usr/share/doc/ost/LICENSE"], join(w, "good.cpio"));
        const r = unpack(w, join(w, "good.cpio"), join(w, "out"));
        assert.equal(r.status, 0, r.stdout + r.stderr);
        assert.ok(existsSync(join(w, "out/usr/share/doc/ost/LICENSE")));
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});

test("links, special files and paths outside the tree are refused, and nothing is written", () => {
    const w = mkdtempSync(join(tmpdir(), "ost-rpm-"));
    try {
        const src = join(w, "src"), outside = join(w, "outside");
        mkdirSync(join(src, "sub"), { recursive: true });
        mkdirSync(outside);
        writeFileSync(join(outside, "file"), "x");
        // A link stored as "dir", a member under it stored as "./dir/file".
        symlinkSync(outside, join(src, "dir"));
        // A link whose name has a space.
        symlinkSync(outside, join(src, "a b"));
        // Two names for one file.
        writeFileSync(join(src, "x"), "x");
        linkSync(join(src, "x"), join(src, "y"));
        // A named pipe.
        assert.equal(spawnSync("mkfifo", [join(src, "pipe")]).status, 0);
        writeFileSync(join(src, "sub/f"), "f");
        const cases = {
            through_link: ["dir", "./dir/file"],
            spaced_link: ["./a b", "./a b/file"],
            hard_link: ["./x", "./y"],
            pipe: ["./pipe"],
            absolute: [join(outside, "file")],
            dot_dot: ["./sub/../x"],
        };
        for (const [name, names] of Object.entries(cases)) {
            const file = join(w, name + ".cpio");
            archive(src, names, file);
            const out = join(w, "out-" + name);
            const before = readdirSync(outside).sort();
            const r = unpack(w, file, out);
            assert.notEqual(r.status, 0, name + ": unpacked\n" + r.stdout);
            assert.match(r.stdout, /isn't a plain file or folder/, name);
            assert.deepEqual(readdirSync(out), [], name + ": wrote into its folder");
            assert.deepEqual(readdirSync(outside).sort(), before, name + ": wrote outside");
        }
        // A tar payload: cpio would read it too, and list its hard links as
        // plain files with one link. Only newc, RPM's format, is read.
        const tarFile = join(w, "tar_payload.cpio");
        assert.equal(spawnSync("tar", ["-cf", tarFile, "x", "y"], { cwd: src }).status, 0);
        const r = unpack(w, tarFile, join(w, "out-tar"));
        assert.notEqual(r.status, 0, "tar payload unpacked\n" + r.stdout);
        assert.deepEqual(readdirSync(join(w, "out-tar")), [], "tar payload wrote into its folder");
    } finally {
        rmSync(w, { recursive: true, force: true });
    }
});
