#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# The QML unit tests: every tst_*.qml in the repository (desktop/tests and
# anywhere else; target/, vendor/, .git and node_modules aside), each run
# on its own by Qt's qmltestrunner, offscreen with Qt Quick's software
# renderer (CI runners have no display or GPU), with QML's disk cache on
# as the app runs it, in a new folder of this run's (removed at the end:
# no QML compiled by an older checkout is read). CI runs it in the Lint job
# (.github/workflows/ci.yml); CONTRIBUTING.md and docs/testing/qml-tests.md
# say how to write and run them.
#
# Usage: tools/ci/qml-tests.sh [tst_file.qml...]   (default: every one found)
#
# Fails when a test fails or skips, when a file doesn't load, when a file
# runs no test function, when its output has a "Binding loop detected"
# (TASK-0923), and when there are no tests at all: the step can't pass by
# testing nothing. A file with a "// qml-test-tz: <TZ>" line runs with
# that TZ (TASK-1160); one with "// qml-test-screens: <json>" on those
# monitors (TASK-1251). QMLTESTRUNNER overrides the runner (default
# /usr/lib/qt6/bin/qmltestrunner, where Debian, Ubuntu and Arch install it,
# else the one in qtpaths6's Qt binaries folder).
set -eu
cd "$(dirname "$0")/../.."
runner=${QMLTESTRUNNER:-/usr/lib/qt6/bin/qmltestrunner}
if [ -z "${QMLTESTRUNNER:-}" ] && [ ! -x "$runner" ] && command -v qtpaths6 > /dev/null; then
  runner=$(qtpaths6 --query QT_INSTALL_BINS)/qmltestrunner
fi
[ -x "$runner" ] || { echo "::error::qmltestrunner not found at $runner (Ubuntu: qt6-declarative-dev-tools and qml6-module-qttest)"; exit 1; }

# All this run writes, the tests' temporary files too (TMPDIR below), is in
# one folder and goes with it. A run that is killed leaves it, by a name that
# says whose it is.
work=$(mktemp -d "${TMPDIR:-/tmp}/ost-tmp-qmltests.XXXXXX")
# The icons' stand-in (below), seen only by a runner asked for this selector.
# One run at a time in a checkout: each makes this folder anew and removes it
# at the end, as each makes target/qml-test-mocks anew.
icons=desktop/qml/+qmltests
trap 'rm -rf "$work" "$icons"' EXIT
list=$work/list out=$work/out qcache=$work/qmlcache
mkdir "$work/tmp" "$qcache"
# The Rust backends' QML stand-ins (TASK-0818): a com.ost.desktop module made
# from desktop/src's bridges, so a test can make a ChatBackend or a Backend.
# Remade on every run, in target/ (git ignores it).
rm -rf target/qml-test-mocks
python3 tools/lint/backend_qmltypes.py --mocks target/qml-test-mocks
mocks=$PWD/target/qml-test-mocks
# The app's singletons (EmojiNames, IconCache, Mri, Presence) are ones in the tests too:
# desktop/qml gets the qmldir the lint uses (git ignores it; TASK-1275).
python3 tools/lint/qmllint.py --write-qmldir
# The icons' picture provider ("fluent") is the app's own, in C++: here each
# icon would warn that it isn't there, most of what this printed (TASK-1468).
# So FluentIcon is an Item here with the same properties, its source too, and
# loads no picture. Made from the real file; Qt's file selector puts it in.
mkdir -p "$icons"
sed -e 's/^import QtQuick$/import QtQuick\nimport ".."/' -e 's/^Image {$/Item {\n    property url source\n    property size sourceSize\n    property int fillMode\n    property bool mirror/' \
  desktop/qml/FluentIcon.qml > "$icons/FluentIcon.qml"
grep -q '^Item {$' "$icons/FluentIcon.qml" || { echo "::error file=desktop/qml/FluentIcon.qml::no stand-in made of it: its root isn't a line \"Image {\""; exit 1; }
if [ $# -gt 0 ]; then
  printf '%s\n' "$@" > "$list"
else
  find . \( -path ./target -o -path ./vendor -o -path ./.git -o -name node_modules \) -prune \
    -o -type f -name 'tst_*.qml' -print | sed 's#^\./##' | LC_ALL=C sort > "$list"
fi
total=$(grep -c . "$list" || true)
if [ "$total" = 0 ]; then
  echo "::error::no QML tests (tst_*.qml) found: the QML test step would test nothing"
  exit 1
fi

# (TASK-1136: no QML_DISABLE_DISK_CACHE; tests run what ships.)
export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QML_DISK_CACHE_PATH="$qcache" TMPDIR="$work/tmp"
# No QML test starts Qt WebEngine (Chromium): off CI its helper process's
# path points nowhere, so a test that makes a WebEngineView aborts at once
# (exit 134) on a developer's machine instead of starting a browser there.
# On CI, as root, the web engine refuses to start anyway (TASK-1207). A view
# loads its web page by address where it shows (PinnedPlayerWeb.qml), so a
# window's tests make none.
[ -n "${CI:-}" ] || export QTWEBENGINEPROCESS_PATH=/nonexistent/ost-qml-tests-start-no-web-engine
failed=0
while IFS= read -r f; do
  # A file's own time zone (TASK-1160): a "// qml-test-tz: <TZ>" line runs
  # it with that TZ, so a test of the local day can fail in CI, which runs
  # in UTC. A POSIX rule ("PST8PDT,M3.2.0,M11.1.0") needs no tzdata.
  tz=$(sed -n 's#^// qml-test-tz: *\([A-Za-z0-9_/+,.:-]*\) *$#\1#p' "$f" | head -n 1)
  # A file's own monitors (TASK-1251): a "// qml-test-screens: <json>" line
  # is the offscreen platform's screen list; without one it has one screen.
  screens=$(sed -n 's#^// qml-test-screens: *##p' "$f" | head -n 1)
  export QT_QPA_PLATFORM=offscreen
  if [ -n "$screens" ]; then
    printf '%s\n' "$screens" > "$qcache/screens.json"
    export QT_QPA_PLATFORM="offscreen:configfile=$qcache/screens.json"
  fi
  echo "== $f${tz:+ (TZ=$tz)}${screens:+ (its own screens)}"
  # (-maxwarnings 0: the runner prints 2000 warnings of a file and no more
  # by itself, and a binding loop after them was not seen; TASK-1468.)
  set +e
  if [ -n "$tz" ]; then
    TZ=$tz timeout 120 "$runner" -import "$mocks" -input "$f" -maxwarnings 0 -file-selector qmltests -o -,txt > "$out" 2>&1
  else
    timeout 120 "$runner" -import "$mocks" -input "$f" -maxwarnings 0 -file-selector qmltests -o -,txt > "$out" 2>&1
  fi
  status=$?
  set -e
  cat "$out"
  # Test functions that ran (initTestCase and cleanupTestCase always "pass").
  ran=$(grep -E '^(PASS|FAIL!|XFAIL|XPASS|SKIP|BPASS|BFAIL|BXPASS|BXFAIL) +: ' "$out" \
          | grep -cvE '::(initTestCase|cleanupTestCase)\(\)' || true)
  if [ "$status" != 0 ]; then
    echo "::error file=$f::QML tests failed (qmltestrunner exit $status)$( [ "$status" = 134 ] && echo ': did it make a WebEngineView? QML tests start no web engine')"
    failed=$((failed + 1))
  elif [ "$ran" = 0 ]; then
    echo "::error file=$f::ran no test function: a TestCase needs test_ functions, and a when: that comes true"
    failed=$((failed + 1))
  elif grep -qE '^SKIP +: ' "$out"; then
    echo "::error file=$f::a QML test skipped: in CI that is a test that never runs"
    failed=$((failed + 1))
  elif loops=$(grep -c 'Binding loop detected' "$out"); then
    # (2026-12-20, TASK-0923: the stand-ins re-ran each other's bindings
    # without end, and the tests passed through thousands of these.)
    echo "::error file=$f::$loops \"Binding loop detected\" line(s): a binding re-runs itself; a test passing through one proves little"
    failed=$((failed + 1))
  fi
done < "$list"

if [ "$failed" != 0 ]; then
  echo "::error::$failed of $total QML test files failed"
  exit 1
fi
echo "all $total QML test files passed"
