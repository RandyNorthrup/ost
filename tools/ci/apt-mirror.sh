#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# CI's Ubuntu containers fetch their packages from Azure's Ubuntu mirror
# (azure.archive.ubuntu.com, the one GitHub's own Ubuntu runners use, in the
# runners' region) instead of archive.ubuntu.com and security.ubuntu.com,
# which on 2026-12-15 served at 145-689 kB/s and ran Lint past its 30-minute
# limit in apt alone. The mirror carries the same signed archive (every
# pocket, -security included): apt checks every package against Ubuntu's
# keys as before, so only where the bytes come from changes.
#
#   sh tools/ci/apt-mirror.sh      (as root, before a container job's apt)
#
# It rewrites the image's apt sources, runs `apt-get update` against the
# mirror, and says which mirror serves the job (in the log and the job
# summary). If the mirror doesn't answer, it puts the sources back and the
# job uses archive.ubuntu.com as before. Outside GitHub Actions, outside a
# container (the hosted runners already use the mirror) or on a system
# without apt, it changes nothing. OST_APT_MIRROR picks another mirror.
set -eu
say() { echo "apt-mirror: $*"; [ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "apt mirror: $*" >> "$GITHUB_STEP_SUMMARY"; }
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "apt-mirror: not on GitHub Actions; apt's sources unchanged"; exit 0; }
if [ ! -d /etc/apt ] || ! command -v apt-get > /dev/null; then echo "apt-mirror: no apt here; nothing to do"; exit 0; fi
[ "$(id -u)" = 0 ] || { echo "apt-mirror: not root (a hosted runner, already on Azure's mirror); sources unchanged"; exit 0; }
mirror=${OST_APT_MIRROR:-http://azure.archive.ubuntu.com/ubuntu}
files=""
for f in /etc/apt/sources.list /etc/apt/sources.list.d/*.sources /etc/apt/sources.list.d/*.list; do
  [ -f "$f" ] && grep -qE 'https?://(archive|security)\.ubuntu\.com/ubuntu' "$f" && files="$files $f"
done
if [ -z "$files" ]; then
  say "this image's sources don't name archive.ubuntu.com; left as they are"
  exit 0
fi
# (The originals are kept outside /etc/apt: apt warns about any other file
# in sources.list.d.)
keep=$(mktemp -d)
n=0
for f in $files; do
  n=$((n + 1))
  cp "$f" "$keep/$n"
  sed -i -E "s#https?://(archive|security)\\.ubuntu\\.com/ubuntu/?#$mirror#g" "$f"
done
log=$(mktemp)
if timeout 300 apt-get -o Acquire::Retries=2 -o Acquire::http::Timeout=30 update -q > "$log" 2>&1 \
   && ! grep -qE '^(Err:|E:|W: Failed to fetch)' "$log"; then
  say "packages from $mirror ($(grep -c '^Get:' "$log" || true) indexes fetched)"
else
  n=0
  for f in $files; do n=$((n + 1)); cp "$keep/$n" "$f"; done
  echo "::warning::apt-mirror: $mirror didn't serve this job's indexes; using archive.ubuntu.com"
  sed -n '/^\(Err:\|E:\|W: Failed\)/p' "$log" | head -n 5
  say "packages from archive.ubuntu.com (the mirror failed)"
fi
rm -rf "$log" "$keep"
