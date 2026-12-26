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
#   sh tools/ci/apt-snapshot.sh 20261221T000000Z /ca.crt     (as root)
#
# The snapshot service is HTTPS only, and Ubuntu's container image has no CA
# certificates. Installing ca-certificates would come from today's archive
# and bring today's openssl and libssl with it, which apt then keeps: the
# same race as #843, for a library the AppImage bundles. So nothing is
# installed: apt checks the server with a CA bundle from outside, the
# second argument or $APT_CA (in CI the runner's own, mounted read-only;
# docs/security/reproducible-builds.md's recipe does the same).
#
# apt only warns when it can't fetch a snapshot index, and then goes on with
# the live archive, which would undo the pin without saying so: this fails
# instead on any fetch warning or error (--error-on=any, and the log read).
# Last, no installed package may be newer than the snapshot's version of it
# (an image built after the snapshot time): it names any and fails.
set -eu
ts=${1:-}
ca=${2:-${APT_CA:-}}
case "$ts" in
  [0-9][0-9][0-9][0-9][0-1][0-9][0-3][0-9]T[0-2][0-9][0-5][0-9][0-5][0-9]Z) ;;
  *) echo "apt-snapshot: '$ts' isn't a snapshot time (YYYYMMDDTHHMMSSZ, UTC)" >&2; exit 2 ;;
esac
[ -n "$ca" ] && [ -r "$ca" ] || { echo "::error::apt-snapshot: no CA bundle to check snapshot.ubuntu.com with (second argument or APT_CA; got '$ca'); nothing is installed for it" >&2; exit 2; }
[ "$(id -u)" = 0 ] || { echo "apt-snapshot: run it as root" >&2; exit 2; }
undo() { rm -f /etc/apt/apt.conf.d/50snapshot /etc/apt/apt.conf.d/50snapshot-ca; }
printf 'Acquire::https::CaInfo "%s";\n' "$ca" > /etc/apt/apt.conf.d/50snapshot-ca
echo "APT::Snapshot \"$ts\";" > /etc/apt/apt.conf.d/50snapshot
log=$(mktemp)
if ! apt-get -o Acquire::Retries=3 update -q --error-on=any > "$log" 2>&1 || grep -qE '^(Err:|E:|W:)' "$log"; then
  grep -E '^(Err:|E:|W:)' "$log" | head -n 10
  rm -f "$log"; undo
  echo "::error::apt-snapshot: snapshot.ubuntu.com didn't serve the archive at $ts; not falling back to the live archive"
  exit 1
fi
n=$(grep -c "^Get:.*snapshot\.ubuntu\.com/ubuntu/$ts" "$log" || true)
rm -f "$log"
[ "$n" -gt 0 ] || { undo; echo "::error::apt-snapshot: apt fetched nothing from snapshot.ubuntu.com"; exit 1; }
# Installed packages newer than any version the snapshot has of them
# (apt-cache madison lists the archive's versions only; apt's candidate
# would be the installed one itself).
installed=$(dpkg-query -W -f '${binary:Package} ${Version}\n')
archive=$(echo "$installed" | sed 's/[: ].*//' | sort -u | xargs apt-cache madison 2>/dev/null |
  awk -F'|' '{ gsub(/ /, "", $1); gsub(/ /, "", $2); print $1, $2 }')
newer=$(echo "$installed" | while read -r p v; do
  best=""
  for c in $(echo "$archive" | awk -v n="${p%%:*}" '$1 == n { print $2 }'); do
    if [ -z "$best" ] || dpkg --compare-versions "$c" gt "$best"; then best=$c; fi
  done
  if [ -n "$best" ] && dpkg --compare-versions "$v" gt "$best"; then echo "$p $v (snapshot: $best)"; fi
done)
if [ -n "$newer" ]; then
  echo "$newer" | head -n 20
  undo
  echo "::error::apt-snapshot: $(echo "$newer" | wc -l) installed package(s) are newer than the archive at $ts (above); the image is newer than the snapshot"
  exit 1
fi
echo "apt-snapshot: Ubuntu packages as of $ts (snapshot.ubuntu.com, $n indexes); no installed package newer"
[ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "Ubuntu packages: the archive as of $ts (snapshot.ubuntu.com)" >> "$GITHUB_STEP_SUMMARY"
