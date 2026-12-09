# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

# shellcheck shell=sh
# Sourced by the package builds (build-deb.sh, build-rpm.sh,
# build-appimage.sh, build-tarball.sh) so that the same source gives the
# same bytes whoever builds it, wherever and whenever
# (docs/security/reproducible-builds.md):
#
#   . desktop/packaging/reproducible.sh
#   reproducible_env <source dir> [<cargo target dir>]
#
# - SOURCE_DATE_EPOCH: the source's last commit time (kept when already
#   set). debhelper, dpkg-deb, rpmbuild, mksquashfs (the AppImage) and tar
#   take every timestamp from it.
# - No build path in the binaries: rustc's --remap-path-prefix and the C++
#   compiler's -ffile-prefix-map turn the source folder, the cargo target
#   folder and CARGO_HOME (where the crates' sources are unpacked) into
#   fixed names (/build/ost, /build/target, /build/cargo), in panic
#   locations, file!() and debug information alike.
# - Qt's rcc stamps each resource with its file's modification time (resource
#   format 2 and 3). cxx-qt-build runs rcc with an empty environment, so
#   rcc never sees SOURCE_DATE_EPOCH: it writes format 1 instead, which has
#   no times (CXX_QT_AUTORCC_OPTIONS). Qt then dates the resources by the
#   executable, as it did before format 2, so the QML disk cache still
#   notices a new version.
# - A fixed locale, time zone and umask, so sorting, dates and file modes
#   don't depend on the build machine.
# - Symbols stripped when linking (CARGO_PROFILE_RELEASE_STRIP): the
#   packages ship stripped binaries anyway, but a GNU build ID is a hash of
#   the whole linked file, and rustc's local symbol names (ThinLTO's
#   `.llvm.<hash>` suffixes) differ between build folders, so stripping
#   afterwards left a build ID that did too.
#
# Folder names with spaces aren't supported (RUSTFLAGS splits on spaces).
reproducible_env() {
  _src=$(cd "$1" && pwd)
  _target=${2:-${CARGO_TARGET_DIR:-$_src/target}}
  _cargo_home=${CARGO_HOME:-$HOME/.cargo}
  if [ -z "${SOURCE_DATE_EPOCH:-}" ]; then
    SOURCE_DATE_EPOCH=$(git -C "$_src" log -1 --format=%ct 2>/dev/null || date +%s)
  fi
  export SOURCE_DATE_EPOCH
  export QT_RCC_SOURCE_DATE_OVERRIDE="$SOURCE_DATE_EPOCH"
  export CXX_QT_AUTORCC_OPTIONS="${CXX_QT_AUTORCC_OPTIONS:---format-version:1}"
  export CARGO_PROFILE_RELEASE_STRIP="${CARGO_PROFILE_RELEASE_STRIP:-symbols}"
  export LC_ALL=C.UTF-8 TZ=UTC
  umask 022
  # The target folder is often inside the source folder: rustc and GCC
  # apply the last matching prefix, so it comes after the source's.
  _rmap="--remap-path-prefix=$_src=/build/ost --remap-path-prefix=$_target=/build/target"
  _rmap="$_rmap --remap-path-prefix=$_cargo_home=/build/cargo"
  _cmap="-ffile-prefix-map=$_src=/build/ost -ffile-prefix-map=$_target=/build/target"
  _cmap="$_cmap -ffile-prefix-map=$_cargo_home=/build/cargo"
  case " ${RUSTFLAGS:-} " in
    *" --remap-path-prefix=$_src="*) ;;
    *) export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }$_rmap" ;;
  esac
  case " ${CXXFLAGS:-} " in
    *" -ffile-prefix-map=$_src="*) ;;
    *)
      export CFLAGS="${CFLAGS:+$CFLAGS }$_cmap" CXXFLAGS="${CXXFLAGS:+$CXXFLAGS }$_cmap"
      # dpkg-buildpackage sets CFLAGS and CXXFLAGS itself (from
      # dpkg-buildflags) and only adds what these say.
      export DEB_CFLAGS_APPEND="${DEB_CFLAGS_APPEND:+$DEB_CFLAGS_APPEND }$_cmap"
      export DEB_CXXFLAGS_APPEND="${DEB_CXXFLAGS_APPEND:+$DEB_CXXFLAGS_APPEND }$_cmap"
      ;;
  esac
}
