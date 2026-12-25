#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# The mute copies' transfer drill b again (calls agent, 2026-12-25): the hand-over's rule now in a test
# of its own. Base green (3 times), then b: transfer_mute takes the old call's only -> red at
# a_transfer_keeps_either_calls_mute 'an unmuted old call unmuted it'.
set -u
fail=0; BE=desktop/src/backend.rs
T="a_transfer_keeps_either_calls_mute a_transfer_muted_on_the_way_stays_muted_when_the_old_call_is_gone a_transfer_with_no_call_left_hands_over_nothing"
echo "COMMIT $(cat .commit 2>/dev/null) ARCH $(uname -m)"; mkdir -p .tm
for k in 1 2 3; do
  QT_QPA_PLATFORM=offscreen timeout 1800 cargo test --locked -j 6 -p ost-desktop --features test-harness --bins -- $T > .tm/desk-$k.log 2>&1; rc=$?
  echo "DESK $k exit=$rc $(grep -E '^test result' .tm/desk-$k.log | tail -n 1)"; [ "$rc" = 0 ] || { fail=1; grep -E 'panicked' -A3 .tm/desk-$k.log | head -8; }
done
grep -hE '^test .* ok$' .tm/desk-1.log | sed 's/^/RAN /'
cp $BE .tm/backend.rs.orig
python3 - $BE <<'PY'
import sys; p = sys.argv[1]; s = open(p).read()
a = "fn transfer_mute(old: bool, new: bool) -> bool {\n    old || new\n}"
assert s.count(a) == 1
open(p, "w").write(s.replace(a, "fn transfer_mute(old: bool, new: bool) -> bool {\n    let _ = new;\n    old // DRILL b\n}"))
PY
QT_QPA_PLATFORM=offscreen timeout 1800 cargo test --locked -j 6 -p ost-desktop --features test-harness --bins -- $T > .tm/drill-b.log 2>&1
cp .tm/backend.rs.orig $BE && echo SOURCE-RESTORED
grep -E '^test .* FAILED' .tm/drill-b.log | sed 's/^/DRILL-b /'
grep -A3 'panicked at' .tm/drill-b.log | grep -v '^--' | sed 's/^/DRILL-b   /'
grep -qE '^test .*a_transfer_keeps_either_calls_mute .* FAILED' .tm/drill-b.log && grep -qF 'an unmuted old call unmuted it' .tm/drill-b.log && echo "DRILL-RED b" || { echo "DRILL-NOT-AS-WANTED b"; fail=1; }
echo "ALLDONE fail=$fail"; exit $fail
