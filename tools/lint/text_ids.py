#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Every text OST shows is in one of its two language lists (TASK-1346).

OST shows a text in the app language only when desktop/i18n/ids.json gives it
a Teams string id. A text Teams has no wording for stands in
desktop/i18n/untranslated.txt and stays English. A text in neither stays
English too, and nobody notices: 1,281 were found so, 866 of them texts Teams
has.

This reads OST's texts (qsTr in QML, tr in Rust) with l10n.py's own reader and
fails for each one in neither list, with where it is used. A text is its
English and its second argument: qsTr("Join") and qsTr("Join", "calling:k1")
are two. One whose second argument is "reply:..." takes its wording from
Teams' answer and needs no list, nor does one that only a Rust test file
(..._tests.rs) holds.

A Rust text can reach tr() through a variable, written somewhere else. l10n.py
reads those where they are written (its RUST_LATER). A tr() of a variable it
can't follow fails too, or its texts would stay English unseen.

The texts missing when this check began are named one by one in
tools/lint/text-ids-baseline.txt. It may only shrink: a new text can't take
the place of one that got its id, and `--update` takes lines out, never in.

Usage: tools/lint/text_ids.py            check
       tools/lint/text_ids.py --update   take what is no longer missing out of
                                         the baseline
"""

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
I18N = os.path.join(ROOT, "desktop", "i18n")
BASELINE = os.path.join(ROOT, "tools", "lint", "text-ids-baseline.txt")

sys.path.insert(0, I18N)
import l10n  # noqa: E402

# A place ("file:line") in a Rust test file: the app never shows what only stands there.
TEST_PLACE = re.compile(r"tests\.rs:\d+$")

HEADER = (
    "# Texts in neither desktop/i18n/ids.json nor untranslated.txt when tools/lint/text_ids.py began (TASK-1346).\n"
    "# Lines may only go: `python3 tools/lint/text_ids.py --update` takes out those that are in a list now.\n"
)


def line_of(key):
    """A text's line in the baseline, and the start of its line in untranslated.txt."""
    return f"{json.dumps(key[0], ensure_ascii=False)}\t{key[1]}"


def read_lines(path):
    """The texts a list of lines names, in its order: [(text, second argument)]."""
    out = []
    with open(path, encoding="utf-8") as f:
        # (Not splitlines: a text may hold U+2028, which that takes for a line's end.)
        for n, line in enumerate(f.read().split("\n"), 1):
            if not line.strip() or line.startswith("#"):
                continue
            cols = line.split("\t")
            try:
                text = json.loads(cols[0])
            except ValueError:
                text = None
            if not isinstance(text, str) or len(cols) < 2:
                where = f"{os.path.relpath(path, ROOT)}:{n}"
                raise ValueError(f"{where}: not a text in quotes, a tab and its second argument")
            out.append((text, cols[1]))
    return out


def read_ids(path):
    """The texts ids.json gives a Teams string id."""
    with open(path, encoding="utf-8") as f:
        return {(row[0], row[1] or "") for row in json.load(f)}


def judge(found, listed, baseline):
    """(new, gone): the texts in no list that the baseline doesn't name, and
    the baseline's texts that aren't missing any more."""
    missing = {k for k in found if k not in listed and not k[1].startswith("reply:")}
    return sorted(missing - set(baseline)), sorted(set(baseline) - missing)


def main(argv=None):
    ap = argparse.ArgumentParser(description="Every text OST shows is in ids.json or untranslated.txt.")
    ap.add_argument("--update", action="store_true", help="take what is no longer missing out of the baseline")
    args = ap.parse_args(argv)
    try:
        listed = read_ids(os.path.join(I18N, "ids.json")) | set(read_lines(os.path.join(I18N, "untranslated.txt")))
        baseline = read_lines(BASELINE)
    except ValueError as e:
        print(f"text_ids: {e}", file=sys.stderr)
        return 1
    found = {k: places for k, places in l10n.qml_strings().items() if not all(map(TEST_PLACE.search, places))}
    if not found:
        print("text_ids: no text read at all", file=sys.stderr)
        return 1
    blind = [place for place in l10n.rust_blind() if not TEST_PLACE.search(place)]
    new, gone = judge(found, listed, baseline)
    if args.update and gone:
        with open(BASELINE, "w", encoding="utf-8") as f:
            f.write(HEADER + "".join(line_of(k) + "\n" for k in sorted(set(baseline) - set(gone))))
        print(f"text_ids: {len(gone)} taken out of the baseline, {len(set(baseline)) - len(gone)} left")
    elif gone:
        print(f"note: {len(gone)} of the baseline's texts are no longer missing (--update takes them out):")
        for k in gone[:10]:
            print(f"  {line_of(k)}")
    for k in new:
        print(f"{' '.join(found[k][:3])}: {line_of(k)}", file=sys.stderr)
    for place in blind:
        print(
            f"{place}: tr() gets a variable (or a raw string) here, so its texts can't be checked."
            " Name in l10n.py's RUST_LATER how this file writes them, or write a plain string.",
            file=sys.stderr,
        )
    if new:
        print(
            f"text_ids: {len(new)} text(s) in neither desktop/i18n/ids.json nor untranslated.txt, so English in every"
            " app language. Teams has it: a row with its string id in ids.json (l10n.py find <strings.json> <text>)."
            " Teams doesn't: a line in untranslated.txt, the text and its place as above.",
            file=sys.stderr,
        )
    if new or blind:
        return 1
    print(f"text_ids: {len(found)} texts, none newly in neither list ({len(set(baseline)) - len(gone)} known)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
