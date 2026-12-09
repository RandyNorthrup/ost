#!/bin/sh
# Developer Certificate of Origin check (CONTRIBUTING.md, "Developer
# Certificate of Origin"): every commit a pull request adds must carry a
# "Signed-off-by:" line with its author's name and email, as `git commit -s`
# writes it.
#
# Commits made before this check reached main are exempt: the cutoff is the
# committer date of the main commit that added this script, so no old
# history needs rewriting. (In the pull request that adds the script, every
# commit is checked.) Merge commits are skipped.
#
# Usage: check-dco.sh <base> <head>   (e.g. HEAD^1 HEAD^2 of a PR's merge ref)
set -eu
base=$1
head=$2
self=tools/ci/check-dco.sh

since=$(git log --diff-filter=A --format=%ct "$base" -- "$self" | tail -n 1)
since=${since:-0}

bad=0
checked=0
for c in $(git rev-list --no-merges --reverse "$base..$head"); do
  [ "$(git log -1 --format=%ct "$c")" -ge "$since" ] || continue
  checked=$((checked + 1))
  author=$(git log -1 --format='%an <%ae>' "$c")
  # One trailer value per line; compared case-insensitively, as the DCO app does.
  if git log -1 --format='%(trailers:key=Signed-off-by,valueonly)' "$c" | grep -Fqxi -- "$author"; then
    found=yes
  else
    found=no
  fi
  if [ "$found" = no ]; then
    bad=$((bad + 1))
    echo "::error::commit $(git log -1 --format='%h %s' "$c") has no 'Signed-off-by: $author' line"
  fi
done

if [ "$bad" -gt 0 ]; then
  cat >&2 <<EOF

$bad of $checked commits lack a Developer Certificate of Origin sign-off.
Signing off states that you wrote the change, or have the right to submit
it under the project's licence (https://developercertificate.org/).

Fix: add the sign-off to every commit on your branch and force-push it:

    git rebase --signoff origin/main
    git push --force-with-lease

From then on, commit with: git commit -s
EOF
  exit 1
fi
echo "DCO: all $checked checked commits are signed off by their authors."
