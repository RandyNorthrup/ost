#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# translucency-sweep.sh: OST's opacity checks over the views people scroll (Randy 2026-12-16:
# "in the settings and the chats when you scroll a certain way"): the overlap scan with its
# opacity rules (desktop/qml/overlap_check.mjs, opts.opacity) and, per scan, the window picture
# for the pixel check (bleed.py). Runs where OST runs (linuxlt), one OST per theme, driven through
# its --rc-commands file:
#
#   translucency-sweep.sh --bin <harness ost-desktop> --out <dir> --profile <p>
#        [--themes light,dark,highContrast] [--scale 1] [--size 1268x758] [--chat <id or name>]
#        (that chat by its id, or the one-on-one with that name, never another; without --chat the first one-on-one)
#        [--mode full|scroll|views] [--compositor] [--qml <dir>] [--until <epoch s>] [--sandbox <id>]
#
# Each run (theme x scale), in this order:
#  1. the pipe's own check: a test popup (OverlapScan.qml fixture) over the open chat, at alpha
#     0.85 and opaque: the scan must report the first and not the second, bleed.py likewise;
#  2. the chat (--chat, a chat's id, or a one-on-one's name; else the first one-on-one): at rest, then every
#     list on show (messages, chat list) scrolled to 0.25 / 0.5 / 0.75 of its range, each also
#     9 px further (text straddling each sticky edge), mid-flick both ways and pulled past both
#     ends where its bounds let a person pull it (overshoot);
#     views mode: the chat, a group chat and a channel, each list through every scroll state, and
#     nothing else (no popups, Settings, other views or banners; with --compositor, its shots);
#  3. full mode: popups and bars over the messages (hover bar, ··· menu, right-click menu,
#     reactions, chat menu, emoji, the header's hover card, a rail tooltip); a group chat and a
#     channel; every Settings page (the nav and the first three pages through all the states,
#     the rest mid-way); Activity, Calendar, Teams, Calls, OneDrive at rest and mid-way;
#     scroll mode: the chat's lists and Settings (nav + General, Notifications, Privacy) only;
#  3b. app banners (status line, offline; full mode also Do not disturb and a note) shown, the chat
#     and Settings' General page scrolled under each (start, middle, end, past the end);
#  4. --compositor: what the desktop's compositor shows (KDE Wayland's spectacle), with a
#     striped window kept BEHIND OST: OST's active window and the whole monitor, at rest, pulled
#     past both ends, mid-flick, and while a menu, a pane and a dialog open and close; any
#     pixel of OST's window where the stripes show through is window-level alpha (seethrough.py).
# --sandbox <id>: run OST in that headless sway sandbox (../compositor-sandbox/sandbox.sh start sway
# --id <id> --out 2600x1600@0,0*2: an output larger than the window at the scale), off the real
# screen and away from its pointer (a resting pointer opens hover bars and profile cards). OST gets
# the sandbox's whole environment (its runtime dir and D-Bus: nothing reaches the session's portals)
# and OST_NO_KEYRING=1, so the profile must have been signed in that way (its tokens in its file;
# ost-signin ost <account> --host <machine> --port <QTWEBENGINE_REMOTE_DEBUGGING port> works there).
# Every window floats, so "size" holds; the compositor's shots are grim's of the sandbox, with the
# stripes as its outputs' background and OST's window rectangle beside each (comp-*-rect.json).
# (On a loaded machine OST can take a minute to show its window: the sign-in wait allows two.)
# Every scan also grabs the window's own frame with its alpha (overlap-<name>-window.png and the
# report's windowAlpha: where alpha is below 255, and the surface format), the pipe's check
# includes a patch that writes alpha 0.5 (fixture-alpha: it must show), and in full mode each
# popup, pane and dialog is scanned 40, 120 and 450 ms after it opens and after it closes.
#
# Output: <out>/<theme>-<scale>/overlap-*.json/.png (the scans), comp-*.png (compositor
# shots), ost.log; <out>/runs.tsv. Each run starts that folder afresh (a run of the same theme and
# scale into the same --out replaces the last one's). The caller holds the profile's account lock for the whole run;
# nothing is sent or changed (the scan only reads; the menus and pickers it opens are closed).
# Exit 0 when every run finished and passed its pipe check (pipe-check.txt), 1 when one failed,
# failed that check or stopped at --until.
set -uo pipefail
bin="" out="" profile="${OST_PROFILE:-}" themes="light,dark,highContrast" scale=1 size=1268x758 chat="" mode=full comp=0 qml="" until=0 sandbox=""
while [ $# -gt 0 ]; do
  case $1 in
    --bin) bin=$2; shift 2;; --out) out=$2; shift 2;; --profile) profile=$2; shift 2;; --themes) themes=$2; shift 2;;
    --scale) scale=$2; shift 2;; --size) size=$2; shift 2;; --chat) chat=$2; shift 2;; --mode) mode=$2; shift 2;;
    --compositor) comp=1; shift;; --qml) qml=$2; shift 2;; --until) until=$2; shift 2;; --sandbox) sandbox=$2; shift 2;;
    *) echo "translucency-sweep: unknown option $1" >&2; exit 2;;
  esac
done
[ -x "$bin" ] || { echo "translucency-sweep: --bin <harness ost-desktop> is required" >&2; exit 2; }
[ -n "$out" ] && [ -n "$profile" ] || { echo "translucency-sweep: --out and --profile are required" >&2; exit 2; }
mkdir -p "$out"
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)} WAYLAND_DISPLAY=${WAYLAND_DISPLAY:-wayland-0}
export DBUS_SESSION_BUS_ADDRESS=${DBUS_SESSION_BUS_ADDRESS:-unix:path=$XDG_RUNTIME_DIR/bus}
export XDG_CURRENT_DESKTOP=${XDG_CURRENT_DESKTOP:-KDE} KDE_FULL_SESSION=true XDG_SESSION_DESKTOP=KDE
SANDBOX_SH=${SANDBOX_SH:-$(cd "$(dirname "$0")/../compositor-sandbox" 2>/dev/null && pwd)/sandbox.sh}
sb_wayland="" sb_sock="" senv=""
if [ -n "$sandbox" ]; then
  senv=${XDG_STATE_HOME:-$HOME/.local/state}/ost-sandbox/$sandbox/env
  [ -f "$senv" ] || { echo "translucency-sweep: no sandbox '$sandbox' (sandbox.sh start sway --id $sandbox)" >&2; exit 2; }
  sb_wayland="$(sed -n 's/^XDG_RUNTIME_DIR=//p' "$senv")/$(sed -n 's/^WAYLAND_DISPLAY=//p' "$senv")"
  sb_sock=$(sed -n 's/^SWAYSOCK=//p' "$senv")
  [ -S "$sb_wayland" ] && [ -S "$sb_sock" ] || { echo "translucency-sweep: sandbox '$sandbox' isn't a running sway one" >&2; exit 2; }
  # (floating, so OST keeps the size it's given; the stripes as the background behind every window)
  SWAYSOCK=$sb_sock swaymsg 'for_window [app_id=".*"] floating enable' >/dev/null
  python3 - "$out/stripes.png" <<'PY'
import sys
from PIL import Image, ImageDraw
im = Image.new("RGB", (64, 64), (0, 255, 0)); d = ImageDraw.Draw(im)
for i in range(-64, 128, 16): d.line([(i, 0), (i + 64, 64)], fill=(255, 0, 255), width=7)
im.save(sys.argv[1])
PY
  SWAYSOCK=$sb_sock swaymsg "output * bg $out/stripes.png tile" >/dev/null
fi
status=0
# (past --until: whatever it stops is recorded, and the run fails, the last theme's too)
cut=0
late() { [ "$until" -gt 0 ] && [ "$(date +%s)" -ge "$until" ] && cut=1; }

n=0 rc="" log="" pid=""
# (numbered from the file itself: ask and lists run in subshells, $(...) and <(...), where a
# counter kept in a variable wouldn't move on, and the app skips a number it has already run)
cmd() { n=$(( $(wc -l < "$rc") + 1 )); printf '%d %s\n' "$n" "$*" >> "$rc"; }
# wait for "RC js <json>" answering the n-th command; print the json
ask() {
  cmd "js $1"; local want=$n t=0 line
  while [ $t -lt "${2:-40}" ]; do
    line=$(grep -a -A40 "RC run $want js" "$log" 2>/dev/null | grep -a -m1 -o 'RC js .*' | cut -c7-)
    [ -n "$line" ] && { printf '%s\n' "$line"; return 0; }
    sleep 0.5; t=$((t + 1))
  done
  return 1
}
scan() { cmd "overlap $1 {}"; sleep "${2:-2}"; }
# (the text under the test popup: one line each, as the js command takes it)
undertext_js=$(tr -d '\n' <<'JS'
(function () { const root = window.contentItem; const R = { x: Math.round(window.width * 0.55), y: Math.round(window.height * 0.3), w: 360, h: 240 };
 const old = []; for (let i = 0; i < root.children.length; i++) if (root.children[i].objectName === 'overlap-fixture-undertext') old.push(root.children[i]); old.forEach(o => o.destroy());
 const found = []; const st = [root]; while (st.length) { const it = st.pop(); if (!it || !it.visible || it.opacity <= 0) continue;
 const kids = it.children || []; for (let i = 0; i < kids.length; i++) st.push(kids[i]);
 if (it.objectName !== 'overlap-fixture-undertext' && typeof it.text === 'string' && it.text.trim() !== '' && it.font !== undefined && it.width > 0 && it.height > 0) { const p = it.mapToItem(root, 0, 0);
 if (p.x < R.x + R.w && p.x + it.width > R.x && p.y < R.y + R.h && p.y + it.height > R.y) found.push(String(it).split('(')[0] + ' ' + JSON.stringify(it.text.slice(0, 30)) + ' at ' + Math.round(p.x) + ',' + Math.round(p.y)); } }
 const t = Qt.createQmlObject('import QtQuick; Text { objectName: "overlap-fixture-undertext"; text: "Text under the test popup (the pipe check)"; font.pixelSize: 14; color: "#202020"; z: 100000 }', root, 'overlap-fixture-undertext');
 t.x = R.x + 24; t.y = R.y + 110;
 return { rect: [R.x, R.y, R.w, R.h], chatTexts: found.length, first: found.slice(0, 3), made: 'Text at ' + t.x + ',' + t.y + ' ' + Math.round(t.width) + 'x' + Math.round(t.height) }; })()
JS
)
undertext_rm_js="(function () { const root = window.contentItem; const old = []; for (let i = 0; i < root.children.length; i++) if (root.children[i].objectName === 'overlap-fixture-undertext') old.push(root.children[i]); old.forEach(o => o.destroy()); return { removed: old.length }; })()"
sscan() { cmd "overlap-scroll $1 $2"; sleep "${3:-2}"; }
# overlap-transition <what> <name>, then wait for its last scan (<name>-close450) in the log, up to
# 15 s: a slow first open (2.0 s uncached, 2026-12-25) made a fixed 4 s too short and the next command
# came before the close, which left the popup open for the next scans. Not seen: noted as skipped.
trans() {
  cmd "overlap-transition $1 $2"; local t=0
  while [ $t -lt 30 ]; do grep -aq "OVERLAP $2-close450 " "$log" 2>/dev/null && { sleep 0.5; return 0; }; sleep 0.5; t=$((t + 1)); done
  echo "OVERLAP-SKIP $2: close missed (no $2-close450 in 15 s)" >> "$dir/skipped.txt"; return 1
}
# every list on show, as "x y w h type" lines
lists() {
  cmd "overlap-lists"; local want=$n t=0
  while [ $t -lt 20 ]; do
    local j; j=$(grep -a -A40 "RC run $want overlap-lists" "$log" | grep -a -m1 -o 'OVERLAP-LISTS .*' | cut -c15-)
    if [ -n "$j" ]; then
      python3 -c 'import json,sys
for l in json.loads(sys.argv[1]):
    if l["w"] >= 120 and l["h"] >= 120: print(round(l["x"] + l["w"] / 2), round(l["y"] + l["h"] / 2), l["w"], l["h"], l["type"] + "-" + (l["in"] or "x"))' "$j"
      return 0
    fi
    sleep 0.5; t=$((t + 1))
  done
}
# a list's states: tag, cx, cy, full|mid|scroll
states() {
  local tag=$1 x=$2 y=$3 how=$4 at="\"at\":[$2,$3]"
  late && return
  if [ "$how" = mid ] || [ "$how" = banner ]; then
    sscan "$tag-mid50" "{\"scroll\":{$at,\"to\":0.5}}"
    [ "$how" = banner ] && sscan "$tag-end" "{\"scroll\":{$at,\"to\":1}}" && sscan "$tag-start" "{\"scroll\":{$at,\"to\":0}}"
    sscan "$tag-end-over" "{\"scroll\":{$at,\"to\":\"end-over\"}}"
    return
  fi
  local dys="0 9"
  [ "$how" = scroll ] && dys="0 5 9 14"
  for f in 0.25 0.5 0.75; do
    for dy in $dys; do
      { [ "$how" = scroll ] && [ "$f" != 0.5 ] && [ "$dy" != 0 ]; } && continue
      sscan "$tag-mid${f#0.}-dy$dy" "{\"scroll\":{$at,\"to\":$f,\"dy\":$dy}}"
    done
  done
  sscan "$tag-flick-start" "{\"scroll\":{$at,\"to\":\"flick-start\",\"after\":180}}"
  sscan "$tag-flick-end" "{\"scroll\":{$at,\"to\":\"flick-end\",\"after\":180}}"
  sscan "$tag-start-over" "{\"scroll\":{$at,\"to\":\"start-over\"}}"
  sscan "$tag-end-over" "{\"scroll\":{$at,\"to\":\"end-over\"}}"
}
# the conversation's message list (lists' first is the chat list beside it, declared first)
messages_list() { lists | grep -m1 -- '-Conversation$'; }
each_list() { # prefix how
  local x y t i=0
  while read -r x y _ _ t; do
    i=$((i + 1)); states "$1-L$i-$(tr -c 'A-Za-z0-9\n' _ <<<"$t" | cut -c1-30)" "$x" "$y" "$2"
  done < <(lists)
}
view() { cmd "view $1"; sleep "${2:-5}"; }

stripes_pid=""
stripes_up() {
  [ -n "$sandbox" ] && return  # (the sandbox's background is the stripes already)
  # a striped window kept behind every other one (a desktop-type window), over the whole screen
  # (Tk through XWayland: its display and auth from the running Xwayland)
  local xw; xw=$(pgrep -a Xwayland | head -1)
  DISPLAY=${DISPLAY:-$(grep -o ' :[0-9]*' <<<"$xw" | head -1 | tr -d ' ')} \
  XAUTHORITY=${XAUTHORITY:-$(grep -o -- '-auth [^ ]*' <<<"$xw" | cut -d' ' -f2)} \
  python3 - <<'PY' >"$dir/stripes.log" 2>&1 &
import tkinter as tk
r = tk.Tk(); r.title("ost-overlap-stripes")
w, h = r.winfo_screenwidth(), r.winfo_screenheight()
r.geometry(f"{w}x{h}+0+0")
try: r.attributes("-type", "desktop")
except tk.TclError: pass
c = tk.Canvas(r, width=w, height=h, highlightthickness=0, bg="#00ff00"); c.pack()
for i in range(-h, w, 16): c.create_line(i, 0, i + h, h, fill="#ff00ff", width=7)
r.after(1500, r.lower)
r.mainloop()
PY
  stripes_pid=$!
  sleep 2
}
stripes_down() { [ -n "$stripes_pid" ] && kill "$stripes_pid" 2>/dev/null; stripes_pid=""; }
shot() { # name: OST's active window, then the whole current monitor (in a sandbox: the whole
  # layout and OST's window rectangle in it)
  if [ -n "$sandbox" ]; then
    # OST's window and the output it's on (name x y w h scale): the shots are of that output
    # only, so its rectangle (in the layout's points) is moved to the output's origin and scaled
    local win o
    win=$("$SANDBOX_SH" windows "$sandbox" 2>/dev/null | jq -c 'select((.app_id // "") | test("ost"; "i"))' | head -1)
    o=$("$SANDBOX_SH" outputs "$sandbox" 2>/dev/null | awk -v n="$(jq -r '.output // ""' <<<"${win:-null}")" '$1 == n')
    if [ -z "$win" ] || [ -z "$o" ]; then : > "$dir/comp-$1-rect.json"; return; fi
    local oname ox oy _w _h os; read -r oname ox oy _w _h os <<<"$o"
    # (two shots over two solid backgrounds, green then magenta: wherever OST lets any of what's
    # behind it through, even partly, the pixel moves from one to the other; then the stripes back)
    SWAYSOCK=$sb_sock swaymsg 'output * bg #00ff00 solid_color' >/dev/null; sleep 0.5
    "$SANDBOX_SH" shot "$sandbox" "$dir/comp-$1-mon.png" "$oname" >/dev/null 2>&1
    SWAYSOCK=$sb_sock swaymsg 'output * bg #ff00ff solid_color' >/dev/null; sleep 0.5
    "$SANDBOX_SH" shot "$sandbox" "$dir/comp-$1-mon2.png" "$oname" >/dev/null 2>&1
    SWAYSOCK=$sb_sock swaymsg "output * bg $out/stripes.png tile" >/dev/null
    jq -c --argjson ox "$ox" --argjson oy "$oy" --argjson s "$os" '. + { origin: [$ox, $oy], scale: $s }' <<<"$win" > "$dir/comp-$1-rect.json"
    return
  fi
  spectacle -b -n -a -e -S -o "$dir/comp-$1-win.png" >/dev/null 2>&1
  spectacle -b -n -m -o "$dir/comp-$1-mon.png" >/dev/null 2>&1
}

run() { # theme
  local theme=$1 tag; tag="$theme-$scale"
  # (a fresh folder for each run: a theme and scale swept again into the same --out would
  # otherwise keep the last run's scans and shots, which bleed.py and seethrough.py would then
  # read as this run's)
  dir="$out/$tag"; rm -rf "$dir"; mkdir -p "$dir"; rc="$dir/rc.txt"; log="$dir/ost.log"; : > "$rc"; n=0
  [ "$comp" = 1 ] && stripes_up
  local envs=()
  [ "$scale" != 1 ] && envs+=("QT_SCALE_FACTOR=$scale")
  # (in a sandbox: all of its environment, its own runtime dir and D-Bus too, so nothing reaches
  # the real session's portals or screen; tokens then come from the profile's file, OST_NO_KEYRING)
  if [ -n "$sandbox" ]; then
    local l; while read -r l; do envs+=("$l"); done < "$senv"
    envs+=("OST_NO_KEYRING=1")
  fi
  # (in a sandbox, no display connection of the caller's may reach OST: an inherited
  # WAYLAND_SOCKET would win over the sandbox's WAYLAND_DISPLAY, as sandbox.sh's load() says)
  local unsets=()
  [ -n "$sandbox" ] && unsets=(-u WAYLAND_SOCKET -u DISPLAY -u XAUTHORITY -u HYPRLAND_INSTANCE_SIGNATURE -u SWAYSOCK -u I3SOCK)
  env ${unsets[@]+"${unsets[@]}"} ${profile:+OST_PROFILE=$profile} ${qml:+OST_QML_DIR=$qml} QML_XHR_ALLOW_FILE_READ=1 QML_DISK_CACHE_PATH="$qcache" BROWSER=/bin/true \
      OST_CAMERA_DEVICE="${OST_CAMERA_DEVICE:-/dev/video99}" ${envs[@]+"${envs[@]}"} \
      nice -n 10 "$bin" "--theme=$theme" "--rc-commands=$rc" "--overlap-out=$dir" >"$log" 2>&1 &
  pid=$!
  echo "$pid" > "$dir/ost.pid"
  local s="" t=0
  while [ $t -lt 60 ]; do
    s=$(ask '({ s: backend.signedIn, n: chatList.chats.length })' 6) && grep -q '"s":true,"n":[1-9]' <<<"$s" && break
    sleep 2; t=$((t + 1))
  done
  if ! grep -q '"s":true' <<<"$s"; then echo "translucency-sweep: $tag never signed in (see $log)" >&2; status=1; finish; return; fi
  cmd "size $size"; sleep 2
  local id
  # (the name as a JSON string: an apostrophe or a backslash in it stays part of the name)
  local chat_js; chat_js=$(python3 -c 'import json, sys; print(json.dumps(sys.argv[1]))' "$chat")
  # (--chat given: that chat by its id, or a one-on-one by its name, and never another one: the
  #  first one-on-one changes with the account's activity, and what lies under the test popup with it)
  if [ -n "$chat" ]; then
    id=$(ask "(chatList.chats.find(c => c.id === $chat_js) || chatList.chats.find(c => c.id.endsWith('@unq.gbl.spaces') && c.name === $chat_js) || {}).id || ''" | tr -d '"')
  else
    id=$(ask "(chatList.chats.find(c => c.id.endsWith('@unq.gbl.spaces')) || {}).id || ''" | tr -d '"')
  fi
  [ -n "$id" ] || { echo "translucency-sweep: $tag: no chat with the id or name '$chat'" >&2; status=1; }
  echo "translucency-sweep: $tag: chat $id" >&2
  ask "({ dpr: window.screen ? window.screen.devicePixelRatio : 0, w: window.width, h: window.height, color: String(window.color), flags: window.flags })" > "$dir/window.json"
  view "chat:$id" 7
  # 1. the pipe's own check
  # A text item under the test popup's rectangle, always (the check can't see a translucent surface
  # over text where the chat shows none): the texts the chat has there, then one of the sweep's own
  # (the same rectangle as OverlapScan.fixture: 55 % and 30 % of the window, 360 x 240), removed below.
  ask "$undertext_js" > "$dir/undertext.json" || echo '{"error":"no answer"}' > "$dir/undertext.json"
  echo "translucency-sweep: $tag: under the test popup: $(cut -c1-400 "$dir/undertext.json")" >&2
  cmd "overlap-fixture translucent"; sleep 1; scan "fixture-translucent-$tag"
  cmd "overlap-fixture opaque"; sleep 1; scan "fixture-opaque-$tag"
  cmd "overlap-fixture alpha"; sleep 1; scan "fixture-alpha-$tag"
  cmd "overlap-fixture none"; sleep 1
  echo "translucency-sweep: $tag: the text under the test popup removed: $(ask "$undertext_rm_js" || echo 'no answer')" >&2
  # the made-up hover card (no account), its email row hovered (TASK-0877), in every mode
  cmd "overlap-hovercard fixture"; sleep 3; cmd "overlap-hover email"; sleep 2; scan "fixture-hovercard-email-$tag"
  cmd "overlap-hover 5 $((${size#*x} - 20))"; cmd "overlap-hovercard close"; sleep 1
  # 2. the chat
  scan "chat-rest-$tag"
  each_list "chat-$tag" "$([ "$mode" = full ] && echo full || echo scroll)"
  if [ "$mode" = full ] && ! late; then
    # 3. popups and bars over the messages, the messages mid-way
    local mx my
    read -r mx my _ < <(messages_list)
    [ -n "${mx:-}" ] && sscan "chat-mid-$tag" "{\"scroll\":{\"at\":[$mx,$my],\"to\":0.5}}"
    for p in hoverbar msgmenu rightmenu reactions chatmenu emoji hovercard railtip participants dialog notify; do
      cmd "overlap-open $p"; sleep 2; scan "chat-pop-$p-$tag"; cmd "overlap-open close"; sleep 1
    done
    # the hover card with its email row hovered (the pointer moved there: TASK-0877, a hovered
    # row wrote window alpha 0), then the pointer back off it
    cmd "overlap-open hovercard"; sleep 3; cmd "overlap-hover email"; sleep 2; scan "chat-pop-hovercard-email-$tag"
    cmd "overlap-hover 5 $((${size#*x} - 20))"; cmd "overlap-open close"; sleep 1
    # the moments they open and close (scans 40, 120 and 450 ms after each)
    for p in msgmenu rightmenu reactions chatmenu emoji hovercard participants dialog notify; do
      trans "$p" "chat-tr-$p-$tag"
    done
  fi
  # a group chat and a channel (full mode: mid-way and past the end; views mode: all the scroll states)
  if { [ "$mode" = full ] || [ "$mode" = views ]; } && ! late; then
    local gid chid how; how=$([ "$mode" = views ] && echo scroll || echo mid)
    # (a group chat, not a meeting's chat: those are @thread.v2 too, "19:meeting_...")
    gid=$(ask "(chatList.chats.find(c => c.id.endsWith('@thread.v2') && !c.id.startsWith('19:meeting_') && !c.isMeeting) || {}).id || ''" | tr -d '"')
    # (each scanned only once it's the chat on show: a view that didn't open it would scan the last one)
    opened() { [ -n "$1" ] && [ "$(ask "chatBackend.currentChatId" | tr -d '"')" = "$1" ] \
      || { echo "OVERLAP-SKIP $2: chat $1 didn't open" >> "$dir/skipped.txt"; return 1; }; }
    [ -n "$gid" ] && { view "chat:$gid" 6; opened "$gid" group && { scan "group-rest-$tag"; each_list "group-$tag" "$how"; }; }
    # (the test team's channel only, $OVERLAP_CHANNEL in $OVERLAP_TEAM ("OST test channel" in "OST
    # Test Team"; its first channel without that one): never the tenant's org-wide team, which real
    # people are in (agent-rules.md, 2026-12-14). 2026-12-17's re-sweep opened its General.)
    local jt jc; jt=$(printf '%s' "${OVERLAP_TEAM:-OST Test Team}" | python3 -c 'import json,sys; print(json.dumps(sys.stdin.read()))')
    jc=$(printf '%s' "${OVERLAP_CHANNEL:-OST test channel}" | python3 -c 'import json,sys; print(json.dumps(sys.stdin.read()))')
    chid=$(ask "(t => t ? ((t.channels.find(c => c.name === $jc) || t.channels[0]).id || '') : '')(JSON.parse(chatBackend.teamsJson || '[]').find(t => t.name === $jt && (t.channels || []).length))" | tr -d '"')
    if [ -n "$chid" ]; then view "chat:$chid" 7; opened "$chid" channel && { scan "channel-rest-$tag"; each_list "channel-$tag" "$how"; }
    else echo "OVERLAP-SKIP channel: no team named ${OVERLAP_TEAM:-OST Test Team} with channels" >> "$dir/skipped.txt"; fi
  fi
  # Settings: the nav and the pages
  if [ "$mode" != views ] && ! late; then
    view settings 4
    local keys k i=0
    keys=$(ask "window.settingsView.pages.map(p => p.key).join(' ')" | tr -d '"')
    # (scroll mode: General, Notifications and Privacy, by key; full mode: every page, the
    # first three through all the states)
    [ "$mode" = full ] || keys=$(for k in general notifications privacy; do grep -qw "$k" <<<"$keys" && echo "$k"; done)
    for k in $keys; do
      late && break
      i=$((i + 1))
      cmd "js (window.settingsView.page = '$k', 1)"; sleep 3
      scan "settings-$k-rest-$tag"
      if [ $i -le 3 ]; then each_list "settings-$k-$tag" "$([ "$mode" = full ] && echo full || echo scroll)"
      else each_list "settings-$k-$tag" mid; fi
    done
  fi
  if [ "$mode" = full ] && ! late; then
    for v in activity calendar teams calls onedrive; do
      late && break
      view "$v" 6; scan "$v-rest-$tag"; each_list "$v-$tag" mid
    done
  fi
  # app banners shown over the views (the field agent, 2026-12-17: the bottom status banner floats
  # over Settings' page): each on, the chat and Settings' General page scrolled under it, then off
  if [ "$mode" != views ] && ! late; then
    local kinds="status offline dnd note"
    [ "$mode" = full ] || kinds="status offline"
    for b in $kinds; do
      late && break
      local on off
      case $b in
        status) on="backend.statusText = 'OST overlap check: a status line over the view'"; off="backend.statusText = ''";;
        offline) on="backend.networkOffline = true"; off="backend.networkOffline = false";;
        dnd) on="window.dndBanner = true"; off="window.dndBanner = false";;
        note) on="(window.noteBannerText = 'OST overlap check: a note banner', window.noteBanner = true)"; off="window.noteBanner = false";;
      esac
      view "chat:$id" 4
      cmd "js ($on, 1)"; sleep 2
      ask "({ status: backend.statusText, offline: backend.networkOffline, banner: window.dndBanner + '/' + window.noteBanner })" >> "$dir/banners.txt"
      scan "banner-$b-chat-rest-$tag"
      each_list "banner-$b-chat-$tag" banner
      view settings 3; cmd "js (window.settingsView.page = 'general', 1)"; sleep 2
      scan "banner-$b-settings-rest-$tag"
      each_list "banner-$b-settings-$tag" banner
      cmd "js ($off, 1)"; sleep 2
    done
  fi
  # 4. the compositor's view, stripes behind OST
  if [ "$comp" = 1 ] && ! late; then
    # (no outlined pictures: their outlines would show in the desktop's shots)
    cmd "js (harness.overlapScanner ? harness.overlapScanner.marks = false : 0, 1)"
    view "chat:$id" 5
    local mx my
    read -r mx my _ < <(messages_list)
    shot rest
    if [ -n "${mx:-}" ]; then
      for st in start-over end-over; do cmd "overlap-scroll comp-$st-$tag {\"scroll\":{\"at\":[$mx,$my],\"to\":\"$st\"}}"; sleep 2; shot "$st"; done
      for k in 1 2 3; do cmd "overlap-scroll comp-flick$k-$tag {\"scroll\":{\"at\":[$mx,$my],\"to\":\"flick-end\",\"after\":100}}"; sleep 0.3; shot "flick$k"; sleep 1; done
    fi
    # (shots land somewhere in each opening and closing: spectacle takes ~0.5 s)
    for p in msgmenu chatmenu participants dialog; do
      for k in 1 2; do cmd "overlap-transition $p comp-tr-$p$k-$tag"; sleep 0.$((3 + 4 * k)); shot "tr-$p-$k"; sleep 2; done
      cmd "overlap-open close"; sleep 1
    done
    view settings 3; shot settings
  fi
  finish
}
finish() {
  cmd "js (Qt.quit(), 1)"
  local t=0
  while kill -0 "$pid" 2>/dev/null && [ $t -lt 20 ]; do sleep 1; t=$((t + 1)); done
  kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
  stripes_down
  local scans; scans=$(grep -a -c 'OVERLAP [a-zA-Z0-9_.-]* {' "$log" || true)
  printf '%s\t%s\t%s\t%s\n' "$theme" "$scale" "$scans" "$(grep -a -c 'OVERLAP-SKIP' "$log" || true)" >> "$out/runs.tsv"
  # one JSON file per scan, from the "OVERLAP <name> <json>" lines
  grep -a -o 'OVERLAP [a-zA-Z0-9_.-]* {.*}' "$log" | while read -r _ name json; do printf '%s\n' "$json" > "$dir/overlap-$name.json"; done
  pipe_check || status=1
  if [ "$cut" = 1 ]; then echo "translucency-sweep: the $tag run stopped at --until before its end" >&2; status=1; cut=0; fi
}
# The run's own check that its pipe works (written to $dir/pipe-check.txt): the alpha 0.85 test
# popup reported as a translucent surface, the opaque one not, and the alpha patch found by the
# window grab where the window's format has alpha (none where it has none). A missing report fails.
pipe_check() {
  grep -a -o 'OVERLAP-FIXTURE [a-z]* [0-9,]*' "$log" > "$dir/fixtures.txt" || true
  python3 - "$dir" "$tag" <<'PY' | tee "$dir/pipe-check.txt" >&2
import json, os, sys
d, tag = sys.argv[1], sys.argv[2]
def load(n):
    try:
        with open(os.path.join(d, f"overlap-{n}-{tag}.json")) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None
boxes = {}
for line in open(os.path.join(d, "fixtures.txt")):
    p = line.split()
    if len(p) == 3:
        boxes[p[1]] = [float(v) for v in p[2].split(",")]
def inside(f, box):
    a = f["a"]
    return box and a["x"] >= box[0] - 2 and a["y"] >= box[1] - 2 and a["x"] + a["w"] <= box[0] + box[2] + 2 and a["y"] + a["h"] <= box[1] + box[3] + 2
see = ("translucent surface", "without a background")
bad = []
t, o, a = load("fixture-translucent"), load("fixture-opaque"), load("fixture-alpha")
if not t:
    bad.append("no report for the alpha 0.85 test popup")
elif not any(f["kind"].startswith("translucent surface") and abs(f.get("alpha", 0) - 0.85) < 0.02 and inside(f, boxes.get("translucent")) for f in t["findings"]):
    bad.append("the alpha 0.85 test popup wasn't reported as a translucent surface")
if not o:
    bad.append("no report for the opaque test popup")
elif any(f["kind"].startswith(see) and inside(f, boxes.get("opaque")) for f in o["findings"]):
    bad.append("the opaque test popup was reported as see-through")
if not a or not a.get("windowAlpha"):
    bad.append("no window grab with the alpha patch (a harness without WindowTool.alphaScan?)")
else:
    w = a["windowAlpha"]
    has = (w.get("format") or {}).get("alphaBufferSize", 0) > 0
    if has and not w.get("below"):
        bad.append("the alpha patch wasn't found by the window grab, though the window's format has alpha")
    if not has and w.get("below"):
        bad.append("pixels below alpha 255 in a window whose format has none")
print("PIPE-CHECK " + tag + (" FAIL: " + "; ".join(bad) if bad else " ok"))
sys.exit(1 if bad else 0)
PY
}
[ -f "$out/runs.tsv" ] || printf 'theme\tscale\tscans\tskipped\n' > "$out/runs.tsv"
# QML's disk cache on, as the app runs, in a new folder of this sweep's (removed at the end): a
# cache from another build or another --qml folder is never read (TASK-1136).
qcache=$(mktemp -d "${TMPDIR:-/tmp}/ost-sweep-qmlcache.XXXXXX")
trap 'stripes_down; [ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$qcache"' EXIT
for theme in ${themes//,/ }; do
  if late; then echo "translucency-sweep: stopped at --until before $theme" >&2; status=1; break; fi
  run "$theme"
done
exit $status
