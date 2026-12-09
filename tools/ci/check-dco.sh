#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Developer Certificate of Origin check (CONTRIBUTING.md, "Developer
# Certificate of Origin"): every commit a pull request adds must carry a
# "Signed-off-by:" line with its author's name and email, as `git commit -s`
# writes it.
#
# Only the pull request's own commits are checked (base..head): main's
# history from before this check is never looked at, so nothing on main
# needs rewriting. Merge commits are skipped. A GitHub App's bot account
# (a name ending in "[bot]", such as Dependabot) signs off under its name
# with a different address than its commits carry, so for those the name
# must match.
#
# Usage: check-dco.sh <base> <head>   (e.g. HEAD^1 HEAD^2 of a PR's merge ref)
set -eu
base=$1
head=$2

bad=0
checked=0
# Assigned first, so a bad range fails here instead of checking nothing.
commits=$(git rev-list --no-merges --reverse "$base..$head")
for c in $commits; do
  checked=$((checked + 1))
  name=$(git log -1 --format='%an' "$c")
  author=$(git log -1 --format='%an <%ae>' "$c")
  signoffs=$(git log -1 --format='%(trailers:key=Signed-off-by,valueonly)' "$c")
  found=no
  # Compared case-insensitively, as the DCO app does.
  if printf '%s\n' "$signoffs" | grep -Fqxi -- "$author"; then
    found=yes
  else
    case $name in
      *'[bot]') printf '%s\n' "$signoffs" | grep -Fqi -- "$name <" && found=yes ;;
    esac
  fi
  if [ "$found" = no ]; then
    bad=$((bad + 1))
    echo "::error::commit $(git log -1 --format='%h %s' "$c") has no 'Signed-off-by: $author' line"
  fi
done

if [ "$bad" -gt 0 ]; then
  cat >&2 <<MSG

$bad of $checked commits lack a Developer Certificate of Origin sign-off.
Signing off states that you wrote the change, or have the right to submit
it under the project's licence (https://developercertificate.org/).

Fix: add the sign-off to every commit on your branch and force-push it:

    git rebase --signoff origin/main
    git push --force-with-lease

From then on, commit with: git commit -s
MSG
  exit 1
fi
echo "DCO: all $checked commits are signed off by their authors."
