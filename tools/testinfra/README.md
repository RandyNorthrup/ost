<!-- SPDX-FileCopyrightText: Copyright the OST contributors -->
<!-- SPDX-License-Identifier: MIT -->
# Test infrastructure

Tools that make checks possible which no person needs to sit through: synthetic input through the
compositor, compositors other than the desktop's own, and an overlap and clipping scan of OST's
live window.

## Overlap and clipping scan (test-harness builds)

The one detector is `desktop/qml/overlap_check.mjs` `findOverlaps` (TASK-0785, with the Calendar's
rules from TASK-0787), which the chat's and the Calendar's harness checks call too. It walks a
Qt Quick item tree in paint order and reports text over text (by glyph boxes), text or a picture
over a picture, an opaque fill painted over text or a picture, text past its box (no elide), past
the side of a list or past the window. Its options add the rules for whole-window scans:

| option | adds |
|---|---|
| `layers` | each popup in the window's Overlay is a layer of its own (pairs across layers aren't compared) |
| `cuts` | `text cut off` / `picture cut off`: content cut by a clipping parent that isn't a list, with the edges (`cut`) |
| `layouts` | `layout items overlap`: children of a Row, Column, Grid, Flow or Layout over each other |
| `windowHeight` | the top and foot of the window too, and `picture runs past the window` |
| `allow`, `allowed` | intended findings set apart with their reasons (`ALLOW`: badges on an avatar's or icon's corner; the Calendar's short tile cut at its right edge) |

Lists cut at their scroll axes only (a vertical list's top and foot, a horizontal one's sides). An
Image with no picture loaded and a text field's scrolled text paint nothing beyond what's shown,
and rectangles are mapped to window pixels, so an app zoom is measured right.

`desktop/qml/OverlapScan.qml` is the harness's report layer: it runs findOverlaps over the whole
window with those options and logs one `OVERLAP <name> <json>` line (findings with window
rectangles, item types, the nearest QML type they're in, texts, severity; counts by kind; the
allowed ones with reasons). With `--overlap-out=<dir>` (or `--shots=`) it also saves
`overlap-<name>.png` and `overlap-<name>-marked.png` (errors outlined magenta, warnings orange).

- In an rc or tl command file (`--rc-commands=`, `--tl-commands=`): `overlap <name> [json options]`,
  `size <W>x<H>`, `view <app>|chat:<id>|chat-unnamed[:<id>]`.
- A sweep (a scan that cannot run logs `OVERLAP-SKIP`, and the sweep fails unless every planned
  scan left its report): `--overlap-test --overlap-views=chat,calendar --overlap-sizes=1280x800,1000x720
  --overlap-out=<dir> --theme=dark` scans each view at each size and quits.
- `overlap/overlap-sweep.sh --bin <harness ost-desktop> --out <dir> --profile <p>
  [--themes light,dark,highContrast] [--qml <dir>]` runs the sweep once per theme and writes one
  JSON report per scan and `summary.tsv`. With `--qml` a QML-only change runs on an existing
  harness binary (`OST_QML_DIR`). Hold the profile's account lock for the run.

Tests: `node --test desktop/tests/overlap_check.test.mjs` (the chat's, the Calendar's and the scan's
cases).

## wlinject: input through the compositor

`wlinject/` is a small Wayland client that injects pointer and keyboard input the way real input
arrives. On KWin it uses `org_kde_kwin_fake_input` (absolute global coordinates; `install.sh`
registers the `.desktop` entry KWin requires before it hands that interface out); on sway, Hyprland
and other wlroots compositors, the virtual pointer and keyboard protocols.

```
wlinject/build.sh && wlinject/install.sh wlinject/out/wlinject
wlinject move 900 500 click              # global logical coordinates
wlinject key ctrl+alt+t type 'Hello' key Escape
wlinject move 200 200 down move 400 300 up   # a drag (down/up take an optional button name)
wlinject move 40 60 stamp clicked click  # "stamp" prints CLOCK_REALTIME/MONOTONIC ns for timing
wlinject outputs
```

## compositor-sandbox: headless compositors with chosen outputs

`compositor-sandbox/sandbox.sh start <sway|hyprland|kwin|weston> --out 1920x1080@0,0 --out
1920x1080@-1920,0` starts a compositor that renders to memory (own runtime directory and D-Bus
session; nothing appears on the real screen). Then `run <id> -- <cmd>` starts a client inside,
`windows`, `layers`, `focus`, `to-output`, `shot <file> [output]` and `input <wlinject args>` drive
and inspect it, and `stop <id>` ends it. Hyprland runs nested in an invisible headless KWin (0.53 has
no headless-only mode) and needs a GPU render node. KWin (`kwin_wayland --virtual`) gives every
output the first `--out`'s size (positions and scales apply per output, normalised so the
leftmost starts at 0); its screenshots go through `kwin-shot.py` (ScreenShot2, which needs a GPU
renderer: on a software-rendered KWin the self-test skips the screenshot). Clients started with
`run` never inherit the caller's `DISPLAY` or `WAYLAND_SOCKET`; with `--xwayland` they get the
sandbox's own X display (wlroots needs a sticky `/tmp/.X11-unix`, which WSLg's isn't).

Self-test: `compositor-sandbox/sandbox.sh selftest sway` (and `kwin`, `hyprland`) starts a sandbox
with two outputs, injects a move, click, wheel, keys and text into `wev` and checks every event
arrived, plus a screenshot.
