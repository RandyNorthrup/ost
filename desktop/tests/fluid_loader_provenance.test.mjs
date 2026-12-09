// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The Loop host's prebuilt bundle (desktop/vendor/fluid-loader/fluid-loader.js)
// is the one its provenance record names (PROVENANCE.md there: SHA-256, the
// Fluid packages' and esbuild's versions), so a changed bundle comes with a
// rebuild from the lock file and an updated record (Q25, TASK-0572). Node's
// own test runner, no packages: `node --test desktop/tests/*.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const dir = new URL("../vendor/fluid-loader/", import.meta.url);
const read = name => readFileSync(new URL(name, dir));
const record = read("PROVENANCE.md").toString("utf8");

test("the bundle is the one its provenance record names", () => {
    const m = /\| SHA-256 \| `([0-9a-f]{64})` \|/.exec(record);
    assert.ok(m, "PROVENANCE.md names the bundle's SHA-256");
    const actual = createHash("sha256").update(read("fluid-loader.js")).digest("hex");
    assert.equal(actual, m[1], "fluid-loader.js changed: rebuild it from package-lock.json (npm ci && npm run build) and update PROVENANCE.md");
});

test("the record names the versions the lock file builds with", () => {
    const pkg = JSON.parse(read("package.json").toString("utf8"));
    const lock = JSON.parse(read("package-lock.json").toString("utf8"));
    const fluid = /`@fluidframework\/container-loader`, `@fluidframework\/odsp-driver` and `@fluidframework\/synthesize` ([0-9.]+)/.exec(record);
    const esbuild = /esbuild ([0-9.]+) \(`package-lock.json`/.exec(record);
    assert.ok(fluid && esbuild, "PROVENANCE.md names the Fluid and esbuild versions");
    for (const name of ["@fluidframework/container-loader", "@fluidframework/odsp-driver", "@fluidframework/synthesize"]) {
        assert.equal(pkg.dependencies[name], fluid[1], name);
        assert.equal(lock.packages["node_modules/" + name].version, fluid[1], name + " (lock)");
        assert.ok(lock.packages["node_modules/" + name].integrity, name + " has an integrity hash");
    }
    assert.equal(pkg.devDependencies.esbuild, esbuild[1]);
    assert.equal(lock.packages["node_modules/esbuild"].version, esbuild[1]);
    assert.ok(lock.packages["node_modules/esbuild"].integrity);
    // The build the record describes is the one package.json runs.
    assert.ok(record.includes(pkg.scripts.build), "PROVENANCE.md quotes package.json's build script");
});
