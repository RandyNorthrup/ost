// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// QML remote-picture lint (TASK-0583).
//
// Qt's Image, AnimatedImage and BorderImage load an http(s) source through
// the QML engine's network access, with no size cap, no check of what the
// bytes are and nothing kept on disk. Every remote picture goes through the
// engine's checked fetch instead (backend.picture, backend.appPicture,
// backend.cardImage, backend.funImage and the other Rust calls below, which
// hand QML a cache file), and the engine's network access refuses anything
// but a short list of Microsoft's static hosts (native.cpp). This lint keeps
// it that way: each `source:` of such an item (or of a QML file or inline
// component whose root is one) must be, in every value it can take,
//   - a string literal that isn't a remote address (a bundled asset);
//   - a concatenation led by a literal that fixes a local scheme or path
//     ("../assets/…" + x, "image://fluent/" + x, "file://" + x, "data:…");
//   - "" or a call to one of the checked calls, whole;
// or the binding must be listed in qml_remote_image_allow.mjs with the
// reason its value is always local (a file Rust wrote, a file the user
// picked). A remote literal outside a checked call is always a finding.
//
// The condition of a ?: and the left side of || can be anything; a
// `{ backend.emoticonsVersion; return … }` block is read through its
// return. JavaScript that assigns `.source` imperatively is out of scope
// (the engine's network allowlist still applies to it).
//
// Usage: node desktop/tests/qml_remote_image.mjs [qml dir]   (exit 1 on findings)

import { readFileSync, readdirSync } from "node:fs";
import { join, basename } from "node:path";
import { mask, objects, childProps, lineOf, collapse, bindingId, closeOf, topLevel } from "./qml_text_format.mjs";
import { REMOTE_IMAGE_ALLOW } from "./qml_remote_image_allow.mjs";

const IMAGE_TYPES = new Set(["Image", "AnimatedImage", "BorderImage"]);
// Rust calls that return a local file URL (or "") for a picture.
export const CHECKED = [
  "picture",
  "appPicture",
  "cardImage",
  "funImage",
  "emoticonUrl",
  "emoticonCategoryIcon",
  "photoFor",
  "photoKept",
  "fileThumbnail",
];
// (The backend as Main.qml names it, or typed through the Backends singleton.)
const CHECKED_CALL = new RegExp(`^(?:backend|Backends\\.core)\\.(?:${CHECKED.join("|")})\\s*\\(`);
const LOCAL_LEAD = /^(\.\.?\/|qrc:|image:\/\/|file:\/\/|data:|assets\/)/i;
const REMOTE = /^\s*(https?:|\/\/)/i;
const ALLOW = new Map(REMOTE_IMAGE_ALLOW.map((e) => [`${e.file}#${e.id}`, e]));

const STRING = /^(?:"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`[^`$]*`)/;

function unquote(s) {
  return s.slice(1, -1).replace(/\\(.)/g, "$1");
}

// Strips one pair of brackets around the whole expression.
function unwrap(e) {
  e = e.trim();
  while (e.startsWith("(") && closeOf(mask(e), 0) === e.length) e = e.slice(1, -1).trim();
  return e;
}

// Index of the first `||` outside brackets (masked text), or -1.
function topLevelOr(m) {
  let d = 0;
  for (let i = 0; i < m.length - 1; i++) {
    const c = m[i];
    if ("([{".includes(c)) d++;
    else if (")]}".includes(c)) d--;
    else if (d === 0 && c === "|" && m[i + 1] === "|") return i;
  }
  return -1;
}

// The values a source expression can take: the branches of ?: and ||,
// with the conditions left out.
function branches(e) {
  e = unwrap(e);
  const m = mask(e);
  const q = topLevel(m, "?");
  if (q >= 0) {
    let d = 0;
    let depth = 0;
    for (let i = q + 1; i < m.length; i++) {
      const c = m[i];
      if ("([{".includes(c)) depth++;
      else if (")]}".includes(c)) depth--;
      else if (depth === 0 && c === "?") d++;
      else if (depth === 0 && c === ":") {
        if (d === 0) return [...branches(e.slice(q + 1, i)), ...branches(e.slice(i + 1))];
        d--;
      }
    }
    return [e];
  }
  const or = topLevelOr(m);
  if (or >= 0) return [...branches(e.slice(0, or)), ...branches(e.slice(or + 2))];
  return [e];
}

// "ok", "remote" (a remote literal) or "dynamic" (needs a review).
export function classifyBranch(b) {
  b = unwrap(b);
  if (b === "") return "ok";
  const s = STRING.exec(b);
  if (s) {
    const lead = unquote(s[0]);
    if (REMOTE.test(lead)) return "remote";
    const rest = b.slice(s[0].length).trim();
    if (rest === "") return "ok";
    if (!rest.startsWith("+")) return "dynamic";
    if (LOCAL_LEAD.test(lead)) return "ok";
    // Literals only: their whole text decides.
    const parts = b.split(/\s*\+\s*/);
    if (parts.every((p) => STRING.test(p) && STRING.exec(p)[0] === p)) {
      return REMOTE.test(parts.map(unquote).join("")) ? "remote" : "ok";
    }
    return "dynamic";
  }
  if (CHECKED_CALL.test(b)) {
    const open = b.indexOf("(");
    if (closeOf(mask(b), open) === b.length) return "ok";
  }
  // A remote literal anywhere else in it (`root.cdn + "x"` aside, which
  // is dynamic) is still remote.
  if (/["'`]\s*https?:\/\//i.test(b.replace(/(?:backend|Backends\.core)\.\w+\s*\((?:[^()]|\([^()]*\))*\)/g, ""))) return "remote";
  return "dynamic";
}

// The expression a source binding returns: a `{ dep; dep; return e }`
// block is read through its return, when what comes before it only reads
// properties (to depend on them).
export function sourceExpr(v) {
  v = v.trim();
  if (!v.startsWith("{")) return v;
  const inner = v.slice(1, v.lastIndexOf("}")).trim();
  const m = mask(inner);
  const r = /(^|[\s;])return\b/.exec(m);
  if (!r) return null;
  const before = inner.slice(0, r.index + r[1].length);
  const reads = before.split(/[;\n]/).map((x) => x.trim());
  if (!reads.every((x) => x === "" || /^[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*)*$/.test(x))) return null;
  const after = inner.slice(r.index + r[0].length).trim().replace(/;\s*$/, "");
  if (mask(after).includes(";")) return null;
  return after;
}

export function classify(value) {
  const e = sourceExpr(value);
  if (e === null) return "dynamic";
  const kinds = branches(e).map(classifyBranch);
  if (kinds.includes("remote")) return "remote";
  return kinds.includes("dynamic") ? "dynamic" : "ok";
}

// Findings: { file, line, kind, text, id } where kind is "remote" (a
// remote literal) or "unreviewed" (a source not proved local, not in the
// allowlist). `stale`: allowlist entries that match no binding any more.
export function lintDir(dir, allow = ALLOW) {
  const files = readdirSync(dir)
    .filter((f) => f.endsWith(".qml"))
    .sort();
  const parsed = files.map((f) => {
    const raw = readFileSync(join(dir, f), "utf8");
    const src = mask(raw, true);
    const m = mask(raw);
    const objs = objects(src, m);
    for (const o of objs) o.props = childProps(src, m, o.open, o.close);
    return { f, src, objs };
  });
  // Files and inline components whose root is an image.
  const imageTypes = new Set(IMAGE_TYPES);
  for (const p of parsed) {
    const first = p.objs.filter((o) => !o.component).sort((a, b) => a.open - b.open)[0];
    if (first && IMAGE_TYPES.has(first.type)) imageTypes.add(basename(p.f, ".qml"));
  }
  const findings = [];
  const used = new Set();
  for (const p of parsed) {
    const local = new Set(p.objs.filter((o) => o.component && imageTypes.has(o.type)).map((o) => o.component));
    for (const o of p.objs) {
      const t = o.type.includes(".") ? o.type.split(".").pop() : o.type;
      if (!imageTypes.has(t) && !local.has(t)) continue;
      const source = o.props.find((x) => x.name === "source");
      if (!source) continue;
      const kind = classify(source.value);
      if (kind === "ok") continue;
      const text = collapse(source.value);
      const key = bindingId(p.f, text);
      const line = lineOf(p.src, source.at);
      if (kind === "remote") findings.push({ file: p.f, line, kind, text });
      else if (allow.has(key)) used.add(key);
      else findings.push({ file: p.f, line, kind: "unreviewed", id: key.split("#")[1], text });
    }
  }
  const stale = [...allow.keys()].filter((k) => !used.has(k));
  return { findings, stale };
}

export function describe(f) {
  const head = `${f.file}:${f.line}: source: ${f.text.slice(0, 160)}${f.text.length > 160 ? "…" : ""}\n  `;
  return f.kind === "remote"
    ? head + "loads a remote address directly: wrap it in backend.picture() (backend.appPicture() for an app icon)"
    : head +
        "can't be shown to be local: wrap it in backend.picture(), or, if it is always a local file, list it in " +
        `desktop/tests/qml_remote_image_allow.mjs as { file: "${f.file}", id: "${f.id}", why: "..." }`;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const dir = process.argv[2] || new URL("../qml", import.meta.url).pathname;
  const { findings, stale } = lintDir(dir);
  for (const f of findings) console.log(describe(f));
  for (const s of stale) console.log(`stale allowlist entry (no such binding any more): ${s}`);
  console.log(`${findings.length} finding(s), ${stale.length} stale allowlist entr${stale.length === 1 ? "y" : "ies"}`);
  process.exit(findings.length || stale.length ? 1 : 0);
}
