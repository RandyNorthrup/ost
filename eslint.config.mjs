// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// ESLint for OST's JavaScript (CONTRIBUTING.md "Code style"): ESLint's
// recommended rules everywhere, with each file's own globals. CI runs it
// (ci.yml "Lint"), and so does `just lint` (tools/lint/lint.sh); the linter
// itself is pinned in tools/lint/package-lock.json.
//
// JavaScript inside .qml files is QML's, checked by qmllint instead.
import { createRequire } from "node:module";

// The packages live in tools/lint/node_modules (`npm ci --prefix tools/lint`).
const require = createRequire(new URL("./tools/lint/package.json", import.meta.url));
const js = require("@eslint/js");
const globals = require("globals");

// QML's JavaScript resources (desktop/qml/*.js) start with QML directives
// (`.pragma library`, `.import`) that aren't JavaScript. Blank them out
// (keeping the line numbers) so ESLint parses the rest.
const qmlDirectives = {
  preprocess(text) {
    return [text.replace(/^\.(pragma|import)\b[^\n]*/gm, "")];
  },
  postprocess(messages) {
    return messages.flat();
  },
  supportsAutofix: true,
};

export default [
  {
    ignores: [
      "target/**",
      "**/node_modules/**",
      // A third-party bundle built by esbuild (desktop/vendor/fluid-loader/package.json).
      "desktop/vendor/fluid-loader/fluid-loader.js",
    ],
  },
  js.configs.recommended,
  {
    linterOptions: { reportUnusedDisableDirectives: "error" },
    languageOptions: { ecmaVersion: 2024, sourceType: "module" },
    rules: {
      // Unused arguments document a callback's signature; unused variables
      // are still errors. A leading underscore marks one kept on purpose.
      "no-unused-vars": ["error", { args: "none", varsIgnorePattern: "^_", caughtErrors: "none" }],
      // An empty catch is a best-effort call whose failure is ignored on
      // purpose (posting to a frame that has gone, JSON that isn't);
      // every other empty block is still an error.
      "no-empty": ["error", { allowEmptyCatch: true }],
    },
  },
  // Scripts OST injects into web pages (the TeamsJS app host, Loop and
  // PowerPoint hosts, the media gate): classic browser scripts with Qt's
  // WebChannel.
  {
    files: ["desktop/src/**/*.js"],
    languageOptions: {
      sourceType: "script",
      // __OST_MEDIA_LOG: set by the backend before media_gate.js runs, in
      // debug runs only (the script checks typeof first).
      globals: { ...globals.browser, qt: "readonly", QWebChannel: "readonly", __OST_MEDIA_LOG: "readonly" },
    },
  },
  // QML's JavaScript: ES modules (.mjs) and `.pragma library` scripts (.js)
  // run by the QML engine, which provides Qt, console and qsTr.
  {
    files: ["desktop/qml/**/*.mjs", "desktop/qml/**/*.js"],
    languageOptions: {
      globals: {
        Qt: "readonly",
        console: "readonly",
        qsTr: "readonly",
        qsTranslate: "readonly",
        URL: "readonly",
      },
    },
  },
  {
    files: ["desktop/qml/**/*.js"],
    processor: qmlDirectives,
    languageOptions: { sourceType: "script" },
    rules: {
      // A `.pragma library` script's top-level functions and constants
      // are what QML imports from it, so only local ones can be unused.
      "no-unused-vars": ["error", { vars: "local", args: "none", varsIgnorePattern: "^_", caughtErrors: "none" }],
    },
  },
  // Node: the tests, packaging and performance tools.
  {
    files: ["desktop/tests/**", "desktop/packaging/**", "tools/**", "eslint.config.mjs"],
    languageOptions: { globals: { ...globals.node } },
  },
  {
    files: ["desktop/vendor/fluid-loader/entry.js"],
    languageOptions: { globals: { ...globals.browser } },
  },
];
