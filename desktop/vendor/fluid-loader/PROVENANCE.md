# Provenance: fluid-loader.js

`fluid-loader.js` is a prebuilt bundle that OST embeds (`include_str!`) for
its Loop page host (docs/spec/loop-host.md). It is not written by hand: it
is esbuild's bundle of `entry.js` and the npm packages that
`package-lock.json` pins.

| | |
|---|---|
| File | `desktop/vendor/fluid-loader/fluid-loader.js` |
| SHA-256 | `97fc266e83bf00196a765cd996782867351476d311f14b08633f6558304e7478` |
| Entry point | `entry.js` (this folder) |
| Packages | `@fluidframework/container-loader`, `@fluidframework/odsp-driver` and `@fluidframework/synthesize` 2.118.1 and their dependencies, from registry.npmjs.org at the versions and `integrity` hashes in `package-lock.json` (licences: THIRD-PARTY-LICENSES.md) |
| Bundler | esbuild 0.28.2 (`package-lock.json`, with its own `integrity`) |
| Build | `npm ci && npm run build` in this folder (`package.json` `scripts.build`: `esbuild entry.js --bundle --format=iife --global-name=OstFluid --minify --target=es2022 --platform=browser --legal-comments=eof --outfile=fluid-loader.js`) |

## Reproduced

The bundle is the same byte for byte whatever builds it, so anyone can check
it against their own rebuild:

- 2026-12-05 (TASK-0543): Ubuntu 26.04, its Node 22.22.1 (CI's); two builds in different
  folders, identical to the committed file.
- 2026-12-05 (TASK-0572): Windows 11, Node 26.13.0, `npm ci && npm run
  build` from this folder's `package.json`, `package-lock.json` and
  `entry.js`: SHA-256 `97fc266e…7478`, the committed file's.
- 2026-12-31 (TASK-1417): Arch Linux, Node 24.21.0, with ws 8.23.4 in the
  lock file in place of 8.23.0: the same file, because ws, which only Node
  uses, isn't in the bundle.

## Checked

`desktop/tests/fluid_loader_provenance.test.mjs` (CI's JavaScript tests job)
fails when the committed bundle's SHA-256 isn't the one above, or when
`package.json` and `package-lock.json` name other versions of the Fluid
packages or esbuild than this record does. A change to the bundle therefore
comes with a rebuild from the lock file and an updated record.
