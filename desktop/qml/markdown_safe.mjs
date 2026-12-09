// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Markdown from a service (Copilot's meeting notes and template previews)
// made safe for Text.MarkdownText (TASK-0459, security review H-05; Q25,
// TASK-0566): it never shows a picture or raw HTML, because Qt's Markdown
// (md4c) loads <img> and ![](url) pictures with no click. Images become
// links (their text stays): every run of "!" before "[" goes, so no "!["
// is left. Every "<" becomes "&lt;", so no HTML (or <autolink>) is left.
// Both apply everywhere, code spans and fenced code included: telling code
// from text the way md4c does (backslash escapes, spans over lines, fences
// in list items) can't be matched line by line, and any mismatch let a
// picture through. The cost is that code shows "&lt;" for "<" and "[" for
// "![". Links ([text](url)) are kept. Tested by
// desktop/tests/markdown_safe.test.mjs.

export function safeMarkdown(t) {
    const text = t === undefined || t === null ? "" : String(t);
    return text.replace(/!+\[/g, "[").replace(/</g, "&lt;");
}
