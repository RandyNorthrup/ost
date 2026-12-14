#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# receive_latency's sender: as another test account, send "OST perf ping
# <epoch ms>" into a chat every few seconds; the receiving client times
# when each one appears (PerfTest.qml's receive step, or teams_cdp.mjs).
#
#   tools/perf/ping.sh <teams-cli> <chat id> [count 6] [every seconds 15]
#
# Run it with the sender's profile, on the receiver's machine (or correct
# for the clock offset), e.g.:
#   OST_PROFILE=test2 tools/perf/ping.sh target/debug/teams-cli '19:…@thread.v2'
# Delete the pings afterwards (they're the sender's): OST as the sender,
# --delete-test-messages=<the ids the receive step logs>.
set -eu
cli=$1; chat=$2; n=${3:-6}; every=${4:-15}
i=0
while [ "$i" -lt "$n" ]; do
  sleep "$every"
  # (Epoch ms as in ci_guard.sh: not %3N, which uutils' date gets wrong.)
  now=$(date +%s%N); now=${now%??????}
  "$cli" send --to "$chat" "OST perf ping $now" >/dev/null
  echo "sent $now"
  i=$((i + 1))
done
