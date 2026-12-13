<!-- SPDX-FileCopyrightText: Copyright the OST contributors -->
<!-- SPDX-License-Identifier: MIT -->
# Test infrastructure

Tools that make checks possible which no person needs to sit through: synthetic input through the
compositor, compositors other than the desktop's own, and an overlap and clipping scan of OST's
live window.

## Overlap and clipping scan (test-harness builds)

`desktop/qml/OverlapScan.qml` walks the main window's live item tree in paint order (popups in the
window's Overlay included, each its own layer). `desktop/qml/overlap_scan.mjs` then reports:

| kind | what |
|---|---|
| `overlap` | text, icons, pictures or inputs drawn over each other |
| `text-overflow` / `text-clipped` | text wider or taller than its box (no elide), spilling out or cut by its own clip |
| `clipped` | content cut off by a clipping parent (scroll viewports excepted) |
| `cover` | a painted rectangle cutting across content (a background that contains it is fine) |
| `layout-overlap` | children of a Row, Column, Grid, Flow or Layout that overlap |
| `offscreen` | content partly outside the window |

Intended overlaps are listed with their reasons in the report's `allowed`: presence badges on
avatars and count badges on icon corners (built-in rules), plus `ALLOW` in overlap_scan.mjs.

Each scan logs one `OVERLAP <name> <json>` line: findings with window rectangles, item paths
(QML types), objectNames, texts and details. With `--overlap-out=<dir>` (or `--shots=`) it also
saves `overlap-<name>.png` and `overlap-<name>-marked.png` (errors outlined magenta, warnings orange).

- In an rc or tl command file (`--rc-commands=`, `--tl-commands=`): `overlap <name> [json options]`,
  `size <W>x<H>`, `view <app>`. Options: `tol`, `reportElided`, `reportOffscreen`, `dump` (also logs
  the item snapshot as `OVERLAPSNAP`, for offline analysis with overlap_scan.mjs).
- A sweep (a scan that cannot run logs `OVERLAP-SKIP`, and the sweep fails unless every planned
  scan left its report): `--overlap-test --overlap-views=chat,calendar --overlap-sizes=1280x800,1000x720
  --overlap-out=<dir> --theme=dark` scans each view at each size and quits.
- `overlap/overlap-sweep.sh --bin <harness ost-desktop> --out <dir> --profile <p>
  [--themes light,dark,highContrast] [--qml <dir>]` runs the sweep once per theme and writes one
  JSON report per scan and `summary.tsv`. With `--qml` a QML-only change runs on an existing
  harness binary (`OST_QML_DIR`). Hold the profile's account lock for the run.

Self-test: `node --test desktop/tests/overlap_scan.test.mjs`.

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
and inspect it, and `stop <id>` ends it. Hyprland runs nested in an invisible headless sway (0.53 has
no headless-only mode) and needs a GPU render node. KWin (`kwin_wayland --virtual`) gives every
output the first `--out`'s size (positions and scales apply per output, normalised so the
leftmost starts at 0); its screenshots go through `kwin-shot.py` (ScreenShot2, which needs a GPU
renderer: on a software-rendered KWin the self-test skips the screenshot). Clients started with
`run` never inherit the caller's `DISPLAY` or `WAYLAND_SOCKET`; with `--xwayland` they get the
sandbox's own X display (wlroots needs a sticky `/tmp/.X11-unix`, which WSLg's isn't).

Self-test: `compositor-sandbox/sandbox.sh selftest sway` (and `kwin`, `hyprland`) starts a sandbox
with two outputs, injects a move, click, wheel, keys and text into `wev` and checks every event
arrived, plus a screenshot.
