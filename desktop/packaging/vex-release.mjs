#!/usr/bin/env node
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// A release's copy of OST's VEX (docs/security/vex/ost.openvex.json, made by
// tools/vex/build-vex.mjs): the statements whose bundled libraries this
// release bundles at the same versions (by the purls in its
// ost-<version>-bundled-libraries.cdx.json), about this release's version.
// Statements on the Flatpak's QtWebEngine (pkg:generic/qt/qtwebengine purls) are kept as
// they are. The release workflow attaches it beside the SBOMs.
//
//   node desktop/packaging/vex-release.mjs <ost.openvex.json> <bundled-libraries.cdx.json> <version> <out>
//
// It prints how many statements no longer match: the VEX was triaged against
// other library versions, and docs/security/vex/README.md says how to
// refresh it. The output is reproducible (SOURCE_DATE_EPOCH's timestamp).
//
// It fails when triage.json (beside the VEX) says a vulnerability in a
// library this release bundles affects OST, or is under investigation, and
// the release's VEX has no statement on it: the VEX files of 0.6.1 to
// 0.6.9 left out seven records, three of them affecting OST, because the VEX
// was made before their QtWebEngine linked Ubuntu's OpenJPEG, libxslt and
// libxml2.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { sourcePackages, upstreamComponents } from "../../tools/vex/build-vex.mjs";

const PRODUCT = "pkg:github/RandyNorthrup/ost";

// `dropped` counts the statements that lost a bundled library (the VEX was
// triaged against other versions); `matched` those that kept one, which a
// release's VEX needs at least one of (the Flatpak's statements alone don't
// describe the AppImage).
export function releaseVex(vex, sbom, version, { epochSeconds } = {}) {
  const shipped = new Set((sbom.components || []).map((c) => c.purl).filter(Boolean));
  // The Flatpak's QtWebEngine (it isn't in the AppImage's SBOM) stays;
  // every other subcomponent, a library built from an upstream release
  // (pkg:generic/ffmpeg@...) included, stays only when this release
  // bundles that exact version.
  const flatpak = (id) => id.startsWith("pkg:generic/qt/qtwebengine@");
  let dropped = 0;
  let matched = 0;
  const statements = [];
  for (const s of vex.statements) {
    let lost = false;
    let kept = false;
    const products = s.products
      .map((p) => {
        const subcomponents = (p.subcomponents || []).filter((c) => {
          if (flatpak(c["@id"])) return true;
          if (shipped.has(c["@id"])) return (kept = true);
          lost = true;
          return false;
        });
        return { ...p, "@id": `${PRODUCT}@v${version}`, subcomponents };
      })
      .filter((p) => p.subcomponents.length);
    if (lost) dropped++;
    if (kept) matched++;
    if (products.length) statements.push({ ...s, products });
  }
  const timestamp = new Date((epochSeconds ?? Math.floor(Date.now() / 1000)) * 1000).toISOString().replace(/\.\d{3}Z$/, "Z");
  const doc = {
    ...vex,
    "@id": `https://github.com/RandyNorthrup/ost/releases/download/v${version}/ost-${version}.openvex.json`,
    timestamp,
    last_updated: timestamp,
    statements,
  };
  return { doc, dropped, matched };
}

// The decisions of triage.json that say OST is affected, or that it isn't
// settled, on a library the SBOM lists, for which the release's VEX has no
// statement on that library: "<library> <vulnerability> (<status>)". An
// upstream library's decision counts for the versions it was made for.
export function missingStatements(triage, sbom, doc) {
  const stated = new Set();
  for (const s of doc.statements) {
    for (const p of s.products) for (const c of p.subcomponents || []) stated.add(`${s.vulnerability.name} ${c["@id"]}`);
  }
  const missing = [];
  const look = (library, ids, purls, version) => {
    for (const [name, decision] of Object.entries(ids || {})) {
      const { reason, versions } = typeof decision === "string" ? { reason: decision } : decision;
      if (versions && !versions.includes(version)) continue;
      const status = triage.reasons[reason]?.status;
      if (status !== "affected" && status !== "under_investigation") continue;
      if (!purls.some((purl) => stated.has(`${name} ${purl}`))) missing.push(`${library} ${name} (${status})`);
    }
  };
  for (const src of sourcePackages(sbom).values()) look(src.name, triage.packages[src.name]?.ids, src.binaries.map((b) => b.purl));
  for (const u of upstreamComponents(sbom)) look(`${u.name}@${u.version}`, triage.upstream?.[u.name]?.ids, [u.purl], u.version);
  return missing.sort();
}

if (import.meta.url === pathToFileURL(process.argv[1] || "").href) {
  const [vexPath, sbomPath, version, out] = process.argv.slice(2);
  if (!out) {
    console.error("usage: vex-release.mjs <ost.openvex.json> <bundled-libraries.cdx.json> <version> <out>");
    process.exit(2);
  }
  const epoch = process.env.SOURCE_DATE_EPOCH ? Number(process.env.SOURCE_DATE_EPOCH) : undefined;
  const sbom = JSON.parse(readFileSync(sbomPath, "utf8"));
  const { doc, dropped, matched } = releaseVex(JSON.parse(readFileSync(vexPath, "utf8")), sbom, version, { epochSeconds: epoch });
  if (!matched) {
    console.error("error: no VEX statement names a library this release bundles (at its version): refresh docs/security/vex/ost.openvex.json");
    process.exit(1);
  }
  const missing = missingStatements(JSON.parse(readFileSync(join(dirname(vexPath), "triage.json"), "utf8")), sbom, doc);
  if (missing.length) {
    console.error(`error: this release bundles libraries with ${missing.length} vulnerabilities triage.json calls affected or under investigation, and its VEX has no statement on them: make docs/security/vex/ost.openvex.json again in full, and take a decision out of triage.json when Ubuntu's update has fixed it (docs/security/vex/README.md)`);
    for (const m of missing) console.error(`  ${m}`);
    process.exit(1);
  }
  writeFileSync(out, `${JSON.stringify(doc)}\n`);
  console.log(`${out}: ${doc.statements.length} statements`);
  if (dropped) {
    console.log(`::warning::${dropped} VEX statements name library versions this release doesn't bundle: refresh docs/security/vex/ost.openvex.json (docs/security/vex/README.md)`);
  }
}
