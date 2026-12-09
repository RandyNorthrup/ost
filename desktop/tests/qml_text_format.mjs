// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// QML text-format lint (TASK-0459, security review H-05).
//
// A QML Text or Label with no textFormat uses Text.AutoText: Qt guesses
// (Qt::mightBeRichText) whether the string is markup and, when it is, renders
// it as styled text, which fetches <img src> from http(s) and file:// with no
// click. Message text, names and card fields come from other people, so a
// Text that shows anything but a literal must say how to render it:
// Text.PlainText for untrusted strings, or a rich format for HTML that Rust
// has already sanitized (or that QML built from escaped pieces), which must
// then be listed in qml_rich_text_allow.mjs with the reason.
//
// Checked: every object of type Text or Label, every inline component and
// QML file whose root is a Text or Label (their instances inherit the root's
// textFormat), and their `text:` bindings. A binding is literal when the
// value it can show is only string literals or qsTr()/qsTranslate() of
// string literals (the condition of a ?: can be anything). JavaScript that
// assigns `.text` imperatively is out of scope.
//
// Usage: node desktop/tests/qml_text_format.mjs [qml dir]   (exit 1 on findings)

import { readFileSync, readdirSync } from "node:fs";
import { join, basename } from "node:path";
import { createHash } from "node:crypto";
import { RICH_TEXT_ALLOW } from "./qml_rich_text_allow.mjs";

const BASE_TYPES = new Set(["Text", "Label"]);
// Plain text unless told otherwise (Qt 6), so only their rich formats count.
const EDIT_TYPES = new Set(["TextEdit", "TextArea"]);

// A rich-text binding's identity: its file and a hash of its text binding
// (whitespace collapsed), so an entry survives line moves but any edit to
// the binding needs a fresh look.
export function bindingId(file, text) {
  return `${file}#${createHash("sha256").update(text).digest("hex").slice(0, 10)}`;
}
const RICH_ALLOW = new Map(RICH_TEXT_ALLOW.map((e) => [`${e.file}#${e.id}`, e]));

// ---------------------------------------------------------------------------
// Lexing helpers

// Replaces comments with spaces and (unless keepStrings) string/regex literal
// contents with "x", keeping every newline and the string delimiters, so
// offsets and line numbers in the masked text match the source.
export function mask(src, keepStrings = false) {
  const out = src.split("");
  let i = 0;
  const n = src.length;
  let lastSig = ""; // last significant (non-space, non-comment) char
  let lastWord = "";
  const blank = (a, b) => {
    for (let k = a; k < b; k++) if (out[k] !== "\n") out[k] = " ";
  };
  const fill = (a, b) => {
    if (keepStrings) return;
    for (let k = a; k < b; k++) if (out[k] !== "\n") out[k] = "x";
  };
  while (i < n) {
    const c = src[i];
    const d = src[i + 1];
    if (c === "/" && d === "/") {
      const e = src.indexOf("\n", i);
      const end = e < 0 ? n : e;
      blank(i, end);
      i = end;
      continue;
    }
    if (c === "/" && d === "*") {
      const e = src.indexOf("*/", i + 2);
      const end = e < 0 ? n : e + 2;
      blank(i, end);
      i = end;
      continue;
    }
    if (c === '"' || c === "'" || c === "`") {
      let j = i + 1;
      while (j < n && src[j] !== c) {
        if (src[j] === "\\") j++;
        else if (src[j] === "\n" && c !== "`") break;
        j++;
      }
      fill(i + 1, Math.min(j, n));
      i = j + 1;
      lastSig = c;
      lastWord = "";
      continue;
    }
    if (c === "/") {
      const regexOk =
        lastSig === "" ||
        "(,=:[!&|?{};+-*%<>~^".includes(lastSig) ||
        ["return", "typeof", "case", "in", "of"].includes(lastWord);
      if (regexOk) {
        let j = i + 1;
        let cls = false;
        while (j < n && src[j] !== "\n") {
          if (src[j] === "\\") j += 2;
          else if (src[j] === "[") (cls = true), j++;
          else if (src[j] === "]") (cls = false), j++;
          else if (src[j] === "/" && !cls) break;
          else j++;
        }
        if (j < n && src[j] === "/") {
          fill(i + 1, j);
          i = j + 1;
          while (i < n && /[a-z]/.test(src[i])) i++;
          lastSig = "/";
          lastWord = "";
          continue;
        }
      }
    }
    if (/\s/.test(c)) {
      i++;
      continue;
    }
    if (/[A-Za-z_$0-9]/.test(c)) {
      let j = i;
      while (j < n && /[A-Za-z_$0-9]/.test(src[j])) j++;
      lastWord = src.slice(i, j);
      lastSig = src[j - 1];
      i = j;
      continue;
    }
    lastSig = c;
    lastWord = "";
    i++;
  }
  return out.join("");
}

const OPEN = { "{": "}", "(": ")", "[": "]" };

// Index just past the bracket that closes the one at `at` (masked text).
export function closeOf(m, at) {
  const stack = [];
  for (let i = at; i < m.length; i++) {
    const c = m[i];
    if (OPEN[c]) stack.push(OPEN[c]);
    else if (c === "}" || c === ")" || c === "]") {
      stack.pop();
      if (stack.length === 0) return i + 1;
    }
  }
  return m.length;
}

const CONT_END = /(\?|:|\+|-|\*|\/|%|&&|\|\||\(|\[|,|\.|=|!|<|>|\bnew|\breturn)\s*$/;
const CONT_START = /^\s*(\?|:|\+|-|\*|\/|%|&&|\|\||\.|\)|\]|,|=|<|>|\binstanceof\b|\bin\b)/;

// End of a property value starting at `at` (masked text): a { } block, or an
// expression that runs to the end of the line, continued over lines that end
// or start with an operator or sit inside an open bracket.
function valueEnd(m, at) {
  let i = at;
  while (i < m.length && (m[i] === " " || m[i] === "\t")) i++;
  if (m[i] === "{") return closeOf(m, i);
  let depth = 0;
  for (; i < m.length; i++) {
    const c = m[i];
    if (OPEN[c]) depth++;
    else if (c === "}" || c === ")" || c === "]") {
      if (depth === 0) return i;
      depth--;
    } else if (c === ";" && depth === 0) return i;
    else if (c === "\n" && depth === 0) {
      const lineStart = m.lastIndexOf("\n", i - 1) + 1;
      const thisLine = m.slice(lineStart, i);
      const nl = m.indexOf("\n", i + 1);
      const nextLine = m.slice(i + 1, nl < 0 ? m.length : nl);
      if (CONT_END.test(thisLine) || (nextLine.trim() && CONT_START.test(nextLine))) continue;
      return i;
    }
  }
  return i;
}

export function lineOf(src, idx) {
  let n = 1;
  for (let i = 0; i < idx; i++) if (src[i] === "\n") n++;
  return n;
}

// ---------------------------------------------------------------------------
// Literal classification

// True when every value the expression can produce is a string literal or a
// translation of one.
export function isLiteral(expr) {
  let e = expr.trim();
  if (e.startsWith("{")) return false; // a JS block: not worth proving
  // Strings to S (no quotes or brackets left inside them).
  e = e
    .replace(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'/g, "S")
    .replace(/`[^`$]*`/g, "S");
  for (;;) {
    const f = e
      .replace(/\bqsTr\(\s*S\s*(,\s*S\s*)?(,\s*-?\d+\s*)?\)/g, "S")
      .replace(/\bqsTranslate\(\s*S\s*,\s*S\s*(,\s*S\s*)?(,\s*-?\d+\s*)?\)/g, "S")
      .replace(/\bqsTrId\(\s*S\s*\)/g, "S")
      .replace(/\(\s*S\s*\)/g, "S")
      .replace(/S\s*\+\s*S/g, "S");
    if (f === e) break;
    e = f;
  }
  return litExpr(e.trim());
}

export function topLevel(e, ch, from = 0) {
  let d = 0;
  for (let i = from; i < e.length; i++) {
    const c = e[i];
    if (c === "(" || c === "[" || c === "{") d++;
    else if (c === ")" || c === "]" || c === "}") d--;
    else if (d === 0 && c === ch) return i;
  }
  return -1;
}

function litExpr(e) {
  e = e.trim();
  if (e === "S" || /^-?\d+(\.\d+)?$/.test(e)) return true;
  if (e.startsWith("(") && closeOfPlain(e, 0) === e.length) return litExpr(e.slice(1, -1));
  const q = topLevel(e, "?");
  if (q < 0) return false;
  // Matching ':' for this '?', skipping nested ?: pairs.
  let d = 0;
  let depth = 0;
  for (let i = q + 1; i < e.length; i++) {
    const c = e[i];
    if (c === "(" || c === "[" || c === "{") depth++;
    else if (c === ")" || c === "]" || c === "}") depth--;
    else if (depth === 0 && c === "?") d++;
    else if (depth === 0 && c === ":") {
      if (d === 0) return litExpr(e.slice(q + 1, i)) && litExpr(e.slice(i + 1));
      d--;
    }
  }
  return false;
}

function closeOfPlain(e, at) {
  let d = 0;
  for (let i = at; i < e.length; i++) {
    if (e[i] === "(") d++;
    else if (e[i] === ")") {
      d--;
      if (d === 0) return i + 1;
    }
  }
  return -1;
}

// ---------------------------------------------------------------------------
// Objects

const OBJ_RE = /(^|[\s{};:])((?:component\s+([A-Z]\w*)\s*:\s*)?)([A-Z]\w*(?:\.[A-Z]\w*)*)\s*\{/g;

// Direct child properties of the object whose body is m[open+1 .. close-1].
export function childProps(src, m, open, close) {
  const props = [];
  let i = open + 1;
  let stmtStart = true;
  while (i < close - 1) {
    const c = m[i];
    if (stmtStart) {
      const rest = m.slice(i, Math.min(close, i + 200));
      const pm = /^[ \t]*([a-z_]\w*(?:\.\w+)*)[ \t]*:(?!:)/.exec(rest);
      const decl = /^[ \t]*(?:(?:readonly|required|default)\s+)*property\s/.exec(rest);
      if (pm && !decl) {
        const vStart = i + pm[0].length;
        const vEnd = valueEnd(m, vStart);
        props.push({ name: pm[1], at: i + pm[0].indexOf(pm[1]), value: src.slice(vStart, vEnd).trim(), vStart, vEnd });
        i = vEnd;
        stmtStart = false;
        continue;
      }
    }
    if (OPEN[c]) {
      // Skip a child object, a JS block or an expression's brackets.
      i = closeOf(m, i);
      stmtStart = false;
      continue;
    }
    stmtStart = c === "\n" || c === ";" || (stmtStart && (c === " " || c === "\t"));
    i++;
  }
  return props;
}

export function objects(src, m) {
  const objs = [];
  OBJ_RE.lastIndex = 0;
  let r;
  while ((r = OBJ_RE.exec(m))) {
    const open = r.index + r[0].length - 1;
    const close = closeOf(m, open);
    objs.push({ type: r[4], component: r[3] || null, open, close, typeAt: r.index + r[1].length });
    OBJ_RE.lastIndex = open + 1;
  }
  return objs;
}

export function collapse(s) {
  return s.replace(/\s+/g, " ").trim();
}

// ---------------------------------------------------------------------------
// The lint

// Findings: { file, line, kind, text } where kind is "no-format" (non-literal
// text, no textFormat) or "rich-unlisted" (non-literal text in a rich format,
// not in the allowlist; `id` is its allowlist id). `stale`: allowlist entries
// that match no binding any more.
export function lintDir(dir, allow = RICH_ALLOW) {
  const files = readdirSync(dir)
    .filter((f) => f.endsWith(".qml"))
    .sort();
  const parsed = files.map((f) => {
    const raw = readFileSync(join(dir, f), "utf8");
    const src = mask(raw, true);
    const m = mask(raw);
    const objs = objects(src, m);
    for (const o of objs) o.props = childProps(src, m, o.open, o.close);
    return { f, src, m, objs };
  });

  // Text-like types: Text and Label, plus files and inline components whose
  // root is one. `formatted` = the definition sets textFormat itself.
  const fileTypes = new Map();
  for (const p of parsed) {
    const root = p.objs.find((o) => !o.component);
    if (root && root.open === p.objs.reduce((a, o) => Math.min(a, o.open), Infinity) && BASE_TYPES.has(root.type))
      fileTypes.set(basename(p.f, ".qml"), root.props.some((x) => x.name === "textFormat"));
  }

  const findings = [];
  const usedAllow = new Set();
  for (const p of parsed) {
    // Text-like objects whose text a wrapper forwards (`property alias
    // text: inner.text`): what goes in comes from the wrapper's users, so
    // the inner object needs a textFormat like any binding (Q25, round 3).
    const aliased = new Set([...p.m.matchAll(/\bproperty\s+alias\s+\w+\s*:\s*(\w+)\.text\b/g)].map((x) => x[1]));
    const local = new Map();
    for (const o of p.objs)
      if (o.component && (BASE_TYPES.has(o.type) || fileTypes.has(o.type)))
        local.set(o.component, o.props.some((x) => x.name === "textFormat") || fileTypes.get(o.type) === true);
    for (const o of p.objs) {
      const t = o.type.includes(".") ? o.type.split(".").pop() : o.type;
      const qualified = o.type.includes(".") ? o.type.split(".")[0] : null;
      let textLike =
        (BASE_TYPES.has(t) || EDIT_TYPES.has(t)) && (!qualified || /^(QQC2?|T|Controls)$/.test(qualified));
      let inherited = false;
      if (!textLike && !qualified && local.has(t)) (textLike = true), (inherited = local.get(t));
      if (!textLike && !qualified && fileTypes.has(t)) (textLike = true), (inherited = fileTypes.get(t));
      if (!textLike && qualified) {
        // File.Component from another file's inline components.
        const other = parsed.find((x) => basename(x.f, ".qml") === qualified);
        const def = other && other.objs.find((x) => x.component === t);
        if (def && (BASE_TYPES.has(def.type) || fileTypes.has(def.type))) {
          textLike = true;
          inherited = def.props.some((x) => x.name === "textFormat") || fileTypes.get(def.type) === true;
        }
      }
      if (!textLike) continue;
      const fmt = o.props.find((x) => x.name === "textFormat");
      const id = o.props.find((x) => x.name === "id");
      if (id && aliased.has(id.value.trim()) && !fmt && !inherited && !EDIT_TYPES.has(t)) {
        findings.push({
          file: p.f,
          line: lineOf(p.src, id.at),
          offset: id.at,
          kind: "no-format",
          text: `alias of ${id.value.trim()}.text`,
        });
        continue;
      }
      const text = o.props.find((x) => x.name === "text");
      if (!text || isLiteral(text.value)) continue;
      const line = lineOf(p.src, text.at);
      if (!fmt) {
        if (!inherited && !EDIT_TYPES.has(t))
          findings.push({ file: p.f, line, offset: text.at, kind: "no-format", text: collapse(text.value) });
        continue;
      }
      if (/^(Text|Label|TextEdit|TextArea)\.PlainText$/.test(fmt.value.trim())) continue;
      const key = bindingId(p.f, collapse(text.value));
      if (allow.has(key)) usedAllow.add(key);
      else
        findings.push({
          file: p.f,
          line,
          kind: "rich-unlisted",
          id: key.split("#")[1],
          text: collapse(text.value),
          format: collapse(fmt.value),
        });
    }
  }
  const stale = [...allow.keys()].filter((k) => !usedAllow.has(k));
  return { findings, stale };
}

export function describe(f) {
  const head = `${f.file}:${f.line}: text: ${f.text.slice(0, 160)}${f.text.length > 160 ? "…" : ""}\n  `;
  return f.kind === "no-format"
    ? head + "shows non-literal text with no textFormat (Qt guesses rich text): add textFormat: Text.PlainText"
    : head +
        `renders non-literal text as ${f.format}: escape what comes from elsewhere (theme.esc) or use ` +
        `Text.PlainText, then list it in desktop/tests/qml_rich_text_allow.mjs as { file: "${f.file}", id: "${f.id}", why: "..." }`;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const dir = process.argv[2] || new URL("../qml", import.meta.url).pathname;
  const { findings, stale } = lintDir(dir);
  for (const f of findings) console.log(describe(f));
  for (const s of stale) console.log(`stale allowlist entry (no such binding any more): ${s}`);
  console.log(`${findings.length} finding(s), ${stale.length} stale allowlist entr${stale.length === 1 ? "y" : "ies"}`);
  process.exit(findings.length || stale.length ? 1 : 0);
}
