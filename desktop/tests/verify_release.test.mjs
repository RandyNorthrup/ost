// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// tools/verify-release.sh: which files a verification covers. OpenSSL
// with ML-DSA-87 isn't on every machine the tests run on, so the signature
// steps are stood in for (an `openssl` that accepts and a `sha256sum` that
// prints the release key's fingerprint, first in PATH); the file list and
// the SHA-512 checks are the script's own.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, writeFileSync, chmodSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const script = new URL("../../tools/verify-release.sh", import.meta.url).pathname;
const fingerprint = /^FINGERPRINT=([0-9a-f]+)$/m.exec(readFileSync(script, "utf8"))[1];

const made = [];
function folder(prefix) {
  made.push(mkdtempSync(join(tmpdir(), prefix)));
  return made.at(-1);
}
after(() => made.forEach((dir) => rmSync(dir, { recursive: true, force: true })));

function stubs() {
  const bin = folder("ost-verify-bin-");
  const put = (name, body) => {
    writeFileSync(join(bin, name), "#!/bin/sh\n" + body);
    chmodSync(join(bin, name), 0o755);
  };
  put("openssl", 'case "$1" in list) echo ML-DSA-87 ;; version) echo stub ;; esac\nexit 0\n');
  put("sha256sum", `cat >/dev/null; echo "${fingerprint}  -"\n`);
  return bin;
}

const sha512 = (data) => createHash("sha512").update(data).digest("hex");

// A release folder: the files SHA512SUMS lists, its signature and the key,
// plus `extra` files it doesn't list.
function release(files, extra = {}) {
  const dir = folder("ost-verify-");
  let sums = "";
  for (const [name, data] of Object.entries(files)) {
    writeFileSync(join(dir, name), data);
    sums += `${sha512(data)}  ${name}\n`;
  }
  writeFileSync(join(dir, "SHA512SUMS"), sums);
  writeFileSync(join(dir, "SHA512SUMS.mldsa87.sig"), "sig");
  writeFileSync(join(dir, "SHA256SUMS"), "not checked here");
  writeFileSync(join(dir, "ost-release-mldsa87.pub.pem"), "key");
  writeFileSync(join(dir, "ost-0.5.0.intoto.jsonl"), "{}");
  for (const [name, data] of Object.entries(extra)) writeFileSync(join(dir, name), data);
  return dir;
}

const bin = stubs();
function verify(...args) {
  const r = spawnSync("sh", [script, ...args], {
    encoding: "utf8",
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
  return { ok: r.status === 0, out: r.stdout + r.stderr };
}

test("a release's own files verify, each named", () => {
  const dir = release({ "OST-0.5.0-x86_64.AppImage": "app", "ost_0.5.0_amd64.deb": "deb" });
  const r = verify(dir);
  assert.ok(r.ok, r.out);
  assert.match(r.out, /checksum: OST-0\.5\.0-x86_64\.AppImage matches/);
  assert.match(r.out, /checksum: ost_0\.5\.0_amd64\.deb matches/);
  assert.match(r.out, /2 file\(s\) match/);
});

test("a file SHA512SUMS doesn't list fails the folder's verification", () => {
  // An older release's genuine sums and one of its files, next to a new
  // package the signature doesn't cover.
  const dir = release({ "ost-0.4.2.cbom.json": "old" }, { "OST-0.5.0-x86_64.AppImage": "other" });
  const r = verify(dir);
  assert.equal(r.ok, false, r.out);
  assert.match(r.out, /OST-0\.5\.0-x86_64\.AppImage is not listed in SHA512SUMS/);
  assert.doesNotMatch(r.out, /\bOK\b/);
});

test("named files must be listed and match; other files in the folder are left alone", () => {
  const dir = release({ "OST-0.5.0-x86_64.AppImage": "app" }, { "notes.txt": "mine" });
  assert.ok(verify(dir, "OST-0.5.0-x86_64.AppImage").ok);
  assert.equal(verify(dir, "notes.txt").ok, false);
  assert.equal(verify(dir, "missing.deb").ok, false);
  // Without names, the unlisted file fails the whole folder.
  assert.equal(verify(dir).ok, false);
});

test("a changed file fails", () => {
  const dir = release({ "OST-0.5.0-x86_64.AppImage": "app" });
  writeFileSync(join(dir, "OST-0.5.0-x86_64.AppImage"), "changed");
  const r = verify(dir);
  assert.equal(r.ok, false);
  assert.match(r.out, /does not match SHA512SUMS/);
});

test("a folder with nothing to check fails", () => {
  const dir = release({});
  mkdirSync(join(dir, "sub"));
  assert.equal(verify(dir).ok, false);
});
