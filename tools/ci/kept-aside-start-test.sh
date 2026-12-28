#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# What a refused sign-in set aside keeps to its 15 minutes over the restart
# that follows (TASK-0917, TASK-1188; src/auth/kept_aside.rs): the kept chat
# list, its older slices and the group chats' names, the kept timelines, and
# the tag saying whose they are and since when. OST starts with no account, as
# after a refusal, and waits at its sign-in page; no sign-in comes.
#   1. Set aside 5 minutes ago: all of it is still there at the sign-in page
#      and after OST quit.
#   2. The next start of that profile, 20 minutes after: all of it is gone by
#      the time the sign-in page waits.
#   3. The deadline passes while the restarted OST waits at the sign-in page:
#      gone then, with OST still running.
# The files here are stand-ins: only their names and the tag's time matter.
#
#   sh tools/ci/kept-aside-start-test.sh [ost-desktop binary]
set -u
bin=${1:-target/debug/ost-desktop}
d=$(mktemp -d)
conf="$d/config/teams-cli"
cache="$d/cache/ost"
pid=""
n=0
fails=0
stop() { [ -n "$pid" ] && kill -KILL "$pid" 2>/dev/null; rm -rf "${d:?}"; }
trap stop EXIT
fail() { echo "error: $1; the end of its output:" >&2; tail -n 40 "$d/out" >&2; exit 1; }
set_aside() { # set_aside <seconds ago>
  rm -rf "${conf:?}" "${cache:?}"
  mkdir -p "$conf" "$cache/timelines.aside"
  chmod 700 "$conf" "$cache" "$cache/timelines.aside"
  for f in chat-names chat-list chat-older; do echo '{}' > "$conf/$f.json.aside"; done
  echo '{}' > "$cache/timelines.aside/0000000000000000.json"
  tag "$1"
}
tag() { # tag <seconds ago>
  at=$(($(date +%s) - $1))
  printf '{"mri":"8:orgid:00000000-0000-0000-0000-000000000000","at":%s}\n' "$at" > "$conf/kept-aside.json"
}
there() { # what is there of it, by name
  for f in "$conf/chat-names.json.aside" "$conf/chat-list.json.aside" "$conf/chat-older.json.aside" \
    "$conf/kept-aside.json" "$cache/timelines.aside/0000000000000000.json"; do
    if [ -e "$f" ]; then printf '%s ' "${f##*/}"; fi
  done
}
all="chat-names.json.aside chat-list.json.aside chat-older.json.aside kept-aside.json 0000000000000000.json "
start() { # until OST waits at its sign-in page, nobody signed in
  : > "$d/rc"
  n=0
  # (No network: whatever the sign-in page asks for ends at a dead port.)
  env HOME="$d" XDG_RUNTIME_DIR="$d/run" XDG_CONFIG_HOME="$d/config" XDG_STATE_HOME="$d/state" \
    XDG_CACHE_HOME="$d/cache" XDG_DATA_HOME="$d/data" BROWSER=/bin/true RUST_LOG=info NO_COLOR=1 OST_NO_KEYRING=1 \
    HTTPS_PROXY=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 \
    https_proxy=http://127.0.0.1:9 http_proxy=http://127.0.0.1:9 \
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
    "$bin" --rc-commands="$d/rc" > "$d/out" 2>&1 &
  pid=$!
  i=0
  until grep -q 'RC js "waiting"' "$d/out"; do
    kill -0 "$pid" 2>/dev/null || fail "ost-desktop ended before its sign-in page"
    i=$((i + 1))
    [ $i -lt 120 ] || fail "no sign-in page after 120 s"
    say 'js backend.signInPage.indexOf("state=") > 0 && !backend.hasCredentials ? "waiting" : "not yet"'
    sleep 1
  done
}
say() { n=$((n + 1)); echo "$n $1" >> "$d/rc"; }
quit() {
  say 'js Qt.callLater(Qt.quit)'
  i=0
  while kill -0 "$pid" 2>/dev/null; do
    i=$((i + 1))
    [ $i -lt 120 ] || fail "still running 60 s after it was asked to quit"
    sleep 0.5
  done
  wait "$pid"
  status=$?
  pid=""
  [ $status = 0 ] || fail "ost-desktop exited $status"
}
check() { # check <case> <what must be there>
  got=$(there)
  if [ "$got" = "$2" ]; then
    echo "KEPT-ASIDE ok: $1"
  else
    echo "KEPT-ASIDE FAIL: $1: there is [$got], not [$2]"
    fails=$((fails + 1))
  fi
}
mkdir -m 700 "$d/run"

set_aside 300
start
check "1, set aside 5 minutes ago, at the sign-in page: all there" "$all"
quit
check "1, and after OST quit" "$all"

tag 1200
start
check "2, the next start, 20 minutes after: gone at the sign-in page" ""
quit

set_aside 820
start
left=$((at + 900 - $(date +%s)))
if [ $left -gt 5 ]; then
  check "3, at the sign-in page $left s before the deadline: all there" "$all"
else
  echo "KEPT-ASIDE: 3, the sign-in page took too long to look before the deadline"
fi
i=0
while [ -n "$(there)" ] && [ $i -lt $((left > 0 ? left + 20 : 20)) ]; do
  i=$((i + 1))
  sleep 1
done
kill -0 "$pid" 2>/dev/null || fail "ost-desktop ended while it waited at its sign-in page"
check "3, once the deadline passed there: gone" ""
quit

[ $fails = 0 ] || { echo "::error::kept-aside-start-test: $fails check(s) failed (above)"; exit 1; }
