// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// tools/ci/release-gate.mjs: a release never replaces a published
// release's files.
import { test } from "node:test";
import assert from "node:assert/strict";
import { attachDecision } from "../../tools/ci/release-gate.mjs";

const asset = (name) => ({ name });

test("a release run creates the release or fills its draft, never a published one", () => {
  assert.deepEqual(attachDecision(null, ["SHA256SUMS"]), { ok: true, action: "create" });
  // A draft: nobody has its files yet, so a re-run may replace them.
  const draft = { draft: true, assets: [asset("SHA256SUMS")] };
  assert.deepEqual(attachDecision(draft, ["SHA256SUMS"]), { ok: true, action: "draft" });
  const published = { draft: false, assets: [asset("SHA256SUMS")] };
  const refused = attachDecision(published, ["SHA256SUMS"]);
  assert.equal(refused.ok, false);
  assert.match(refused.action, /published/);
  // Not even new files: a published release is final.
  assert.equal(attachDecision({ draft: false, assets: [] }, ["new.tar"]).ok, false);
  // Anything but an explicit draft counts as published.
  assert.equal(attachDecision({ assets: [] }, ["x"]).ok, false);
});

test("the backfill only adds files a published release doesn't have", () => {
  const published = {
    draft: false,
    assets: [asset("SHA256SUMS"), asset("OST-0.3.0-x86_64.AppImage")],
  };
  const add = (rel, names) => attachDecision(rel, names, { addOnly: true });
  assert.deepEqual(
    add(published, [
      "ost-0.3.0-bundled-libraries-source.tar",
      "ost-0.3.0-bundled-libraries-source.SHA256SUMS",
    ]),
    { ok: true, action: "add" },
  );
  const replace = add(published, ["ost-0.3.0-bundled-libraries-source.tar", "SHA256SUMS"]);
  assert.equal(replace.ok, false);
  assert.match(replace.action, /SHA256SUMS/);
  assert.doesNotMatch(replace.action, /source\.tar/);
  // No release: nothing to add to.
  assert.equal(add(null, ["x"]).ok, false);
});
