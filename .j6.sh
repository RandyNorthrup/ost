#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# TASK-1155 on main, 97b6abd5e (calls agent, 2026-12-25, J6): desktop clippy, all of the desktop's tests
# (--bins), meeting_mute_turn_tests x3, then drills K1-K5 and BDK (.drill1155.py), each red at its own
# test, an_unmute_asked_in_one_call_never_opens_another, and message.
set -u; fail=0; mkdir -p .tm
B=desktop/src/backend.rs; C=desktop/src/backend_calling.rs; W=desktop/src/call_waiting.rs
for f in $B $C $W; do cp "$f" ".tm/$(basename "$f").orig"; done
restore() { for f in $B $C $W; do cp ".tm/$(basename "$f").orig" "$f"; done; }
desk() { QT_QPA_PLATFORM=offscreen timeout 1800 cargo test --locked -j 6 -p ost-desktop --features test-harness --bins -- "$2" > "$1" 2>&1; }
echo "COMMIT $(cat .commit) ARCH $(uname -m)"
timeout 3600 cargo clippy --locked -j 6 -p ost-desktop --all-targets --features test-harness -- -D warnings > .tm/dclippy.log 2>&1; rc=$?
echo "DESKTOP-CLIPPY=$rc"; [ "$rc" = 0 ] || { fail=1; grep -A8 -E "^(warning|error)" .tm/dclippy.log | head -40; }
QT_QPA_PLATFORM=offscreen timeout 3600 cargo test --locked -j 6 --no-fail-fast -p ost-desktop --features test-harness --bins > .tm/desktop.log 2>&1; rc=$?
echo "DESKTOP=$rc $(grep -E '^test result' .tm/desktop.log | tr '\n' ' ')"; [ "$rc" = 0 ] || { fail=1; grep -E "^test .* FAILED" .tm/desktop.log | head; }
for k in 1 2 3; do desk ".tm/base-$k.log" meeting_mute_turn_tests; rc=$?
  echo "BASE $k exit=$rc $(grep -E '^test result' ".tm/base-$k.log" | tail -n 1)"; [ "$rc" = 0 ] || fail=1; done
grep -E '^test .* ok$' .tm/base-1.log | sed 's/^/RAN /'
check() { local failed msg; failed=$(grep -E '^test .* FAILED' "$2" | sed -E 's/^test (.*) \.\.\. FAILED/\1/' | tr '\n' ' ')
  msg=$(grep -A4 'panicked at' "$2" | grep -vE '^--' | head -5 | tr '\n' ' ')
  if [ -z "$failed" ]; then echo "DRILL-GREEN $1 $(grep -E '^test result|^error' "$2" | head -2 | tr '\n' ' ')"; fail=1
  elif printf '%s' "$failed" | grep -qF "$3" && printf '%s' "$msg" | grep -qF "$4"; then echo "DRILL-RED $1 at $3 '$4': $msg"
  else echo "DRILL-RED-ELSEWHERE $1 (want $3 '$4'): failed: $failed| $msg"; fail=1; fi; }
T=an_unmute_asked_in_one_call_never_opens_another
for d in "K1|the next meeting" "K2|the call asked on" "K3|the meeting's unmute acts only on the call it was read on" \
         "K4|the call's end drops it" "K5|accepting a waiting call drops it" "BDK|the meeting's unmute acts only on the call it was read on"; do
  n=${d%%|*}; m=${d#*|}
  if python3 .drill1155.py . "$n"; then desk ".tm/drill-$n.log" "$T"; restore; check "$n" ".tm/drill-$n.log" "$T" "$m"
  else echo "DRILL-SETUP-FAILED $n"; fail=1; restore; fi
done
cmp -s $C .tm/backend_calling.rs.orig && cmp -s $B .tm/backend.rs.orig && cmp -s $W .tm/call_waiting.rs.orig && echo SOURCE-RESTORED
echo "ALLDONE fail=$fail"; exit $fail
