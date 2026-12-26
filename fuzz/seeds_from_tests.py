#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Seed the fuzz corpus from OST's unit tests (docs/fuzzing.md).

The text fixtures of the parsers' unit tests (SDP, call signalling and
Trouter JSON, message HTML, cards, links, calendar replies, log lines) are
string literals and `json!` values in the `#[cfg(test)]` modules. This
reads them from the sources and writes each one a target takes as
`fuzz/seeds/<target>/test-<hash>`. The binary seeds come from the packet
builders instead (`fuzz/tests/write_seeds.rs`).

    python3 fuzz/seeds_from_tests.py            # from the repository root
"""

import base64
import hashlib
import json
import os
import re
import sys
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SEEDS = os.path.join(ROOT, "fuzz", "seeds")
MAX_PER_TARGET = 300
MAX_LEN = 64 * 1024

# target -> (source files, which fixtures it takes)
TARGETS = {
    "sdp_parse": (
        ["src/calling/sdp.rs", "src/calling/webrtc_audio.rs", "src/calling/ice.rs",
         "src/calling/twcc.rs", "src/calling/much.rs", "src/calling/incoming.rs",
         "src/calling/meeting_media.rs", "src/calling/webrtc_video.rs", "src/calling/srtp.rs",
         "src/calling/sdp_compress.rs", "src/calling/outgoing.rs"],
        lambda t: any(k in t for k in ("v=0", "a=candidate", "a=crypto", "m=audio", "m=video")),
    ),
    "sdp_compress": (
        ["src/calling/sdp_compress.rs", "src/calling/sdp.rs", "src/calling/webrtc_audio.rs",
         "src/calling/incoming.rs"],
        lambda t: "v=0" in t or (len(t) > 40 and re.fullmatch(r"[A-Za-z0-9+/=\s]+", t) is not None),
    ),
    "call_signaling": (
        ["src/calling/incoming.rs", "src/calling/mod.rs", "src/calling/signaling.rs",
         "src/calling/outgoing.rs", "src/calling/consumer.rs"],
        lambda t: t.lstrip().startswith("{"),
    ),
    "trouter_frame": (
        ["src/trouter/mod.rs", "src/trouter/session.rs", "src/trouter/registrar.rs",
         "src/api/room_remote.rs", "src/api/better_together.rs"],
        lambda t: t.lstrip().startswith("{"),
    ),
    "html_sanitizer": (
        ["src/api/messages.rs", "src/api/chat.rs", "src/calling/meeting_info.rs",
         "src/api/url_preview.rs", "src/api/reader_text.rs", "src/api/compose_blocks.rs",
         "src/html_safe.rs", "src/api/events.rs", "src/api/calendar.rs"],
        lambda t: "<" in t and ">" in t,
    ),
    "chat_message": (
        ["src/api/messages.rs", "src/api/chat.rs", "src/api/chat_sync.rs"],
        lambda t: t.lstrip().startswith("{") and ("content" in t or "messagetype" in t),
    ),
    "adaptive_card": (
        ["src/api/messages.rs", "src/api/reader_text.rs", "src/api/bot_invoke.rs",
         "src/api/app_details.rs"],
        lambda t: t.lstrip().startswith(("{", "[")) and any(
            k in t for k in ("Card", "card", "contentType", "statusCode", "actions", "msteams")),
    ),
    "percent_decode": (
        ["src/text.rs", "src/api/cloud_attach.rs", "src/api/copy_jobs.rs", "src/api/personal_files.rs",
         "src/api/knowledge_agent.rs", "src/api/quick_access.rs", "src/api/messages.rs",
         "src/api/recaps.rs", "src/api/loop_page.rs", "src/api/url_preview.rs",
         "src/api/attendance.rs", "src/calling/outgoing.rs", "desktop/src/teams_link.rs",
         "desktop/src/link_gate.rs"],
        lambda t: "%" in t and "\n" not in t,
    ),
    "p2p_video_sub": (
        ["src/calling/p2p_video_sub_tests.rs", "src/calling/meeting_media_flow_tests.rs"],
        lambda t: '"type"' in t and "p2p-" in t,
    ),
    "teams_link": (
        ["desktop/src/teams_link.rs", "desktop/src/link_gate.rs", "src/calling/outgoing.rs"],
        lambda t: ":" in t and "\n" not in t,
    ),
    "calendar": (
        ["src/api/calendar.rs"],
        lambda t: t.lstrip().startswith(("{", "[", "https://teams.")),
    ),
    "redact": (
        ["src/redact.rs", "src/auth/tokens.rs"],
        lambda t: len(t) > 3,
    ),
}


def unescape(body):
    """A normal (not raw) Rust string literal's text."""
    out, i = [], 0
    while i < len(body):
        c = body[i]
        if c != "\\":
            out.append(c)
            i += 1
            continue
        n = body[i + 1]
        if n == "\n":  # line continuation: skip the newline and indentation
            i += 2
            while i < len(body) and body[i] in " \t\r\n":
                i += 1
            continue
        simple = {"n": "\n", "r": "\r", "t": "\t", "\\": "\\", '"': '"', "'": "'", "0": "\0"}
        if n in simple:
            out.append(simple[n])
            i += 2
        elif n == "x":
            out.append(chr(int(body[i + 2:i + 4], 16)))
            i += 4
        elif n == "u":
            end = body.index("}", i)
            out.append(chr(int(body[i + 3:end], 16)))
            i = end + 1
        else:
            out.append(n)
            i += 2
    return "".join(out)


def tokens(src):
    """(start, end, kind, text) for each string literal, comments skipped;
    kind is "str" or "raw"."""
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            i = src.find("\n", i)
            i = n if i < 0 else i
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif c == "'":
            if src.startswith("'\\", i):
                j = src.find("'", i + 2)
                i = n if j < 0 else j + 1
            elif i + 2 < n and src[i + 2] == "'":
                i += 3
            else:
                i += 1  # a lifetime
        elif c in "rb" and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")):
            m = re.match(r'b?r(#*)"', src[i:])
            if m:
                hashes = m.group(1)
                start = i + m.end()
                end = src.find('"' + hashes, start)
                if end < 0:
                    return
                yield i, end + 1 + len(hashes), "raw", src[start:end]
                i = end + 1 + len(hashes)
            elif src.startswith('b"', i):
                i += 1
            else:
                i += 1
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            yield i, j + 1, "str", unescape(src[i + 1:j])
            i = j + 1
        else:
            i += 1


def json_macros(src, lits):
    """The `json!(…)` values that are plain JSON once Rust's literals are
    written as JSON strings and trailing commas dropped."""
    lit_at = {s: (e, t) for s, e, _, t in lits}
    for m in re.finditer(r"json!\s*\(", src):
        i, depth, out = m.end(), 1, []
        while i < len(src) and depth:
            if i in lit_at:
                end, text = lit_at[i]
                out.append(json.dumps(text))
                i = end
                continue
            c = src[i]
            depth += c in "([{"
            depth -= c in ")]}"
            if depth:
                out.append(c)
            i += 1
        text = re.sub(r",(\s*[}\]])", r"\1", "".join(out))
        try:
            value = json.loads(text)
        except ValueError:
            continue
        if isinstance(value, (dict, list)):
            yield json.dumps(value)


def fixtures(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        src = f.read()
    # A module's own tests: after its #[cfg(test)]; a file of tests
    # (`*_tests.rs`): all of it.
    at = 0 if path.endswith("_tests.rs") else src.find("#[cfg(test)]")
    if at < 0:
        return []
    src = src[at:]
    lits = list(tokens(src))
    return [t for _, _, _, t in lits] + list(json_macros(src, lits))


def main():
    total = 0
    for target, (files, wanted) in TARGETS.items():
        seen = set()
        out = os.path.join(SEEDS, target)
        os.makedirs(out, exist_ok=True)
        for old in os.listdir(out):
            if old.startswith("test-"):
                os.remove(os.path.join(out, old))
        for path in files:
            if not os.path.exists(os.path.join(ROOT, path)):
                continue
            for text in fixtures(path):
                data = text.encode("utf-8", "surrogatepass")
                if not text.strip() or len(data) > MAX_LEN or not wanted(text) or data in seen:
                    continue
                seen.add(data)
                if len(seen) > MAX_PER_TARGET:
                    break
                name = "test-" + hashlib.sha1(data).hexdigest()[:12]
                with open(os.path.join(out, name), "wb") as f:
                    f.write(data)
        if target == "sdp_compress":
            # The SDP fixtures as Teams sends them: base64 of raw DEFLATE
            # with the preset dictionary (sdp_compress.rs).
            with open(os.path.join(ROOT, "src/calling/sdp_dictionary.bin"), "rb") as f:
                zdict = f.read()
            for data in sorted(seen):
                if not data.startswith(b"v="):
                    continue
                c = zlib.compressobj(wbits=-15, zdict=zdict)
                blob = base64.b64encode(c.compress(data) + c.flush())
                name = "test-" + hashlib.sha1(blob).hexdigest()[:12]
                with open(os.path.join(out, name), "wb") as f:
                    f.write(blob)
        print(f"{target}: {len(seen)}")
        total += len(seen)
    print(f"total: {total}", file=sys.stderr)


if __name__ == "__main__":
    main()
