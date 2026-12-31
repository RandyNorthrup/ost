#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# sandbox.sh: a headless Wayland compositor with outputs where you want them, for checking OST's
# windows, layer-shell banners and input on compositors other than the desktop's own, without
# touching the real screen. Nothing it starts is visible: it uses its own XDG_RUNTIME_DIR and its
# own D-Bus session bus, and renders to memory.
#
#   sandbox.sh start <sway|hyprland|kwin|weston> [--id ID] [--out WxH@X,Y[*S]]... [--xwayland] [--services]
#                    (--xwayland: X11 clients get the sandbox's own DISPLAY; without it none at all)
#        --services: the sandbox's bus starts the machine's own D-Bus services on demand (a desktop
#        portal, the accessibility bus Orca needs, a keyring): started inside the sandbox, with its
#        runtime directory and display, but with your home directory. Without it the bus starts
#        nothing, and a name nobody owns answers ServiceUnknown.
#        Outputs are created in the order given (Qt's first screen is the first one); default:
#        --out 1920x1080@0,0 --out 1920x1080@-1920,0 (the leftmost output is not the first).
#        *S is a scale, e.g. 1920x1080@0,0*1.5. KWin's virtual outputs all take the first --out's
#        size (positions and scales apply per output). weston gets one output (it has no layer
#        shell; use it for OST's no-layer-shell fallback). Prints the ID (default: the compositor name).
#   sandbox.sh env ID                  export lines for a shell: eval "$(sandbox.sh env ID)"
#   sandbox.sh run ID [--log F] -- CMD...   start CMD inside (background, own session); prints its pid
#   sandbox.sh outputs ID              name x y w h scale, in creation order
#   sandbox.sh windows ID              one JSON object per window: app_id, title, x, y, w, h, output, focused
#   sandbox.sh layers ID               layer-shell surfaces: namespace, layer, output, x, y, w, h (sway, hyprland)
#   sandbox.sh focus ID APP_ID         activate the window whose app_id/class is APP_ID
#   sandbox.sh to-output ID APP_ID OUT move that window to output OUT
#   sandbox.sh shot ID FILE.png [OUT]  screenshot of one output (default: the whole layout)
#   sandbox.sh input ID ARGS...        wlinject ARGS inside the sandbox (pointer/keys; see wlinject)
#   sandbox.sh stop ID                 stop everything this sandbox started (by recorded pid, and what
#                                      its bus started by the mark the bus gave it), then unmount what
#                                      they mounted in its runtime directory; exit 1 if any is left
#   sandbox.sh selftest [COMPOSITOR]   start, inject into an event viewer, check, stop
#
# Needs: sway (and grim) | Hyprland + sway (Hyprland runs nested in an invisible headless sway,
# since Hyprland 0.53 has no headless-only mode, and needs a GPU render node) | kwin_wayland
# (+ kscreen-doctor from libkscreen-bin, python3-dbus for shots) | weston; jq; wlinject built from
# ../wlinject (WLINJECT=path to override). State: ${XDG_STATE_HOME:-~/.local/state}/ost-sandbox/ID
set -euo pipefail
# nothing here may reach the caller's display: not the compositors, not the input holder, not
# kscreen-doctor or the clients (a Wayland client takes an inherited WAYLAND_SOCKET over
# WAYLAND_DISPLAY)
unset WAYLAND_SOCKET DISPLAY XAUTHORITY
here=$(cd "$(dirname "$0")" && pwd)
state_root=${XDG_STATE_HOME:-$HOME/.local/state}/ost-sandbox
WLINJECT=${WLINJECT:-$(command -v wlinject 2>/dev/null || echo "$HOME/.local/libexec/ost-testinfra/wlinject")}
[ -x "$WLINJECT" ] || WLINJECT=$here/../wlinject/out/wlinject

die() { echo "sandbox: $*" >&2; exit 1; }
sdir() { echo "$state_root/${1:?sandbox id}"; }
need_sandbox() { [ -f "$(sdir "$1")/env" ] || die "no sandbox '$1' (start one first)"; }
# shellcheck source=/dev/null
# the sandbox's environment, in place of the caller's display connections (a client must never
# reach the real desktop through an inherited DISPLAY or WAYLAND_SOCKET)
load() {
  need_sandbox "$1"
  unset WAYLAND_DISPLAY WAYLAND_SOCKET DISPLAY XAUTHORITY HYPRLAND_INSTANCE_SIGNATURE SWAYSOCK I3SOCK
  set -a; . "$(sdir "$1")/env"; set +a
}
wait_for() { local i; for i in $(seq "${2:-100}"); do eval "$1" && return 0; sleep 0.1; done; return 1; }  # CONDITION [tenths of a second]

# --out WxH@X,Y[*S] -> "W H X Y S"
parse_out() {
  [[ $1 =~ ^([0-9]+)x([0-9]+)@(-?[0-9]+),(-?[0-9]+)(\*([0-9.]+))?$ ]] || die "bad --out '$1' (want WxH@X,Y[*S])"
  echo "${BASH_REMATCH[1]} ${BASH_REMATCH[2]} ${BASH_REMATCH[3]} ${BASH_REMATCH[4]} ${BASH_REMATCH[6]:-1}"
}

start() {
  local comp=${1:?compositor}; shift
  local id=$comp xwl=0 services=0 outs=()
  while [ $# -gt 0 ]; do
    case $1 in
      --id) id=$2; shift 2;;
      --out) outs+=("$(parse_out "$2")"); shift 2;;
      --xwayland) xwl=1; shift;;
      --services) services=1; shift;;
      *) die "unknown option $1";;
    esac
  done
  [ ${#outs[@]} -gt 0 ] || outs=("1920 1080 0 0 1" "1920 1080 -1920 0 1")
  [[ $id =~ ^[A-Za-z0-9._-]+$ ]] || die "bad --id '$id' (letters, digits, . _ - only)"
  local d; d=$(sdir "$id")
  [ -f "$d/env" ] && die "sandbox '$id' exists; stop it first"
  # (what a start killed outright left running, by its records, before they're deleted)
  if [ -d "$d" ]; then cmd_stop "$id" >/dev/null 2>&1 || true; fi
  # never delete through a live mount: a document portal's (run/doc) shows the user's own files
  local left; left=$(mounts_under "$d"); [ -z "$left" ] || die "still mounted, so $d is left alone: $left"
  rm -rf --one-file-system "$d"; mkdir -p "$d/run"; chmod 700 "$d/run"
  # a start that fails part-way stops what it has launched so far (the bus, a host KWin, ...) and
  # drops its runtime link, so nothing outlives its records; disarmed once the env is written
  local prev_exit; prev_exit=$(trap -p EXIT)
  # shellcheck disable=SC2064
  trap "cmd_stop '$id' >/dev/null 2>&1 || true" EXIT
  # the sandbox's runtime directory goes by a short name (a link to $d/run): a Unix socket path
  # has 107 bytes at most, and Hyprland's lives under hypr/<61-character instance id>/
  local rbase=${XDG_RUNTIME_DIR:-/tmp}; [ -d "$rbase" ] && [ -w "$rbase" ] || rbase=/tmp
  local run; run="$rbase/sb-$(printf '%s' "$id" | md5sum | cut -c1-6)"
  [ -e "$run" ] && [ ! -L "$run" ] && die "$run exists and isn't a sandbox link"
  ln -sfn "$d/run" "$run"; echo "$run" > "$d/runlink"
  # private session bus, so nothing reaches the real desktop's notifications, portals or KWin. What
  # the bus starts inherits the bus's environment, so the bus gets the sandbox's own: with the
  # caller's, a document portal started here took /run/user/<uid>/doc from the real session's.
  local clean=(env -u WAYLAND_DISPLAY -u DISPLAY -u WAYLAND_SOCKET -u HYPRLAND_INSTANCE_SIGNATURE -u SWAYSOCK -u I3SOCK
               -u DBUS_SESSION_BUS_ADDRESS -u AT_SPI_BUS_ADDRESS XDG_RUNTIME_DIR="$run" XDG_SESSION_TYPE=wayland)
  local busconf=(--session)
  if [ $services = 0 ]; then no_services_conf > "$d/bus.conf"; busconf=(--config-file="$d/bus.conf"); fi
  # (the mark is how stop finds what the bus started: services leave the bus's process group)
  local mark; mark=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n'); echo "$mark" > "$d/bus.mark"
  "${clean[@]}" OST_SANDBOX_BUS="$mark" dbus-daemon "${busconf[@]}" --fork --nopidfile --print-pid=3 --print-address=4 \
    --address="unix:path=$run/bus" 3>"$d/dbus.pid" 4>"$d/dbus.addr"
  local bus; bus=$(head -1 "$d/dbus.addr")
  # with --xwayland the compositor opens an X display; the new socket tells which one
  local xbefore; xbefore=$(find /tmp/.X11-unix/ -maxdepth 1 -name "X*" -printf "%f\n" 2>/dev/null | sort || true)
  local base=("${clean[@]}" DBUS_SESSION_BUS_ADDRESS="$bus")
  local i n=${#outs[@]} w h x y s xarg=()
  [ $xwl = 1 ] && xarg=(--xwayland)
  case $comp in
    sway)
      : > "$d/sway.cfg"
      for i in $(seq 0 $((n - 1))); do read -r w h x y s <<<"${outs[$i]}"
        echo "output HEADLESS-$((i + 1)) mode ${w}x${h} position $x $y scale $s" >> "$d/sway.cfg"; done
      echo "xwayland $([ $xwl = 1 ] && echo enable || echo disable)" >> "$d/sway.cfg"
      # (hide_cursor takes a timeout in ms, 0 = never; "never" made sway draw its red "There are
      # errors in your config file" bar over the top output, into screenshots and overlap checks)
      echo "seat seat0 hide_cursor 0" >> "$d/sway.cfg"
      # (sway -C sets its backend up before it reads the config: headless, as below, and in a
      # runtime dir of its own, so the Wayland socket it makes on the way isn't the sandbox's)
      local vrun; vrun=$(mktemp -d "${TMPDIR:-/tmp}/sandbox-validate.XXXXXX")
      if ! "${base[@]}" XDG_RUNTIME_DIR="$vrun" WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS="$n" \
          WLR_RENDERER="${SANDBOX_RENDERER:-pixman}" WLR_LIBINPUT_NO_DEVICES=1 \
          sway -C -c "$d/sway.cfg" >"$d/sway-validate.log" 2>&1 || grep -q 'Error' "$d/sway-validate.log"; then
        rm -rf "$vrun"; cat "$d/sway-validate.log" >&2; die "sway rejects the sandbox's config"
      fi
      rm -rf "$vrun"
      "${base[@]}" WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS="$n" \
        WLR_RENDERER="${SANDBOX_RENDERER:-pixman}" WLR_LIBINPUT_NO_DEVICES=1 \
        setsid sway -c "$d/sway.cfg" >"$d/sway.log" 2>&1 < /dev/null &
      echo $! > "$d/sway.pid"
      wait_for "[ -S '$run/wayland-1' ]" || { cat "$d/sway.log" >&2; die "sway did not start"; }
      local sock; sock=$(find "$run/" -maxdepth 1 -name 'sway-ipc.*.sock' | head -1)
      printf 'WAYLAND_DISPLAY=wayland-1\nSWAYSOCK=%s\n' "$sock" > "$d/env.comp" ;;
    hyprland)
      # Hyprland 0.53 has no headless-only mode: it runs nested, as a client of an invisible
      # headless KWin (nested sway won't do: Hyprland wants xdg_wm_base 6, sway offers 5), and
      # its own headless outputs are the sandbox's; it needs a GPU render node
      "${base[@]}" QT_QPA_PLATFORM=offscreen setsid kwin_wayland --virtual --no-lockscreen --no-global-shortcuts \
        --socket wayland-1 --width 1280 --height 720 >"$d/kwin.log" 2>&1 < /dev/null &
      echo $! > "$d/kwin.pid"
      wait_for "[ -S '$run/wayland-1' ]" || { tail -20 "$d/kwin.log" >&2; die "Hyprland's host KWin did not start"; }
      { echo 'monitor=WAYLAND-1,disable'
        for i in $(seq 0 $((n - 1))); do read -r w h x y s <<<"${outs[$i]}"
          echo "monitor=HEADLESS-$((i + 2)),${w}x${h}@60,${x}x${y},$s"; done
        echo 'misc {'; echo '  disable_hyprland_logo = true'; echo '  disable_splash_rendering = true'; echo '}'
        echo "xwayland {"; echo "  enabled = $([ $xwl = 1 ] && echo true || echo false)"; echo "}"
        echo 'ecosystem {'; echo '  no_update_news = true'; echo '  no_donation_nag = true'; echo '}'
      } > "$d/hypr.conf"
      # (without XDG_SESSION_TYPE: with it, aquamarine opens a seat session and waits on the real seat)
      local hbase=(env -u XDG_SESSION_TYPE) a; for a in "${base[@]:1}"; do [ "$a" = XDG_SESSION_TYPE=wayland ] || hbase+=("$a"); done
      "${hbase[@]}" WAYLAND_DISPLAY=wayland-1 setsid Hyprland -c "$d/hypr.conf" >"$d/hypr.log" 2>&1 < /dev/null &
      echo $! > "$d/hypr.pid"
      # (nested in KWin, Hyprland waits for its host window's first configure: seconds, not tenths)
      wait_for "ls '$run'/hypr/*/.socket.sock >/dev/null 2>&1" 400 || { tail -20 "$d/hypr.log" >&2; die "Hyprland did not start"; }
      local sig; sig=$(basename "$(dirname "$(find "$run/hypr" -mindepth 2 -maxdepth 2 -name .socket.sock | head -1)")")
      wait_for "[ -S '$run/wayland-2' ]" || die "Hyprland's socket did not appear"
      printf 'WAYLAND_DISPLAY=wayland-2\nHYPRLAND_INSTANCE_SIGNATURE=%s\n' "$sig" > "$d/env.comp"
      for i in $(seq 0 $((n - 1))); do
        XDG_RUNTIME_DIR=$run HYPRLAND_INSTANCE_SIGNATURE=$sig hyprctl output create headless "HEADLESS-$((i + 2))" >/dev/null
      done ;;
    kwin)
      read -r w h x y s <<<"${outs[0]}"
      # KWIN_WAYLAND_NO_PERMISSION_CHECKS / KWIN_SCREENSHOT_NO_PERMISSION_CHECKS: this private KWin
      # lets wlinject (fake input) and spectacle in without .desktop entries
      "${base[@]}" KWIN_WAYLAND_NO_PERMISSION_CHECKS=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 KWIN_XKB_DEFAULT_KEYMAP=1 \
        QT_LOGGING_RULES="kwin_scripting.debug=true;js.debug=true;qml.debug=true" \
        QT_QPA_PLATFORM=offscreen setsid kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --socket wayland-1 \
        --width "$w" --height "$h" --output-count "$n" "${xarg[@]}" >"$d/kwin.log" 2>&1 < /dev/null &
      echo $! > "$d/kwin.pid"
      wait_for "[ -S '$run/wayland-1' ]" || { tail -20 "$d/kwin.log" >&2; die "kwin did not start"; }
      printf 'WAYLAND_DISPLAY=wayland-1\n' > "$d/env.comp"
      sleep 1
      # positions and scales through KWin's output management (kscreen-doctor), one setting per
      # call so one refusal doesn't drop the rest; KWin's virtual outputs all have the first
      # --out size (their only mode)
      if command -v kscreen-doctor >/dev/null; then
        # (KSCREEN_BACKEND_INPROCESS: its backend is otherwise a D-Bus service, which this bus may not start)
        local names; mapfile -t names < <(KSCREEN_BACKEND_INPROCESS=1 XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=wayland-1 DBUS_SESSION_BUS_ADDRESS=$bus kscreen-doctor -j 2>/dev/null | jq -r '.outputs | sort_by(.id) | .[].name')
        for i in $(seq 0 $((n - 1))); do read -r w h x y s <<<"${outs[$i]}"; local o=${names[$i]:-}
          [ -n "$o" ] || continue
          for setting in "output.$o.position.$x,$y" "output.$o.scale.$s"; do
            KSCREEN_BACKEND_INPROCESS=1 XDG_RUNTIME_DIR=$run WAYLAND_DISPLAY=wayland-1 DBUS_SESSION_BUS_ADDRESS=$bus kscreen-doctor "$setting" >>"$d/kwin.log" 2>&1 || echo "sandbox: kwin refused $setting" >&2
          done
        done
      else
        echo "sandbox: kscreen-doctor (libkscreen-bin) missing: KWin's outputs keep their default placement" >&2
      fi ;;
    weston)
      read -r w h x y s <<<"${outs[0]}"
      "${base[@]}" setsid weston --backend=headless --renderer=pixman --socket=wayland-1 --width="$w" --height="$h" \
        "${xarg[@]}" >"$d/weston.log" 2>&1 < /dev/null &
      echo $! > "$d/weston.pid"
      wait_for "[ -S '$run/wayland-1' ]" || { tail -20 "$d/weston.log" >&2; die "weston did not start"; }
      printf 'WAYLAND_DISPLAY=wayland-1\n' > "$d/env.comp" ;;
    *) die "unknown compositor '$comp' (sway, hyprland, kwin, weston)";;
  esac
  # a standing virtual pointer and keyboard, so the seat offers both before any client starts
  if [ "$comp" != weston ]; then
    # shellcheck source=/dev/null
    (unset WAYLAND_DISPLAY HYPRLAND_INSTANCE_SIGNATURE SWAYSOCK; set -a; . "$d/env.comp"; XDG_RUNTIME_DIR=$run DBUS_SESSION_BUS_ADDRESS=$bus setsid "$WLINJECT" --quiet --hold >"$d/hold.log" 2>&1 < /dev/null & echo $! > "$d/hold.pid")
    wait_for "grep -q holding '$d/hold.log'" || { cat "$d/hold.log" >&2; die "wlinject --hold did not start"; }
  fi
  local xdisp=""
  if [ $xwl = 1 ]; then
    for i in $(seq 50); do
      xdisp=$(comm -13 <(printf '%s\n' "$xbefore") <(find /tmp/.X11-unix/ -maxdepth 1 -name "X*" -printf "%f\n" 2>/dev/null | sort) | sed -n 's/^X\([0-9]*\)$/\1/p' | head -1)
      [ -n "$xdisp" ] && break; sleep 0.1
    done
    [ -n "$xdisp" ] && echo "DISPLAY=:$xdisp" >> "$d/env.comp" || echo "sandbox: --xwayland, but no X display appeared (see the compositor log in $d; under WSLg /tmp/.X11-unix lacks the sticky bit wlroots requires); X11 clients get no DISPLAY" >&2
  fi
  # services started from now on get the sandbox's display (the bus was started before it had one)
  if [ $services = 1 ]; then
    local vars; mapfile -t vars < "$d/env.comp"
    "${base[@]}" dbus-update-activation-environment "${vars[@]}" XDG_SESSION_TYPE=wayland >"$d/activation.log" 2>&1 \
      || { cat "$d/activation.log" >&2; die "the bus did not take the sandbox's display"; }
  fi
  { echo "SANDBOX_ID=$id"; echo "SANDBOX_COMPOSITOR=$comp"; echo "XDG_RUNTIME_DIR=$run"
    echo "DBUS_SESSION_BUS_ADDRESS=$bus"; echo "XDG_SESSION_TYPE=wayland"; echo "QT_QPA_PLATFORM=wayland"
    cat "$d/env.comp"; } > "$d/env"
  if [ -n "$prev_exit" ]; then eval "$prev_exit"; else trap - EXIT; fi
  echo "$id"
}

# for eval "$(sandbox.sh env ID)": first drop the caller's display connections (a Wayland client
# takes an inherited WAYLAND_SOCKET over WAYLAND_DISPLAY), then the sandbox's own, DISPLAY included
# when it has Xwayland
cmd_env() {
  need_sandbox "$1"
  echo "unset WAYLAND_SOCKET WAYLAND_DISPLAY DISPLAY XAUTHORITY HYPRLAND_INSTANCE_SIGNATURE SWAYSOCK I3SOCK"
  sed 's/^/export /' "$(sdir "$1")/env"
}

cmd_run() {
  local id=$1; shift; local log; log=$(sdir "$id")/client-$(date +%s%N).log
  [ "${1:-}" = --log ] && { log=$2; shift 2; }
  [ "${1:-}" = -- ] && shift
  load "$id"
  setsid "$@" >"$log" 2>&1 < /dev/null &
  local pid=$!; echo "$pid" >> "$(sdir "$id")/clients.pid"; echo "$pid"
}

cmd_outputs() {
  load "$1"
  case $SANDBOX_COMPOSITOR in
    sway) swaymsg -t get_outputs -r | jq -r '.[] | "\(.name) \(.rect.x) \(.rect.y) \(.rect.width) \(.rect.height) \(.scale)"';;
    hyprland) hyprctl monitors -j | jq -r '.[] | "\(.name) \(.x) \(.y) \((.width/.scale)|floor) \((.height/.scale)|floor) \(.scale)"';;
    *) "$WLINJECT" --quiet outputs | sed 's/^output //';;
  esac
}

kwin_script() { # run a KWin script in the sandbox's KWin, print its tagged output lines
  local d; d=$(sdir "$1"); local js=$2 tag="sbx$RANDOM$RANDOM"
  local f="$d/kwin-$tag.js"; printf '%s\n' "${js//__TAG__/$tag}" > "$f"
  local idn; idn=$(dbus-send --session --print-reply=literal --dest=org.kde.KWin /Scripting org.kde.kwin.Scripting.loadScript string:"$f" string:"$tag" | awk '{print $2}')
  # wait for run's reply and for the script's output before unloading it (an early unload can
  # stop it before it prints)
  dbus-send --session --print-reply --dest=org.kde.KWin "/Scripting/Script$idn" org.kde.kwin.Script.run >/dev/null 2>&1 || true
  local i; for i in $(seq 20); do grep -a -q "$tag " "$d/kwin.log" && break; sleep 0.1; done
  sleep 0.2
  grep -a "$tag " "$d/kwin.log" | sed "s/.*$tag //"
  dbus-send --session --dest=org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript string:"$tag" >/dev/null 2>&1 || true
  rm -f "$f"
}

cmd_windows() {
  load "$1"
  case $SANDBOX_COMPOSITOR in
    sway) swaymsg -t get_tree -r | jq -c '.nodes[] | .name as $out | .. | objects | select((.type=="con" or .type=="floating_con") and (.pid != null))
            | {app_id: (.app_id // .window_properties.class), title: .name, x: .rect.x, y: .rect.y, w: .rect.width, h: .rect.height, output: $out, focused: .focused}';;
    hyprland) hyprctl clients -j | jq -c --argjson mons "$(hyprctl monitors -j)" '.[] | . as $c | {app_id: .class, title: .title, x: .at[0], y: .at[1], w: .size[0], h: .size[1],
            output: ($mons[] | select(.id == $c.monitor) | .name), focused: (.focusHistoryID == 0)}';;
    kwin) kwin_script "$1" 'for (const w of workspace.windowList()) { if (!w.normalWindow && !w.dialog) continue; const g = w.frameGeometry;
            print("__TAG__ " + JSON.stringify({app_id: w.resourceClass, title: w.caption, x: g.x, y: g.y, w: g.width, h: g.height, output: w.output ? w.output.name : null, focused: workspace.activeWindow === w})); }';;
    *) die "windows: not supported on $SANDBOX_COMPOSITOR";;
  esac
}

cmd_layers() {
  load "$1"
  case $SANDBOX_COMPOSITOR in
    sway) swaymsg -t get_outputs -r >/dev/null; swaymsg -t get_tree -r | jq -c '.. | objects | select(.type? == "layer_surface")' 2>/dev/null
          # sway's tree has no layer surfaces; read them from the log of `swaymsg -t get_outputs` is not possible either
          ;;
    hyprland) hyprctl layers -j | jq -c 'to_entries[] | .key as $out | .value.levels | to_entries[] | .key as $lvl | .value[]
            | {namespace: .namespace, layer: ($lvl|tonumber), output: $out, x: .x, y: .y, w: .w, h: .h}';;
    kwin) kwin_script "$1" 'for (const w of workspace.windowList()) { if (!w.dock && !w.notification && !w.criticalNotification && !w.onScreenDisplay && !w.specialWindow) continue; const g = w.frameGeometry;
            print("__TAG__ " + JSON.stringify({namespace: w.resourceClass, caption: w.caption, output: w.output ? w.output.name : null, x: g.x, y: g.y, w: g.width, h: g.height})); }';;
    *) die "layers: not supported on $SANDBOX_COMPOSITOR";;
  esac
}

cmd_focus() {
  load "$1"
  case $SANDBOX_COMPOSITOR in
    sway) swaymsg "[app_id=\"^$2\$\"] focus" >/dev/null 2>&1 || swaymsg "[class=\"^$2\$\"] focus" >/dev/null;;
    hyprland) hyprctl dispatch focuswindow "class:^($2)\$" >/dev/null;;
    kwin) kwin_script "$1" "for (const w of workspace.windowList()) if (w.resourceClass == '$2') { workspace.activeWindow = w; print('__TAG__ ok'); break; }";;
    *) die "focus: not supported on $SANDBOX_COMPOSITOR";;
  esac
}

cmd_to_output() {
  load "$1"
  case $SANDBOX_COMPOSITOR in
    sway) swaymsg "[app_id=\"^$2\$\"] move container to output $3" >/dev/null 2>&1 || swaymsg "[class=\"^$2\$\"] move container to output $3" >/dev/null;;
    hyprland) hyprctl dispatch focuswindow "class:^($2)\$" >/dev/null; hyprctl dispatch movewindow "mon:$3" >/dev/null;;
    kwin) kwin_script "$1" "const o = workspace.screens.find(s => s.name == '$3'); for (const w of workspace.windowList()) if (w.resourceClass == '$2' && o) { workspace.sendClientToScreen(w, o); print('__TAG__ ok'); }";;
    *) die "to-output: not supported on $SANDBOX_COMPOSITOR";;
  esac
}

cmd_shot() {
  load "$1"; local f=$2 out=${3:-}
  case $SANDBOX_COMPOSITOR in
    sway|hyprland) if [ -n "$out" ]; then grim -o "$out" "$f"; else grim "$f"; fi;;
    kwin) timeout 20 python3 "$here/kwin-shot.py" "$f" "$out" >/dev/null || die "kwin-shot failed or timed out: KWin's ScreenShot2 (its screenshot effect needs a GPU renderer; python3-dbus)";;
    *) die "shot: not supported on $SANDBOX_COMPOSITOR";;
  esac
  [ -s "$f" ] || die "no screenshot written"; echo "$f"
}

cmd_input() { local id=$1; shift; load "$id"; "$WLINJECT" "$@"; }

# signal the process group a recorded pid leads (everything the sandbox starts runs under setsid,
# so a client's children share its group), and the pid itself; only plain pids above 1
signal_group() {
  local sig=$1 p=$2
  [[ $p =~ ^[0-9]+$ ]] && [ "$p" -gt 1 ] || return 0
  kill "-$sig" -- "-$p" 2>/dev/null || true
  kill "-$sig" "$p" 2>/dev/null || true
}

# a session bus that starts no services: no service directories at all
no_services_conf() {
  cat <<'EOF'
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-BUS Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=/tmp</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
EOF
}

# the pids that carry this sandbox's bus mark: the bus itself and everything it started
marked() {
  local mark; mark=$(cat "$1/bus.mark" 2>/dev/null) || return 0
  [[ $mark =~ ^[0-9a-f]{32}$ ]] || return 0
  # (grep's own errors: other users' processes, and ones that ended meanwhile)
  { grep -lzxF "OST_SANDBOX_BUS=$mark" /proc/[0-9]*/environ 2>/dev/null || true; } | cut -d/ -f3
}

# the mount points inside a directory, deepest first
mounts_under() {
  local r; r=$(realpath -e -- "$1" 2>/dev/null) || return 0
  R="$r/" awk '{ m = $5; gsub(/\\040/, " ", m); gsub(/\\011/, "\t", m); gsub(/\\012/, "\n", m); gsub(/\\134/, "\\", m)
                if (index(m, ENVIRON["R"]) == 1) print length(m) " " m }' /proc/self/mountinfo | sort -rn | cut -d' ' -f2-
}

# ends what the bus started and takes their mounts down; 1 if a process or a mount is left
stop_services() {
  local d=$1 p m sig i left
  for sig in TERM KILL; do
    for p in $(marked "$d"); do kill "-$sig" "$p" 2>/dev/null || true; done
    for i in $(seq 30); do [ -n "$(marked "$d")" ] || break; sleep 0.1; done
  done
  while read -r m; do
    [ -n "$m" ] || continue
    fusermount3 -u -- "$m" 2>/dev/null || fusermount -u -- "$m" 2>/dev/null || umount -- "$m" 2>/dev/null \
      || fusermount3 -uz -- "$m" 2>/dev/null || umount -l -- "$m" 2>/dev/null || true
  done < <(mounts_under "$d")
  left=$(marked "$d" | tr '\n' ' ')$(mounts_under "$d" | tr '\n' ' ')
  [ -z "$left" ] || { echo "sandbox: still there after stop: $left" >&2; return 1; }
}

cmd_stop() {
  local d; d=$(sdir "$1"); [ -d "$d" ] || die "no sandbox '$1'"
  local f p
  for f in clients hold hypr sway kwin weston; do
    [ -f "$d/$f.pid" ] || continue
    while read -r p; do signal_group TERM "$p"; done < "$d/$f.pid"
  done
  sleep 0.5
  for f in clients hold hypr sway kwin weston; do
    [ -f "$d/$f.pid" ] || continue
    while read -r p; do signal_group KILL "$p"; done < "$d/$f.pid"
  done
  [ -f "$d/dbus.pid" ] && kill "$(head -1 "$d/dbus.pid")" 2>/dev/null || true
  local rc=0; stop_services "$d" || rc=1
  if [ -f "$d/runlink" ]; then local l; l=$(cat "$d/runlink"); [ -L "$l" ] && rm -f "$l"; fi
  rm -f "$d/env"
  [ $rc = 0 ] || return 1
  echo "stopped $1 (logs kept in $d)"
}

selftest() {
  local comp=${1:-sway}; SELFTEST_ID="selftest-$comp-$$"; local id=$SELFTEST_ID
  command -v wev >/dev/null || die "selftest needs wev (apt install wev)"
  trap 'cmd_stop "$SELFTEST_ID" >/dev/null 2>&1 || true' EXIT
  # a start whose compositor fails leaves no bus, process or runtime link behind
  local shim; shim=$(mktemp -d)
  local bin; case $comp in hyprland|kwin) bin=kwin_wayland;; *) bin=$comp;; esac
  printf '#!/bin/sh\nexit 1\n' > "$shim/$bin"; chmod +x "$shim/$bin"
  if PATH="$shim:$PATH" "$0" start "$comp" --id "$id-fail" >/dev/null 2>&1; then echo "  FAIL a failing compositor still started"; rm -rf "$shim"; exit 1; fi
  local fd; fd=$(sdir "$id-fail")
  if kill -0 "$(head -1 "$fd/dbus.pid" 2>/dev/null || echo 0)" 2>/dev/null || [ -L "$(cat "$fd/runlink" 2>/dev/null || echo /nonexistent)" ]; then
    echo "  FAIL a failed start left its bus or runtime link"; kill "$(head -1 "$fd/dbus.pid")" 2>/dev/null; rm -rf "$shim"; exit 1
  fi
  echo "  ok   a failed start cleans up after itself"; rm -rf --one-file-system "$shim" "$fd"
  start "$comp" --id "$id" --out 1280x720@0,0 --out 1024x768@-1024,0 >/dev/null
  local d; d=$(sdir "$id")
  echo "outputs:"; cmd_outputs "$id" | sed 's/^/  /'
  cmd_run "$id" --log "$d/wev.log" -- stdbuf -oL wev >/dev/null
  wait_for "cmd_windows '$id' 2>/dev/null | grep -q wev" || die "wev's window did not appear"
  local win; win=$(cmd_windows "$id" | grep wev | head -1); echo "window: $win"
  local x y w h; x=$(jq -r .x <<<"$win"); y=$(jq -r .y <<<"$win"); w=$(jq -r .w <<<"$win"); h=$(jq -r .h <<<"$win")
  local cx=$((x + w / 2)) cy=$((y + h / 2))
  cmd_input "$id" --quiet move "$cx" "$cy" click wheel 1 key ctrl+a type 'Hi!' key Escape
  sleep 1
  local ok=1 checks=("wl_pointer.*enter" "button: 272 \\(left\\), state: 1" "wl_pointer.*axis" "sym: Control_L" "sym: a " "sym: H " "sym: i " "sym: exclam" "sym: Escape")
  for c in "${checks[@]}"; do
    if grep -E -q "$c" "$d/wev.log"; then echo "  ok   $c"; else echo "  FAIL $c"; ok=0; fi
  done
  # the pointer lands where it was sent: wev prints surface-local coordinates on enter/motion
  # (the coordinates end with a newline: without one, read reports EOF and set -e ends the test)
  local lx="" ly=""; read -r lx ly < <(grep -E -o "x, y: [0-9.]+, [0-9.]+" "$d/wev.log" | tail -1 | grep -E -o "[0-9.]+" | tr '\n' ' '; echo) || true
  echo "  pointer at surface ${lx:-?},${ly:-?} (sent window centre $((w / 2)),$((h / 2)))"
  if [ "$comp" != weston ]; then
    local shot="$d/selftest.png"
    if (trap - EXIT; cmd_shot "$id" "$shot" >/dev/null 2>"$d/shot.err"); then echo "  ok   screenshot $(file -b "$shot" | cut -d, -f1-2)"
    elif [ "$comp" = kwin ] && grep -q "ScreenShot2" "$d/shot.err"; then echo "  skip screenshot (this KWin's ScreenShot2 is missing or hangs: its screenshot effect needs a GPU renderer)"
    else echo "  FAIL screenshot: $(tail -1 "$d/shot.err")"; ok=0; fi
  fi
  if [ $ok = 1 ]; then echo "SELFTEST PASS ($comp)"; else echo "SELFTEST FAIL ($comp); wev log: $d/wev.log"; return 1; fi
}

case ${1:-} in
  start) shift; start "$@";;
  env) cmd_env "${2:?id}";;
  run) shift; cmd_run "$@";;
  outputs) cmd_outputs "${2:?id}";;
  windows) cmd_windows "${2:?id}";;
  layers) cmd_layers "${2:?id}";;
  focus) cmd_focus "${2:?id}" "${3:?app_id}";;
  to-output) cmd_to_output "${2:?id}" "${3:?app_id}" "${4:?output}";;
  shot) cmd_shot "${2:?id}" "${3:?file}" "${4:-}";;
  input) shift; cmd_input "$@";;
  stop) cmd_stop "${2:?id}";;
  selftest) selftest "${2:-sway}";;
  *) sed -n '2,32p' "$0"; exit 2;;
esac
