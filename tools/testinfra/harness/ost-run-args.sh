#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
#
# ost-run-args.sh <args file> <ost binary> [more arguments...]
#
# Starts OST (exec) with its arguments read from a file, one per line, so none of them (a
# meeting subject, a "|"-separated harness value, a ~) is ever part of a shell command line.
# Live checks build harness runs on the laptop and start them on a box (a test PC's WSL through
# wslrun.sh and wsl-bg, linuxlt over ssh). Building the arguments into a remote command string
# went wrong twice on 2026-12-19 (TASK-0835): bash expanded the ~ in ${s// /~} to the home
# folder inside a meeting subject, and an unquoted | in --cal-card-cancel's value became a pipe.
# Send the file over stdin instead and start OST with this script:
#
#   printf '%s\n' --cal-test "--cal-cancel=OST guard check 1 test accounts only" > args.txt
#   wslrun.sh testpc1 'cat > /tmp/args.txt' < args.txt
#   wslrun.sh testpc1 'OST_PROFILE=x wsl-bg ost-x /tmp/ost-x.log ~/ost-run-args.sh /tmp/args.txt ~/b/x/ost-desktop'
#
# Empty lines are skipped; every other line is one argument, exactly as written (no quoting,
# no expansion). The arguments after the binary come after the file's.
set -eu
[ $# -ge 2 ] || { echo "usage: ost-run-args.sh <args file> <ost binary> [more arguments...]" >&2; exit 2; }
file=$1 bin=$2
shift 2
args=()
while IFS= read -r line || [ -n "$line" ]; do
  line=${line%$'\r'}
  [ -n "$line" ] && args+=("$line")
done < "$file"
exec "$bin" "${args[@]}" "$@"
