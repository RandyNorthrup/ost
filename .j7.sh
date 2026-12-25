#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# TASK-1131 mute copies on main, 4c56fd822 (calls agent, 2026-12-25, J7): desktop clippy, all of the desktop's
# tests (--bins), the takeover test x3, then drills T1, T2, BT1, BT2 (.drill1131.py), each red at
# a_call_taking_over_starts_with_the_old_calls_mic_shut and its own message.
set -u; fail=0; mkdir -p .tm
B=desktop/src/backend.rs; C=desktop/src/backend_calling.rs
for f in $B $C; do cp "$f" ".tm/$(basename "$f").orig"; done
restore() { for f in $B $C; do cp ".tm/$(basename "$f").orig" "$f"; done; }
desk() { QT_QPA_PLATFORM=offscreen timeout 1800 cargo test --locked -j 6 -p ost-desktop --features test-harness --bins -- "$2" > "$1" 2>&1; }
echo "COMMIT $(cat .commit) ARCH $(uname -m)"
timeout 3600 cargo clippy --locked -j 6 -p ost-desktop --all-targets --features test-harness -- -D warnings > .tm/dclippy.log 2>&1; rc=$?
echo "DESKTOP-CLIPPY=$rc"; [ "$rc" = 0 ] || { fail=1; grep -A8 -E "^(warning|error)" .tm/dclippy.log | head -40; }
QT_QPA_PLATFORM=offscreen timeout 3600 cargo test --locked -j 6 --no-fail-fast -p ost-desktop --features test-harness --bins > .tm/desktop.log 2>&1; rc=$?
echo "DESKTOP=$rc $(grep -E '^test result' .tm/desktop.log | tr '\n' ' ')"; [ "$rc" = 0 ] || { fail=1; grep -E "^test .* FAILED" .tm/desktop.log | head; }
T=a_call_taking_over_starts_with_the_old_calls_mic_shut
for k in 1 2 3; do desk ".tm/base-$k.log" "$T"; rc=$?; echo "BASE $k exit=$rc $(grep -E '^test result' ".tm/base-$k.log" | tail -n 1)"; [ "$rc" = 0 ] || fail=1; done
check() { local failed msg; failed=$(grep -E '^test .* FAILED' "$2" | sed -E 's/^test (.*) \.\.\. FAILED/\1/' | tr '\n' ' ')
  msg=$(grep -A4 'panicked at' "$2" | grep -vE '^--' | head -5 | tr '\n' ' ')
  if [ -z "$failed" ]; then echo "DRILL-GREEN $1 $(grep -E '^test result|^error' "$2" | head -2 | tr '\n' ' ')"; fail=1
  elif printf '%s' "$failed" | grep -qF "$3" && printf '%s' "$msg" | grep -qF "$4"; then echo "DRILL-RED $1 at $3 '$4': $msg"
  else echo "DRILL-RED-ELSEWHERE $1 (want $3 '$4'): failed: $failed| $msg"; fail=1; fi; }
for d in "T1|take_transfer keeps a mute clicked while the new call was placed" "T2|the hand-over keeps a mute clicked while the new call was placed" \
         "BT1|take_transfer keeps a mute clicked while the new call was placed" "BT2|the hand-over keeps a mute clicked while the new call was placed"; do
  n=${d%%|*}; m=${d#*|}
  if python3 .drill1131.py . "$n"; then desk ".tm/drill-$n.log" "$T"; restore; check "$n" ".tm/drill-$n.log" "$T" "$m"
  else echo "DRILL-SETUP-FAILED $n"; fail=1; restore; fi
done
cmp -s $C .tm/backend_calling.rs.orig && cmp -s $B .tm/backend.rs.orig && echo SOURCE-RESTORED
echo "ALLDONE fail=$fail"; exit $fail
