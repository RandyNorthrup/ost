#!/bin/bash
# link_order_profile.sh <ost-desktop> <out dir>: desktop/link-order.txt.gz's profile (TASK-0589).
# Intel PT traces (every branch, not samples) of OST's start-up (its first 8 s, cold) and of 4
# minutes idle after the away trim; <out dir>/order.txt lists the binary's functions each ran,
# the idle ones first, in first-run order. Run it on linuxlt (Intel PT; sudo for perf and the
# page cache) with a release + test-harness build, signed in as ost-test1 (profile spatest),
# then: gzip -9nc <out dir>/order.txt > desktop/link-order.txt.gz
set -u
BIN=$1
D=$2
mkdir -p "$D"
ENVS=(XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0
    DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus BROWSER=/bin/true
    OST_PROFILE=spatest OST_CAMERA_DEVICE=/dev/video99 'RUST_LOG=warn,ost_mem=debug')

# A perf recording -> the binary's function names in it, first-run order
# (each call's caller and callee).
names() {
    perf script -i "$1" --itrace=c --no-demangle -F ip,sym,addr,dso 2>/dev/null |
        awk -v b="$BIN" 'index($0, b) {
            n = split($0, f, " ")
            for (i = 1; i <= n; i++)
                if (f[i] != "=>" && f[i] !~ /^[0-9a-f]+$/ && f[i] !~ /^\(/ && f[i] != "[unknown]") print f[i]
        }' |
        awk '!seen[$0]++'
}

echo "load: $(cut -d' ' -f1 /proc/loadavg)"

# Start-up, cold: OST under perf, as this user.
sync
echo 3 | sudo -n tee /proc/sys/vm/drop_caches >/dev/null
# (The log is this user's file, written by this shell: the redirect is meant
# to stay outside sudo.)
# shellcheck disable=SC2024
sudo -n perf record -q -e intel_pt//u -m,128M -o "$D/start.data" -- \
    sudo -n -u "$USER" env "${ENVS[@]}" "$BIN" --perf-test --perf-suite=idle >"$D/start.log" 2>&1 &
perfpid=$!
sleep 8
for p in $(pgrep -u "$USER" -x ost-desktop); do
    [ "$(readlink "/proc/$p/exe")" = "$BIN" ] && kill "$p"
done
wait "$perfpid" 2>/dev/null
sleep 2
sudo -n chown "$USER" "$D/start.data"
names "$D/start.data" >"$D/start.txt"
echo "start-up functions: $(wc -l <"$D/start.txt")"

# Idle after the away trim: perf attached 20 s after it, for 4 minutes.
env "${ENVS[@]}" "$BIN" --perf-test --perf-suite=idle >"$D/idle.log" 2>&1 &
pid=$!
for _ in $(seq 1 90); do
    grep -q "working set trim" "$D/idle.log" && break
    sleep 5
done
sleep 20
sudo -n perf record -q -e intel_pt//u -m,64M -p "$pid" -o "$D/idle.data" -- sleep 240
kill "$pid"
sleep 5
kill -9 "$pid" 2>/dev/null
sudo -n chown "$USER" "$D/idle.data"
names "$D/idle.data" >"$D/idle.txt"
echo "idle functions: $(wc -l <"$D/idle.txt")"

awk '!seen[$0]++' "$D/idle.txt" "$D/start.txt" >"$D/order.txt"
echo "order: $(wc -l <"$D/order.txt")"
