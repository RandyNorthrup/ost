#!/bin/sh
# Fetch the complete corresponding source of every library the AppImage
# bundles (and so the release tarball and AUR ost-bin) and pack it for the
# release:
#
#   sh desktop/packaging/fetch-bundled-sources.sh <BUNDLED-LIBRARIES.md> <version> <out dir>
#
# For each source package and source version BUNDLED-LIBRARIES.md lists
# (bundled-libraries.sh), Ubuntu's source package at exactly that version:
# its .dsc and every file the .dsc names (the original tarballs and their
# signatures, Debian's changes). It comes from apt's deb-src entries
# (apt-get source --download-only; the archive's signed indexes vouch for
# it) or, for a version the archive no longer carries, from Launchpad's
# publishing history of the Ubuntu archive; either way every file is checked
# against the SHA-256 its .dsc lists. Writes
# <out dir>/ost-<version>-bundled-libraries-source.tar with a README.md
# (what is in it, where each package came from, how to unpack one) and a
# copy of BUNDLED-LIBRARIES.md; over GitHub's 2 GiB limit for a release
# file, it is written in pieces instead, ...tar.part00, .part01, ...
# (cat them together). Fails, writing nothing, if any source package can't
# be fetched or checked: the release must not go out without it.
#
# It also holds the source of the AppImage runtime (the start of the
# AppImage file, build-appimage.sh's RUNTIME_URL), which statically links
# libfuse (LGPL-2.1) and squashfuse: AppImage's type2-runtime at the commit
# its release was built from, and the libfuse and squashfuse releases that
# build compiles in, in appimage-type2-runtime_<release>/, each checked
# against its pinned SHA-256.
#
# Needs curl, jq, tar, split and sha256sum, and apt-get with deb-src
# entries for the first way (without them, everything comes from Launchpad).
set -eu
LIST=$(readlink -f "$1")
V=$2
mkdir -p "$3"
OUT=$(cd "$3" && pwd)
N="ost-$V-bundled-libraries-source"
LP=https://api.launchpad.net/1.0/ubuntu/+archive/primary
# GitHub refuses release files of 2 GiB or more; pieces of 2000 MiB.
LIMIT=2147483648
PIECE=2000m
S="$OUT/$N"
rm -rf "$S" "$OUT/$N.tar" "$OUT/$N.tar.part"*
mkdir -p "$S"
trap 'rm -rf "$S"' EXIT

# The source package and version of every row (| Package | Version |
# Source package | Source version | Files |), once each.
pairs=$(awk -F' [|] ' 'NF >= 5 && $1 ~ /^[|] [a-z0-9]/ && $1 != "| Package" { print $3, $4 }' "$LIST" | sort -u)
[ -n "$pairs" ] || { echo "error: $1 lists no packages" >&2; exit 1; }

# check <dir> <dsc>: every file the .dsc names is in <dir> with its SHA-256.
check() {
  awk '/^Checksums-Sha256:/ { on = 1; next } on && /^ / { print $1 "  " $3; next } on { exit }' "$1/$2" > "$1/.sums"
  [ -s "$1/.sums" ] || { echo "error: $2 lists no files" >&2; return 1; }
  (cd "$1" && sha256sum -c --quiet .sums) || { echo "error: $2's files don't match its SHA-256 sums" >&2; return 1; }
  rm -f "$1/.sums"
}

# launchpad <src> <version> <dir>: the source package's files as the Ubuntu
# archive published them.
launchpad() {
  q="$LP?ws.op=getPublishedSources&exact_match=true&source_name=$(jq -rn --arg s "$1" '$s|@uri')&version=$(jq -rn --arg s "$2" '$s|@uri')"
  pub=$(curl -fsSL --retry 3 "$q" | jq -r '.entries[0].self_link // empty')
  [ -n "$pub" ] || { echo "error: Launchpad has no $1 $2 in the Ubuntu archive" >&2; return 1; }
  curl -fsSL --retry 3 "$pub?ws.op=sourceFileUrls" | jq -r '.[]' > "$3/.urls"
  [ -s "$3/.urls" ] || { echo "error: Launchpad lists no files for $1 $2" >&2; return 1; }
  while read -r u; do
    curl -fsSL --retry 3 -o "$3/$(basename "$u")" "$u" || { echo "error: couldn't download $u" >&2; return 1; }
  done < "$3/.urls"
  rm -f "$3/.urls"
}

total=0
via_lp=0
failed=""
printf '%s\n' "$pairs" > "$S/.pairs"
while read -r src ver; do
  total=$((total + 1))
  # File names carry the version without its epoch.
  fv=${ver#*:}
  d="$S/${src}_$fv"
  dsc="${src}_$fv.dsc"
  mkdir -p "$d"
  via=apt
  if ! (cd "$d" && apt-get source --download-only -q "$src=$ver" > .apt.log 2>&1) || [ ! -f "$d/$dsc" ]; then
    via=launchpad
    echo "$src $ver: not from apt ($(tail -n 1 "$d/.apt.log" 2>/dev/null)); trying Launchpad"
    find "$d" -mindepth 1 -delete
    if ! launchpad "$src" "$ver" "$d"; then failed="$failed $src=$ver"; continue; fi
    via_lp=$((via_lp + 1))
  fi
  rm -f "$d/.apt.log"
  if [ ! -f "$d/$dsc" ] || ! check "$d" "$dsc"; then
    echo "error: no complete, checked source for $src $ver" >&2
    failed="$failed $src=$ver"
    continue
  fi
  echo "$src $ver $via $(du -sh "$d" | cut -f1)"
  echo "$src|$ver|$via|$(cd "$d" && find . -type f | sed 's|^[.]/||' | sort | tr '\n' ' ')" >> "$S/.fetched"
done < "$S/.pairs"
rm -f "$S/.pairs"

# The AppImage runtime's source. Bump these with build-appimage.sh's
# RUNTIME_URL: the commit is the release tag's, and libfuse's and
# squashfuse's versions and SHA-256 are the ones the runtime's
# scripts/common/install-dependencies.sh pins at that commit.
RT=20251108
RT_COMMIT=dd6cebedcbddde9c82f89b011e8e1d40b6e43868
if ! grep -q "type2-runtime/releases/download/$RT/" "$(dirname "$0")/build-appimage.sh"; then
  echo "error: build-appimage.sh's AppImage runtime isn't $RT: update its source here" >&2
  exit 1
fi
rd="$S/appimage-type2-runtime_$RT"
mkdir -p "$rd"
while read -r sum name url; do
  if curl -fsSL --retry 3 -o "$rd/$name" "$url" && printf '%s  %s\n' "$sum" "$rd/$name" | sha256sum -c --quiet -; then
    echo "AppImage runtime $RT: $name"
  else
    echo "error: no checked $name for the AppImage runtime ($url)" >&2
    failed="$failed $name"
  fi
done <<EOF
f5fec23be76e50e2445ed2d018bac49b367490fc483c62c4637e99ec705d27ba type2-runtime-$RT_COMMIT.tar.gz https://github.com/AppImage/type2-runtime/archive/$RT_COMMIT.tar.gz
70589cfd5e1cff7ccd6ac91c86c01be340b227285c5e200baa284e401eea2ca0 fuse-3.15.0.tar.xz https://github.com/libfuse/libfuse/releases/download/fuse-3.15.0/fuse-3.15.0.tar.xz
db0238c5981dabbd80ee09ae15387f390091668ca060a7bc38047912491443d3 squashfuse-0.5.2.tar.gz https://github.com/vasi/squashfuse/archive/0.5.2.tar.gz
EOF

if [ -n "$failed" ]; then
  echo "::error::no source for:$failed (the release must not go out without it)" >&2
  exit 1
fi

cp "$LIST" "$S/BUNDLED-LIBRARIES.md"
{
  echo "# Source of the libraries bundled in OST $V"
  echo
  echo "The complete corresponding source of every library that OST $V's"
  echo "AppImage bundles (and so its release tarball and the AUR ost-bin"
  echo "package): each Ubuntu 26.04 source package at the exact version"
  echo "BUNDLED-LIBRARIES.md (beside this file, as in the AppImage) lists, as"
  echo "the Ubuntu archive publishes it: the .dsc, the original upstream"
  echo "tarballs (with their upstream signatures, where Ubuntu has them) and"
  echo "Debian's and Ubuntu's changes (.debian.tar.* or .diff.gz). Every file"
  echo "was checked against the SHA-256 its .dsc lists."
  echo
  echo "To unpack one as it was built (Debian's dpkg-dev):"
  echo
  echo "    dpkg-source -x <package>_<version>/<package>_<version>.dsc"
  echo
  echo "From: apt = the Ubuntu archive's deb-src indexes (apt-get source);"
  echo "launchpad = the archive's publishing history on Launchpad, for"
  echo "versions the archive has since replaced."
  echo
  echo "| Source package | Version | From | Files |"
  echo "|---|---|---|---|"
  sort "$S/.fetched" | while IFS='|' read -r src ver via files; do
    echo "| $src | $ver | $via | $(echo "$files" | sed 's/ $//; s/ /, /g') |"
  done
  echo
  echo "## The AppImage runtime"
  echo
  echo "appimage-type2-runtime_$RT/ holds the source of the program at the"
  echo "start of the AppImage file, AppImage's type2-runtime release $RT,"
  echo "which statically links libfuse (LGPL-2.1) and squashfuse (BSD-2-Clause):"
  echo
  echo "- type2-runtime-$RT_COMMIT.tar.gz: the runtime at the commit its"
  echo "  release tag names (https://github.com/AppImage/type2-runtime), with its"
  echo "  build scripts (scripts/) and its patch to libfuse (patches/libfuse);"
  echo "- fuse-3.15.0.tar.xz: libfuse 3.15.0 as released"
  echo "  (https://github.com/libfuse/libfuse), which those scripts patch and"
  echo "  build as a static library;"
  echo "- squashfuse-0.5.2.tar.gz: squashfuse 0.5.2"
  echo "  (https://github.com/vasi/squashfuse)."
  echo
  echo "The runtime's scripts/docker/ builds it, as its release was built, in"
  echo "Alpine Linux 3.21 with Alpine's static musl, zlib, zstd and mimalloc"
  echo "(MIT, zlib and BSD licences). Every file was checked against a pinned"
  echo "SHA-256 (libfuse's and squashfuse's are the ones the runtime's own"
  echo "scripts check)."
} > "$S/README.md"
rm -f "$S/.fetched"

# One reproducible tar: the files are already compressed.
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@${SOURCE_DATE_EPOCH:-0}" \
  -cf "$OUT/$N.tar" -C "$OUT" "$N"
rm -rf "$S"
size=$(stat -c %s "$OUT/$N.tar")
if [ "$size" -ge "$LIMIT" ]; then
  split -b "$PIECE" -d -a 2 "$OUT/$N.tar" "$OUT/$N.tar.part"
  rm "$OUT/$N.tar"
fi
echo "$total source packages ($via_lp from Launchpad), $size bytes:"
ls -l "$OUT/$N.tar"*
