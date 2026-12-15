#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Fetch the packages an `apt-get install` (or `satisfy`) is about to
# download, eight at a time, into apt's cache, so one file the mirror serves
# slowly no longer holds up all the others:
#
#   sh tools/ci/apt-prefetch.sh install -y -q --no-install-recommends <packages>
#   apt-get install -y -q --no-install-recommends <packages>
#
# (the same apt-get arguments, as root, after apt-mirror.sh and
# `apt-get update`). apt downloads one file at a time from a host. On
# 2026-12-15 Azure's mirror served runs of 50-80 files at 50-100 kB/s to
# some jobs while other jobs got the same files at 25 MB/s, and Lint spent
# 24 of its 30 minutes in apt (#659, #650; Build and test, Clippy and the
# package job lost up to 58 minutes the same way).
#
# Each file gets its own download with a time limit (15 s plus 1 s per MB);
# a file over it is fetched again from archive.ubuntu.com (60 s plus 1 s per
# 200 kB). apt-helper download-file (apt's own downloader) checks every file
# against its SHA-256 from apt's signed indexes and refuses one that doesn't
# match; only then does it go into /var/cache/apt/archives, where apt-get
# takes it instead of downloading it. (apt-get trusts a cached file of the
# right size without checking its hash, so that check is the one that
# counts.) Whatever isn't fetched here, apt-get fetches itself as before, so
# a failure costs time, never correctness: this always exits 0. Outside
# GitHub Actions, as a user other than root, or without apt it does nothing.
set -u
if [ "${1:-}" = --one ]; then
  # One file (xargs runs these in parallel): <uri> <file name> <size> <hash>
  uri=$2 name=$3 size=$4 hash=$5
  tmp=$OST_PREFETCH_TMP/$name
  alt=$(printf %s "$uri" | sed -E 's#^https?://[^/]+/ubuntu/#http://archive.ubuntu.com/ubuntu/#')
  # (Where there's no other source to try, as on archive.ubuntu.com itself
  # or Debian's mirror, the one try gets the long limit.)
  limit=$((15 + size / 1000000))
  [ "$alt" != "$uri" ] || limit=$((60 + size / 200000))
  if timeout "$limit" "$OST_PREFETCH_HELPER" download-file "$uri" "$tmp" "$hash" > /dev/null 2>&1; then
    mv -f "$tmp" "/var/cache/apt/archives/$name" && echo "ok $size"
    exit 0
  fi
  rm -f "$tmp"
  if [ "$alt" != "$uri" ] &&
     timeout $((60 + size / 200000)) "$OST_PREFETCH_HELPER" download-file "$alt" "$tmp" "$hash" > /dev/null 2>&1; then
    mv -f "$tmp" "/var/cache/apt/archives/$name" && echo "slow $size $name"
    exit 0
  fi
  rm -f "$tmp"
  echo "missed $size $name"
  exit 0
fi

say() { echo "apt-prefetch: $*"; [ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "apt prefetch: $*" >> "$GITHUB_STEP_SUMMARY"; }
[ "${GITHUB_ACTIONS:-}" = true ] || exit 0
[ "$(id -u)" = 0 ] || exit 0
helper=/usr/lib/apt/apt-helper
command -v apt-get > /dev/null && [ -x "$helper" ] || exit 0

list=$(mktemp)
# --print-uris lists what the command would download, one
# 'uri' name size hash per line, without installing anything. It prints the
# MD5 sum unless told otherwise: ask for the SHA-256 from the signed index,
# as apt-get trusts a cached file of the right size without checking it
# again (a corrupted one only fails later, in dpkg).
apt-get --print-uris -qq -o Acquire::ForceHash=SHA256 "$@" 2> /dev/null |
  sed -n "s/^'\([^' ]*\)' \([^ /]*\) \([0-9][0-9]*\) \(SHA256:[0-9a-f]\{64\}\)$/\1 \2 \3 \4/p" > "$list"
n=$(wc -l < "$list")
if [ "$n" = 0 ]; then rm -f "$list"; exit 0; fi
OST_PREFETCH_TMP=$(mktemp -d -p /var/cache/apt/archives/partial)
# apt-helper downloads as _apt, as apt does.
chown _apt "$OST_PREFETCH_TMP" 2> /dev/null || true
OST_PREFETCH_HELPER=$helper
export OST_PREFETCH_TMP OST_PREFETCH_HELPER
out=$(mktemp)
start=$(date +%s)
xargs -P 8 -n 4 sh "$0" --one < "$list" > "$out" 2> /dev/null || true
took=$(($(date +%s) - start))
mb() { awk '{ s += $2 } END { printf "%.0f", s / 1e6 }'; }
got=$(grep -cE '^(ok|slow) ' "$out" || true)
slow=$(grep -c '^slow ' "$out" || true)
missed=$(grep -c '^missed ' "$out" || true)
say "$got of $n files ($(grep -E '^(ok|slow) ' "$out" | mb) MB) in ${took}s; $slow over their time limit, fetched from archive.ubuntu.com; $missed left to apt-get"
grep -E '^(slow|missed) ' "$out" | head -n 20 | sed 's/^/apt-prefetch:   /'
rm -rf "$OST_PREFETCH_TMP" "$list" "$out"
exit 0
