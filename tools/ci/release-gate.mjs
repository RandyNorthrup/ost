// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The release workflow's check before it attaches files (release.yml):
//
//   node tools/ci/release-gate.mjs assets <tag> <file>...
//     A release run: exits 0 when it may attach these files to the tag's
//     release, i.e. the release doesn't exist yet or is still a draft. A
//     published release's files are never replaced.
//
//   node tools/ci/release-gate.mjs add <tag> <file>...
//     The bundled-source backfill: exits 0 when the release exists and has
//     none of these files yet (new files only, nothing replaced).
//
// It reads the API with GH_TOKEN (or GITHUB_TOKEN) for GITHUB_REPOSITORY.
// The decision is attachDecision, tested in
// desktop/tests/release_gate.test.mjs.

import { pathToFileURL } from "node:url";
import { basename } from "node:path";

/// Whether `names` may be attached to `release` (the API's release object
/// with its assets, or null when the tag has none yet). A release run
/// (`addOnly` false) may create the release or fill its draft, replacing a
/// draft's files (nobody has them yet), but never touches a published
/// release. The bundled-source backfill (`addOnly` true) adds new files to
/// an existing release and never replaces one. Returns { ok, action }:
/// action "create", "draft" or "add" when ok, else the reason.
export function attachDecision(release, names, { addOnly = false } = {}) {
  if (!release) {
    return addOnly
      ? { ok: false, action: "the tag has no release to add to" }
      : { ok: true, action: "create" };
  }
  if (release.draft === true) return { ok: true, action: "draft" };
  if (!addOnly) {
    return { ok: false, action: "the release is published: its files are never replaced" };
  }
  const attached = new Set((release.assets || []).map((a) => a.name));
  const taken = names.filter((n) => attached.has(n));
  if (taken.length) {
    return { ok: false, action: `already attached, never replaced: ${taken.join(", ")}` };
  }
  return { ok: true, action: "add" };
}

async function api(path) {
  const token = process.env.GH_TOKEN || process.env.GITHUB_TOKEN;
  const res = await fetch(`https://api.github.com/${path}`, {
    headers: {
      accept: "application/vnd.github+json",
      "x-github-api-version": "2022-11-28",
      ...(token ? { authorization: `Bearer ${token}` } : {}),
    },
  });
  if (res.status === 404) return null;
  if (!res.ok) throw new Error(`${path}: HTTP ${res.status}`);
  return res.json();
}

async function checkAssets(repo, tag, files, addOnly) {
  // (The by-tag lookup finds only published releases; a draft is in the
  // list, for a token that can write.)
  const release =
    (await api(`repos/${repo}/releases/tags/${encodeURIComponent(tag)}`)) ||
    (await api(`repos/${repo}/releases?per_page=100`))?.find((r) => r.tag_name === tag) ||
    null;
  // GitHub publishes "~" in a file name as ".".
  const names = files.map((f) => basename(f).replaceAll("~", "."));
  const d = attachDecision(release, names, { addOnly });
  if (!d.ok) {
    console.log(`::error::${tag}: ${d.action}`);
    return 1;
  }
  console.log(`${tag}: ${d.action}`);
  return 0;
}

async function main(argv) {
  const repo = process.env.GITHUB_REPOSITORY;
  if (!repo) throw new Error("GITHUB_REPOSITORY isn't set");
  const [what, tag, ...files] = argv;
  if (what === "assets" && tag) return checkAssets(repo, tag, files, false);
  if (what === "add" && tag) return checkAssets(repo, tag, files, true);
  console.error("usage: release-gate.mjs assets|add <tag> <file>...");
  return 2;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main(process.argv.slice(2)).then(
    (code) => process.exit(code),
    (e) => {
      console.error(`::error::${e.message}`);
      process.exit(1);
    },
  );
}
