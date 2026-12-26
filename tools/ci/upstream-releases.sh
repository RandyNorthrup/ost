#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Whether a newer release of what OST's packages take from upstream is out
# (advisories.yml runs it every day; a failure notifies the maintainers):
#
#   sh tools/ci/upstream-releases.sh
#
#   - the Flatpak: a newer Flathub io.qt.qtwebengine.BaseApp branch than
#     the manifest's base-version (6.12 when it uses 6.11): move the
#     manifest to it and the matching KDE runtime (its QtWebEngine has
#     newer Chromium security fixes); or a commit on the manifest's branch
#     after OST's latest release (a fix Flathub ported into the branch):
#     release the Flatpak again once Flathub has built it;
#   - the AppImage's Qt (desktop/packaging/fetch-qt.sh): a newer Qt patch
#     release of its branch, or a newer QtWebEngine release;
#   - the AppImage's FFmpeg (desktop/packaging/build-ffmpeg.sh): a newer
#     point release of its branch, or a newer branch.
# Each is a security update for the packages: bump it, refresh the VEX
# (docs/security/vex/README.md), and release.
#
# Reads only public pages (download.qt.io, ffmpeg.org, GitHub's API for
# Flathub's repository; GH_TOKEN, when set, lifts GitHub's rate limit).
set -eu
SRC=$(cd "$(dirname "$0")/../.." && pwd)
P=$SRC/desktop/packaging
fail=0
# vgt <a> <b>: whether dotted version a is newer than b.
vgt() { [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n 1)" = "$1" ]; }
# get <curl arguments>: the body on stdout. curl writes it to a file first,
# because a retry can't take back what a failed try already wrote to a pipe.
get() {
  get_f=$(mktemp) && curl -fsSL --retry 5 --retry-all-errors --connect-timeout 30 -o "$get_f" "$@" && cat "$get_f"
  get_rc=$?
  rm -f "$get_f"
  return "$get_rc"
}
# listing <what> <url> <sed expression>: the versions a release listing
# links to, sorted; an unreadable or unparsable listing fails the check
# (an unavailable security-update check must not look like "up to date").
listing() {
  what=$1; url=$2; expr=$3
  if ! page=$(get "$url"); then
    echo "::error::couldn't read $what's release listing ($url)" >&2; return 1
  fi
  out=$(printf '%s\n' "$page" | sed -n "$expr" | sort -uV)
  if [ -z "$out" ]; then
    echo "::error::no versions found in $what's release listing ($url): its format changed?" >&2; return 1
  fi
  printf '%s\n' "$out"
}

# Flathub's QtWebEngine BaseApp.
base=$(sed -n "s/^base-version: '\(.*\)'/\1/p" "$P/flatpak/io.github.RandyNorthrup.ost.yml")
auth=""
[ -n "${GH_TOKEN:-}" ] && auth="Authorization: Bearer $GH_TOKEN"
branches=$(get ${auth:+-H "$auth"} 'https://api.github.com/repos/flathub/io.qt.qtwebengine.BaseApp/branches?per_page=100' \
  | sed -n 's/.*"name": *"branch\/\(6\.[0-9]*\)".*/\1/p' | sort -V)
[ -n "$branches" ] || { echo "::error::no branches read from Flathub's io.qt.qtwebengine.BaseApp"; exit 1; }
newest=$(echo "$branches" | tail -n 1)
if vgt "$newest" "$base"; then
  echo "::error::Flathub has io.qt.qtwebengine.BaseApp $newest; the Flatpak uses $base. Move desktop/packaging/flatpak/io.github.RandyNorthrup.ost.yml (runtime-version and base-version) and release.yml's flatpak image (kde-$newest) to $newest."
  fail=1
else
  echo "Flatpak: BaseApp $base is Flathub's newest"
fi
# A newer build of the same branch: Flathub ports fixes into it without a
# new QtWebEngine version (CVE-2026-125350's libxslt patch on branch/6.11),
# and only a Flatpak built after that build carries them. So a commit on the
# branch less than 12 hours (Flathub's time to build and publish it) before
# OST's latest release was started, or after, is a Flatpak to release again.
# "Started" is when release.yml's run for its tag began (the older of its
# created_at and run_started_at, which a re-run moves): the flatpak job builds
# right after it, while the publishing comes 1.5 hours or more later (a draft
# can wait longer), so a BaseApp build that came out in between is caught too.
# Without such a run, the older of the release's created_at (its commit's or
# tag's date) and published_at, said so. (release.yml's flatpak job prints the
# build each release used.)
json() { python3 -I -c "import json, sys; d = json.load(sys.stdin); print($1)"; }
if ! head_json=$(get ${auth:+-H "$auth"} "https://api.github.com/repos/flathub/io.qt.qtwebengine.BaseApp/commits/branch/$base") ||
   ! rel_json=$(get ${auth:+-H "$auth"} "https://api.github.com/repos/${OST_REPOSITORY:-RandyNorthrup/ost}/releases/latest"); then
  echo "::error::couldn't read BaseApp branch/$base's newest commit or OST's latest release"; exit 1
fi
b_sha=$(printf %s "$head_json" | json 'd["sha"][:12]')
b_when=$(printf %s "$head_json" | json 'd["commit"]["committer"]["date"]')
b_subj=$(printf %s "$head_json" | json 'd["commit"]["message"].splitlines()[0]')
r_tag=$(printf %s "$rel_json" | json 'd["tag_name"]')
repo=${OST_REPOSITORY:-RandyNorthrup/ost}
r_when=""
if runs_json=$(get ${auth:+-H "$auth"} "https://api.github.com/repos/$repo/actions/workflows/release.yml/runs?event=push&branch=$r_tag&per_page=100"); then
  r_when=$(printf %s "$runs_json" | json 'min([t for r in d.get("workflow_runs", []) for t in (r.get("created_at"), r.get("run_started_at")) if t] or [""])')
fi
if [ -z "$r_when" ]; then
  r_when=$(printf %s "$rel_json" | json 'min(t for t in (d.get("created_at"), d.get("published_at")) if t)')
  echo "Flatpak: no release.yml run found for $r_tag; its start is taken as $r_when, the older of the release's created_at and published_at"
fi
if [ $(($(date -d "$r_when" +%s) - $(date -d "$b_when" +%s))) -lt 43200 ]; then
  echo "::error::Flathub's io.qt.qtwebengine.BaseApp branch/$base has $b_sha ($b_when, \"$b_subj\"), less than 12 hours before OST $r_tag was started ($r_when) or after it: once Flathub has published its build, release the Flatpak again so it carries the change (a fix it ports into the branch keeps QtWebEngine's version)."
  fail=1
else
  echo "Flatpak: OST $r_tag (started $r_when) came after BaseApp branch/$base's newest commit, $b_sha ($b_when)"
fi

# Qt and QtWebEngine.
qt=$(sh "$P/fetch-qt.sh" --version)
we=$(sh "$P/fetch-qt.sh" --webengine-version)
branch=${qt%.*}
latest=$(listing Qt "https://download.qt.io/official_releases/qt/$branch/" 's/.*href="\([0-9][0-9.]*\)\/".*/\1/p') || exit 1
latest=$(echo "$latest" | tail -n 1)
if vgt "$latest" "$qt"; then
  echo "::error::Qt $latest is out; the AppImage bundles $qt (desktop/packaging/fetch-qt.sh)."
  fail=1
else
  echo "Qt: $qt is the newest $branch release"
fi
newer_branch=$(listing "Qt's branches" "https://download.qt.io/official_releases/qt/" 's/.*href="\(6\.[0-9]*\)\/".*/\1/p') || exit 1
newer_branch=$(echo "$newer_branch" | tail -n 1)
if vgt "$newer_branch" "$branch"; then
  echo "::warning::Qt $newer_branch is out; the AppImage bundles $qt."
fi
we_latest=$(listing "QtWebEngine's branches" "https://download.qt.io/official_releases/qtwebengine/" 's/.*href="\(6\.[0-9]*\)\/".*/\1/p') || exit 1
we_latest=$(echo "$we_latest" | tail -n 1)
we_rel=$(listing QtWebEngine "https://download.qt.io/official_releases/qtwebengine/$we_latest/" 's/.*href="\([0-9][0-9.]*\)\/".*/\1/p') || exit 1
we_rel=$(echo "$we_rel" | tail -n 1)
if vgt "$we_rel" "$we"; then
  echo "::error::QtWebEngine $we_rel is out; the AppImage bundles $we (desktop/packaging/fetch-qt.sh). Its Chromium security level: wiki.qt.io/QtWebEngine/ChromiumVersions."
  fail=1
else
  echo "QtWebEngine: $we is the newest release"
fi

# FFmpeg.
ff=$(sh "$P/build-ffmpeg.sh" --version)
ffb=$(echo "$ff" | cut -d. -f1-2)
rels=$(listing FFmpeg https://ffmpeg.org/releases/ 's/.*href="ffmpeg-\([0-9][0-9.]*\)\.tar\.xz".*/\1/p') || exit 1
ff_latest=$(echo "$rels" | awk -v b="$ffb" '{ split($0, v, "."); if (v[1] "." v[2] == b) print }' | sort -V | tail -n 1)
[ -n "$ff_latest" ] || { echo "::error::no FFmpeg $ffb release in FFmpeg's listing" >&2; exit 1; }
if vgt "$ff_latest" "$ff"; then
  echo "::error::FFmpeg $ff_latest is out; the AppImage bundles $ff (desktop/packaging/build-ffmpeg.sh)."
  fail=1
else
  echo "FFmpeg: $ff is the newest $ffb release"
fi
ff_newest=$(echo "$rels" | tail -n 1)
if vgt "$ff_newest" "$ff"; then
  echo "::warning::FFmpeg $ff_newest is the newest release (the AppImage keeps the major version Qt Multimedia is built for: $ff)."
fi
exit $fail
