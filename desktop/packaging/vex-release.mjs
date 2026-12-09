#!/usr/bin/env node
// A release's copy of OST's VEX (docs/security/vex/ost.openvex.json, made by
// tools/vex/build-vex.mjs): the statements whose bundled libraries this
// release bundles at the same versions (by the purls in its
// ost-<version>-bundled-libraries.cdx.json), about this release's version.
// Statements on the Flatpak's QtWebEngine (pkg:generic purls) are kept as
// they are. The release workflow attaches it beside the SBOMs.
//
//   node desktop/packaging/vex-release.mjs <ost.openvex.json> <bundled-libraries.cdx.json> <version> <out>
//
// It prints how many statements no longer match: the VEX was triaged against
// other library versions, and docs/security/vex/README.md says how to
// refresh it. The output is reproducible (SOURCE_DATE_EPOCH's timestamp).
import { readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const PRODUCT = "pkg:github/RandyNorthrup/ost";

export function releaseVex(vex, sbom, version, { epochSeconds } = {}) {
  const shipped = new Set((sbom.components || []).map((c) => c.purl).filter(Boolean));
  const keep = (id) => id.startsWith("pkg:generic/") || shipped.has(id);
  let dropped = 0;
  const statements = [];
  for (const s of vex.statements) {
    const products = s.products
      .map((p) => ({ ...p, "@id": `${PRODUCT}@v${version}`, subcomponents: (p.subcomponents || []).filter((c) => keep(c["@id"])) }))
      .filter((p) => p.subcomponents.length);
    if (products.length) statements.push({ ...s, products });
    else dropped++;
  }
  const timestamp = new Date((epochSeconds ?? Math.floor(Date.now() / 1000)) * 1000).toISOString().replace(/\.\d{3}Z$/, "Z");
  const doc = {
    ...vex,
    "@id": `https://github.com/RandyNorthrup/ost/releases/download/v${version}/ost-${version}.openvex.json`,
    timestamp,
    last_updated: timestamp,
    statements,
  };
  return { doc, dropped };
}

if (import.meta.url === pathToFileURL(process.argv[1] || "").href) {
  const [vexPath, sbomPath, version, out] = process.argv.slice(2);
  if (!out) {
    console.error("usage: vex-release.mjs <ost.openvex.json> <bundled-libraries.cdx.json> <version> <out>");
    process.exit(2);
  }
  const epoch = process.env.SOURCE_DATE_EPOCH ? Number(process.env.SOURCE_DATE_EPOCH) : undefined;
  const { doc, dropped } = releaseVex(JSON.parse(readFileSync(vexPath, "utf8")), JSON.parse(readFileSync(sbomPath, "utf8")), version, { epochSeconds: epoch });
  if (!doc.statements.length) {
    console.error("error: no VEX statement matches this release's bundled libraries");
    process.exit(1);
  }
  writeFileSync(out, `${JSON.stringify(doc)}\n`);
  console.log(`${out}: ${doc.statements.length} statements`);
  if (dropped) {
    console.log(`::warning::${dropped} VEX statements name library versions this release doesn't bundle: refresh docs/security/vex/ost.openvex.json (docs/security/vex/README.md)`);
  }
}
