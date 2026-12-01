#!/bin/sh
# Install OST's .deb packages with apt and check that they run, on the
# Debian or Ubuntu release they were built for (as root, in its container):
#
#   sh desktop/packaging/test-deb-install.sh <dir with ost-desktop_*.deb and teams-cli_*.deb>
#
# - apt installs both packages, with their dependencies from the
#   distribution's own repositories (a package built for another release
#   stops here: its Qt private-ABI or library dependencies aren't there);
# - `ost-desktop --version` and `teams-cli --version` name Cargo.toml's
#   version;
# - ldd finds every shared library of the two apps and of QtWebEngine's
#   helper process;
# - the desktop app starts headless (offscreen QPA) and is still running
#   after $OST_START_SECONDS seconds (default 30), and its output names no
#   missing library, Qt plugin or QML module.
set -eu
D=${1:?usage: test-deb-install.sh <dir with the .deb files>}
SRC=$(cd "$(dirname "$0")/../.." && pwd)
WAIT=${OST_START_SECONDS:-30}
. /etc/os-release
echo "== $PRETTY_NAME"

export DEBIAN_FRONTEND=noninteractive
apt-get -o Acquire::Retries=3 update -q
D=$(cd "$D" && pwd)
set -- "$D"/ost-desktop_*.deb "$D"/teams-cli_*.deb
[ $# = 2 ] && [ -f "$1" ] && [ -f "$2" ] || { echo "::error::$D needs one ost-desktop_*.deb and one teams-cli_*.deb"; exit 1; }
# Absolute paths: apt takes them as files, not package names.
apt-get -o Acquire::Retries=3 install -y -q "$1" "$2"
dpkg-query -W ost-desktop teams-cli

v=$(sed -n 's/^version = "\(.*\)"/\1/p' "$SRC/Cargo.toml" | head -n 1)
for app in ost-desktop teams-cli; do
  out=$("$app" --version)
  echo "$app --version: $out"
  [ "$out" = "$app $v" ] || { echo "::error::$app --version printed '$out', expected '$app $v'"; exit 1; }
done

missing=0
for f in /usr/bin/ost-desktop /usr/bin/teams-cli /usr/lib/qt6/libexec/QtWebEngineProcess; do
  if ldd "$f" | grep 'not found'; then echo "::error::$f lacks a shared library"; missing=1; fi
done
[ "$missing" = 0 ]

# A fresh home, so the run is a first start (Microsoft's sign-in page in
# QtWebEngine), with nothing from an earlier run. Root in a container:
# Chromium's sandbox needs user namespaces it doesn't get there.
T=$(mktemp -d)
mkdir -m 700 "$T/run"
log="$T/stderr.log"
set +e
env HOME="$T" XDG_RUNTIME_DIR="$T/run" XDG_CONFIG_HOME="$T/config" XDG_STATE_HOME="$T/state" \
  XDG_CACHE_HOME="$T/cache" XDG_DATA_HOME="$T/data" BROWSER=/bin/true \
  QT_QPA_PLATFORM=offscreen QTWEBENGINE_DISABLE_SANDBOX=1 \
  timeout -k 5 "$WAIT" ost-desktop >"$log" 2>&1
status=$?
set -e
echo "== ost-desktop, offscreen, ${WAIT} s: exit $status; its output:"
cat "$log"
echo "== its log:"
tail -n 40 "$T/state/ost/ost-desktop.log" 2>/dev/null || true
# 124: still running when timeout stopped it, as a started app is.
[ "$status" = 124 ] || { echo "::error::ost-desktop exited ($status) before ${WAIT} s"; exit 1; }
if grep -E -i 'error while loading shared libraries|cannot open shared object|Cannot load library|Could not (load|find) the Qt platform plugin|module "[^"]*" is not installed|plugin cannot be loaded|failed to load component' "$log"; then
  echo "::error::ost-desktop is missing a library, plugin or QML module"
  exit 1
fi
echo "== ost-desktop and teams-cli install and run on $PRETTY_NAME"
