#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# reproducible.yml's AppImage compile beside the .deb (TASK-1036). In one build
# job the .deb took ~50 minutes and the AppImage another ~50, ~43 of them
# compiling ost-desktop again (against The Qt Company's Qt, its own target
# folder: nothing the .deb built can be reused without changing the bytes).
# Most of each compile runs on one core (codegen-units = 1), so the two
# overlap on the runner's four:
#
#   sh desktop/packaging/appimage-beside.sh start <version> <work dir>
#       starts build-appimage.sh with APPIMAGE_COMPILE_ONLY=1 in the background
#       (Qt, FFmpeg, LayerShellQt, the crates), and a memory sampler.
#   sh desktop/packaging/appimage-beside.sh watch <command...>
#       runs a command (the .deb, its install test); if the background compile
#       fails meanwhile, stops it at once and fails with that compile's log.
#   sh desktop/packaging/appimage-beside.sh wait
#       waits for the background compile, fails with its log if it failed, and
#       prints the memory it and the .deb took.
#   sh desktop/packaging/appimage-beside.sh env
#       the environment build-appimage.sh's second run needs to find the
#       compile done (eval it): the same RUSTC_WRAPPER, QT_PREFIX, FFMPEG_PREFIX.
#
# Memory, not CPU, is the limit (16 GB runners): the two ost-desktop compiles
# at once took 14.1 GB (a 4-CPU, 16 GB container, 2026-12-23). So the
# background's two big crates (teams-cli's library and ost-desktop) wait,
# through a RUSTC_WRAPPER that only delays them, until the .deb's ost-desktop
# is built ($CARGO_TARGET_DIR/release/ost-desktop); the rest goes on beside it.
# The wrapper runs rustc with the same arguments, so the bytes don't change
# (compare-builds.sh checks every file against the other build).
set -eu
D=${RUNNER_TEMP:-/tmp}/appimage-beside
SRC=$(cd "$(dirname "$0")/../.." && pwd)

case ${1:-} in
start)
  V=$2; W=$3
  rm -rf "$D"; mkdir -p "$D"
  # The gate: the .deb's ost-desktop, built by build-deb.sh into CARGO_TARGET_DIR.
  echo "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to the .deb build target folder}/release/ost-desktop" > "$D/gate"
  cat > "$D/rustc-gate" <<'EOF'
#!/bin/sh
# RUSTC_WRAPPER (appimage-beside.sh): $1 is rustc. Holds the two big crates
# until the gate file exists (or the gate is lifted), then runs rustc as given.
d=$(dirname "$0")
case " $* " in
  *" --crate-name teams_cli "*|*" --crate-name ost_desktop "*)
    g=$(cat "$d/gate")
    [ -e "$g" ] || [ -e "$d/open" ] || echo "appimage-beside: $(date -u +%T) holding $(echo " $*" | sed 's/.* --crate-name \([a-z_]*\) .*/\1/') until $g exists" >&2
    while [ ! -e "$g" ] && [ ! -e "$d/open" ]; do sleep 5; done ;;
esac
exec "$@"
EOF
  chmod +x "$D/rustc-gate"
  # Memory every 10 s: the container's (cgroup v2) total and anonymous memory, in MB.
  if [ -r /sys/fs/cgroup/memory.current ]; then
    # shellcheck disable=SC2016 # expanded by the inner sh
    nohup sh -c 'while :; do
        echo "$(date -u +%T) $(( $(cat /sys/fs/cgroup/memory.current) / 1048576 )) $(awk "\$1==\"anon\"{print int(\$2/1048576)}" /sys/fs/cgroup/memory.stat)"
        sleep 10
      done' > "$D/memory" 2>/dev/null &
    echo $! > "$D/sampler.pid"
  fi
  # shellcheck disable=SC2016 # expanded by the inner sh
  nohup sh -c 'cd "$1" && APPIMAGE_COMPILE_ONLY=1 RUSTC_WRAPPER="$2/rustc-gate" sh desktop/packaging/build-appimage.sh "$3" "$4"; echo $? > "$2/rc.tmp"; mv "$2/rc.tmp" "$2/rc"' \
    sh "$SRC" "$D" "$V" "$W" > "$D/log" 2>&1 &
  echo $! > "$D/pid"
  echo "$W" > "$D/workdir"
  echo "appimage-beside: the AppImage's compile started in the background (log: $D/log)"
  ;;
watch)
  shift
  # The command in a session (and process group) of its own, which it names, so a failed
  # background compile can stop all of it; setsid -w returns the command's exit code.
  rm -f "$D/watch.pgid"
  # shellcheck disable=SC2016 # expanded by the inner sh
  setsid -w sh -c 'echo $$ > "$1"; shift; exec "$@"' sh "$D/watch.pgid" "$@" &
  pid=$!
  # (Its group is known once it has written it, before any check can stop it.)
  while [ ! -s "$D/watch.pgid" ] && kill -0 "$pid" 2>/dev/null; do sleep 1; done
  while kill -0 "$pid" 2>/dev/null; do
    if [ -s "$D/rc" ] && [ "$(cat "$D/rc")" != 0 ]; then
      # (no "--": dash's kill takes "-TERM -<pgid>" but rejects "--" as an illegal number)
      kill -TERM "-$(cat "$D/watch.pgid")" 2>/dev/null || true
      [ -s "$D/sampler.pid" ] && kill "$(cat "$D/sampler.pid")" 2>/dev/null || true
      echo "::error::the AppImage's compile (in the background) failed with exit code $(cat "$D/rc"); its log follows"
      cat "$D/log"
      exit 1
    fi
    sleep 10
  done
  wait "$pid"
  ;;
wait)
  # Whatever the .deb did, the gate is lifted now, so nothing waits for it.
  touch "$D/open"
  while [ ! -s "$D/rc" ]; do
    kill -0 "$(cat "$D/pid")" 2>/dev/null || [ -s "$D/rc" ] || { echo "::error::the AppImage's compile (in the background) ended without an exit code; its log follows"; cat "$D/log"; exit 1; }
    sleep 10
  done
  echo "::group::the AppImage's compile (in the background)"; cat "$D/log"; echo "::endgroup::"
  if [ -s "$D/sampler.pid" ]; then
    kill "$(cat "$D/sampler.pid")" 2>/dev/null || true
    echo "::group::memory (time, container total MB, anonymous MB), every 10 s"; cat "$D/memory"; echo "::endgroup::"
    awk '$3 > a { a = $3; t = $1 } END { print "appimage-beside: peak anonymous memory " a " MB at " t }' "$D/memory"
    echo "appimage-beside: peak total memory (memory.peak) $(( $(cat /sys/fs/cgroup/memory.peak 2>/dev/null || echo 0) / 1048576 )) MB"
  fi
  rc=$(cat "$D/rc")
  [ "$rc" = 0 ] || { echo "::error::the AppImage's compile (in the background) failed with exit code $rc (its log is above)"; exit 1; }
  ;;
env)
  W=$(cat "$D/workdir")
  echo "export RUSTC_WRAPPER='$D/rustc-gate' QT_PREFIX='$W/qt' FFMPEG_PREFIX='$W/ffmpeg'"
  ;;
*)
  echo "usage: appimage-beside.sh start <version> <work dir> | watch <command...> | wait | env" >&2
  exit 2
  ;;
esac
