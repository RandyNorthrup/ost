#!/bin/sh
# Whether a newer release of what OST's packages take from upstream is out
# (advisories.yml runs it every day; a failure notifies the maintainers):
#
#   sh tools/ci/upstream-releases.sh
#
#   - the Flatpak: a newer Flathub io.qt.qtwebengine.BaseApp branch than
#     the manifest's base-version (6.12 when it uses 6.11): move the
#     manifest to it and the matching KDE runtime (its QtWebEngine has
#     newer Chromium security fixes);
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
get() { curl -fsSL --retry 3 "$@"; }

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

# Qt and QtWebEngine.
qt=$(sh "$P/fetch-qt.sh" --version)
we=$(sh "$P/fetch-qt.sh" --webengine-version)
branch=${qt%.*}
latest=$(get "https://download.qt.io/official_releases/qt/$branch/" | sed -n 's/.*href="\([0-9][0-9.]*\)\/".*/\1/p' | sort -V | tail -n 1)
if [ -n "$latest" ] && vgt "$latest" "$qt"; then
  echo "::error::Qt $latest is out; the AppImage bundles $qt (desktop/packaging/fetch-qt.sh)."
  fail=1
else
  echo "Qt: $qt is the newest $branch release"
fi
newer_branch=$(get "https://download.qt.io/official_releases/qt/" | sed -n 's/.*href="\(6\.[0-9]*\)\/".*/\1/p' | sort -V | tail -n 1)
if [ -n "$newer_branch" ] && vgt "$newer_branch" "$branch"; then
  echo "::warning::Qt $newer_branch is out; the AppImage bundles $qt."
fi
we_latest=$(get "https://download.qt.io/official_releases/qtwebengine/" | sed -n 's/.*href="\(6\.[0-9]*\)\/".*/\1/p' | sort -V | tail -n 1)
we_rel=$(get "https://download.qt.io/official_releases/qtwebengine/$we_latest/" | sed -n 's/.*href="\([0-9][0-9.]*\)\/".*/\1/p' | sort -V | tail -n 1)
if [ -n "$we_rel" ] && vgt "$we_rel" "$we"; then
  echo "::error::QtWebEngine $we_rel is out; the AppImage bundles $we (desktop/packaging/fetch-qt.sh). Its Chromium security level: wiki.qt.io/QtWebEngine/ChromiumVersions."
  fail=1
else
  echo "QtWebEngine: $we is the newest release"
fi

# FFmpeg.
ff=$(sh "$P/build-ffmpeg.sh" --version)
ffb=$(echo "$ff" | cut -d. -f1-2)
rels=$(get https://ffmpeg.org/releases/ | sed -n 's/.*href="ffmpeg-\([0-9][0-9.]*\)\.tar\.xz".*/\1/p' | sort -uV)
ff_latest=$(echo "$rels" | awk -v b="$ffb" '{ split($0, v, "."); if (v[1] "." v[2] == b) print }' | sort -V | tail -n 1)
if [ -n "$ff_latest" ] && vgt "$ff_latest" "$ff"; then
  echo "::error::FFmpeg $ff_latest is out; the AppImage bundles $ff (desktop/packaging/build-ffmpeg.sh)."
  fail=1
else
  echo "FFmpeg: $ff is the newest $ffb release"
fi
ff_newest=$(echo "$rels" | tail -n 1)
if [ -n "$ff_newest" ] && vgt "$ff_newest" "$ff"; then
  echo "::warning::FFmpeg $ff_newest is the newest release (the AppImage keeps the major version Qt Multimedia is built for: $ff)."
fi
exit $fail
