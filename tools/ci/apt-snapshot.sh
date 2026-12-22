#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Pins apt to one past state of the Ubuntu archive (snapshot.ubuntu.com), so
# every later `apt-get update` and `apt-get install` on this system gets the
# packages as they were at that time (TASK-0948). The Reproducible build
# workflow runs it in both of its builds with the same time: otherwise an
# Ubuntu update that lands between the two builds' installs makes them bundle
# different packages (#843: krb5 1.22.1-2ubuntu4.3 in one, 4.4 in the other),
# and the comparison measures apt's timing instead of OST's build.
#
#   sh tools/ci/apt-snapshot.sh 20261221T000000Z     (as root)
#
# The snapshot service is HTTPS only, and Ubuntu's container image has no CA
# certificates, so it installs ca-certificates first, from the archive as it
# is now (it's only used to check the snapshot server; nothing is built with
# it). Then `apt-get update --snapshot` and APT::Snapshot for the rest. apt
# only warns when it can't fetch a snapshot index, and then goes on with the
# live archive, which would undo the pin without saying so: this fails
# instead on any fetch warning or error.
set -eu
ts=${1:-}
case "$ts" in
  [0-9][0-9][0-9][0-9][0-1][0-9][0-3][0-9]T[0-2][0-9][0-5][0-9][0-5][0-9]Z) ;;
  *) echo "apt-snapshot: '$ts' isn't a snapshot time (YYYYMMDDTHHMMSSZ, UTC)" >&2; exit 2 ;;
esac
[ "$(id -u)" = 0 ] || { echo "apt-snapshot: run it as root" >&2; exit 2; }
log=$(mktemp)
if ! dpkg-query -W -f '${Status}' ca-certificates 2>/dev/null | grep -q 'ok installed'; then
  apt-get -o Acquire::Retries=3 update -q > "$log" 2>&1 || { cat "$log"; exit 1; }
  DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends ca-certificates > "$log" 2>&1 || { cat "$log"; exit 1; }
fi
echo "APT::Snapshot \"$ts\";" > /etc/apt/apt.conf.d/50snapshot
if ! apt-get -o Acquire::Retries=3 update -q > "$log" 2>&1 || grep -qE '^(Err:|E:|W:)' "$log"; then
  grep -E '^(Err:|E:|W:)' "$log" | head -n 10
  rm -f /etc/apt/apt.conf.d/50snapshot "$log"
  echo "::error::apt-snapshot: snapshot.ubuntu.com didn't serve the archive at $ts; not falling back to the live archive"
  exit 1
fi
n=$(grep -c "^Get:.*snapshot\.ubuntu\.com/ubuntu/$ts" "$log" || true)
rm -f "$log"
[ "$n" -gt 0 ] || { rm -f /etc/apt/apt.conf.d/50snapshot; echo "::error::apt-snapshot: apt fetched nothing from snapshot.ubuntu.com"; exit 1; }
echo "apt-snapshot: Ubuntu packages as of $ts (snapshot.ubuntu.com, $n indexes)"
[ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "Ubuntu packages: the archive as of $ts (snapshot.ubuntu.com)" >> "$GITHUB_STEP_SUMMARY"
