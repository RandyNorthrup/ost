<!-- SPDX-FileCopyrightText: Copyright the OST contributors -->
<!-- SPDX-License-Identifier: MIT -->
# Test infrastructure

Tools that make checks possible which no person needs to sit through: synthetic input through the
compositor, compositors other than the desktop's own, an overlap, clipping and translucency scan of
OST's live window, and devices a test machine lacks.

| tool | what it does |
|---|---|
| [overlap](#overlap-and-clipping-scan-test-harness-builds) | the overlap, clipping and translucency scan, its pixel checks and sweeps |
| [wlinject](#wlinject-input-through-the-compositor) | pointer and keyboard input through the compositor (Wayland virtual input) |
| [compositor-sandbox](#compositor-sandbox-headless-compositors-with-chosen-outputs) | headless sway, Hyprland, KWin or weston with the outputs you choose |
| [fidokey](fidokey/README.md) | a virtual FIDO2 security key the kernel sees as a USB HID key (passkeys, PIN, touch) |
| [pwcam](pwcam/README.md) | a PipeWire virtual camera for WSL, where there's no /dev/video |
| [notifycap](notifycap/README.md) | a notification server that records OST's desktop notifications on a bus that has none |
| [ostcast](ostcast/README.md) | a ScreenCast portal backend for WSLg, so OST's screen share runs there |
| [harness/ost-run-args.sh](harness/ost-run-args.sh) | starts OST with its arguments read from a file, one per line, so a live check's meeting subjects and harness values are never put into a shell command line |

## Overlap and clipping scan (test-harness builds)

The one detector is `desktop/qml/overlap_check.mjs` `findOverlaps` (TASK-0785, with the Calendar's
rules from TASK-0787), which the chat's and the Calendar's harness checks call too. It walks a
Qt Quick item tree in paint order and reports text over text (by glyph boxes), text or a picture
over a picture, an opaque fill painted over text or a picture, text past its box (no elide), past
the side of a list or past the window. Where an opaque fill painted between two items hides the
lower one over all of where they cross, only the fill's cover is reported: a flyout's name over the
message under the flyout isn't text over text (TASK-1197). Its options add the rules for whole-window scans:

| option | adds |
|---|---|
| `layers` | each popup in the window's Overlay is a layer of its own (pairs across layers aren't compared) |
| `cuts` | `text cut off` / `picture cut off`: content cut by a clipping parent that isn't a list, with the edges (`cut`) |
| `layouts` | `layout items overlap`: children of a Row, Column, Grid, Flow or Layout over each other |
| `windowHeight` | the top and foot of the window too, and `picture runs past the window` |
| `allow`, `allowed` | intended findings set apart with their reasons (`ALLOW`: badges on an avatar's or icon's corner; the Calendar's short tile cut at its right edge) |
| `opacity` | `translucent surface over text` / `over picture`: a fill painted over content it doesn't hold, in any layer (a popup's background over the chat too), below alpha 0.99 there, its colour's alpha (a gradient's least over that part) times its opacity and each ancestor's; `surface without a background over text` / `over picture`: a popup, an item laid over a list (a header bar, a pill, a fade) or a sticky item in a list with no fill where content shows under it; `text drawn past its list`: a list that doesn't clip draws its rows over what's beside it (as it overshoots) |
| `surfaces` (an array) | each such surface listed for the pixel checks: box, alpha, its own content, what's under it |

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
- `js <expr>` in an rc command file logs `RC js <json>` (the expression's value; needs
  `QML_XHR_ALLOW_FILE_READ=1`). It runs once, in a throwaway object made in the harness's context
  (TASK-0916). Builds from before that (all 0.6.x releases) evaluate it as a binding,
  which runs again whenever something it read changes: there put side effects (sending, opening a
  chat, making a window) only inside `Qt.callLater(() => …)` (on 2026-12-24 a `sendFirstMessages(…)`
  called straight from `js` on such a build sent every message twice). Either way, what the
  expression makes lives in the throwaway object's context and stops working when the command ends:
  to keep a window, load it through one of the harness's Loaders (`ccamTest.setSource(url, props)`).
- A sweep (a scan that cannot run logs `OVERLAP-SKIP`, and the sweep fails unless every planned
  scan left its report): `--overlap-test --overlap-views=chat,calendar --overlap-sizes=1280x800,1000x720
  --overlap-out=<dir> --theme=dark` scans each view at each size and quits.
- `overlap/overlap-sweep.sh --bin <harness ost-desktop> --out <dir> --profile <p>
  [--themes light,dark,highContrast] [--qml <dir>]` runs the sweep once per theme and writes one
  JSON report per scan and `summary.tsv`. With `--qml` a QML-only change runs on an existing
  harness binary (`OST_QML_DIR`). Hold the profile's account lock for the run.

Tests: `node --test desktop/tests/overlap_check.test.mjs` (the chat's, the Calendar's and the scan's
cases).

### Translucency (Randy 2026-12-16: "in the settings and the chats when you scroll a certain way")

The scan turns `opacity` on, and each report also carries `windowAlpha`: the window's own frame
grabbed right after the walk with its alpha kept (`WindowTool.alphaScan`, `src/native.cpp`
`ost_item_window_alpha`, saved as `overlap-<name>-window.png`): how many pixels are below alpha 255,
where (32 px cells), and the window's surface format. A compositor that blends an ARGB window over
what's behind it (Smithay's, on Randy's MacBook Air) shows the desktop through each such pixel;
`desktop/tests/window_opacity.test.mjs` checks statically that every window's colour is opaque but
the overlays listed there, and that nothing asks for an alpha buffer for every window.

- `overlap/bleed.py <report.json>` (or `--all <reports>`): the pixel half. For each listed surface,
  over the window's frame: edges in its background where content sits under it (its own content
  set aside; a solid fill has none: alpha 0.95 over black text is caught, 0.98 isn't), and seams,
  the two rows and columns of device pixels just inside each edge, which a fractional scale can
  leave at partial alpha. Prints SHOWS-THROUGH, SEAM and ALPHA lines; exit 1 when there are any.
- `overlap/seethrough.py <dir>`: the compositor's half, over KDE spectacle shots of OST's active
  window and of the monitor with a striped window kept behind OST (the window's own alpha, and the
  stripes' pure green in OST's window: the shots are ~0.5 s apart, so motion alone differs too), or
  a sandbox's grim shots with OST's window rectangle.
- `overlap/translucency-sweep.sh --bin <harness> --out <dir> --profile <p> [--themes ...]
  [--scale 1|1.25|1.5|2] [--mode full|scroll|views] [--compositor] [--chat <name>]`: one OST per theme,
  driven through `--rc-commands`: the pipe's own check (a test popup at alpha 0.85 and opaque, and
  a patch that writes alpha 0.5: the scan, bleed.py and the window grab must catch the first and the
  last), then every list on show (messages, chat list, Settings' nav and pages) at 0.25/0.5/0.75 of
  its range and 5-14 px further, mid-flick both ways and pulled past both ends; popups, panes and
  dialogs over the messages, each also 40, 120 and 450 ms after it opens and after it closes.
  Full and views modes also open a group chat (never a meeting's chat) and a channel of the test
  team only: `OVERLAP_CHANNEL` in `OVERLAP_TEAM` ("OST test channel" in "OST Test Team"), never the
  tenant's org-wide team.
  With `--sandbox <id>` OST runs inside a headless sway sandbox (`compositor-sandbox/sandbox.sh
  start sway --id <id> --out 2600x1600@0,0*2`) with the sandbox's own runtime dir and D-Bus and
  `OST_NO_KEYRING=1` (the profile signed in that way), away from the real screen and its pointer
  (a resting pointer opens hover bars and profile cards over what's scanned); the stripes are the
  outputs' background and each compositor shot is grim's with OST's window rectangle.
  The harness commands it uses: `overlap-scroll <name> <json>`, `overlap-lists`,
  `overlap-open <what>|close`, `overlap-transition <what> <name>`, `overlap-fixture
  translucent|opaque|alpha|none`, `overlap-hovercard fixture|close` (the people hover card with a
  made-up person, no account needed) and `overlap-hover <x> <y>|email` (the pointer resting on a
  window point or on the open hover card's email row: a move with no button, so hovered states
  follow; TASK-0877, a hovered row drawn as a black bar). Each run scans the made-up hover card with
  its email row hovered, and in full mode the chat title's.

Tests: `node --test desktop/tests/window_opacity.test.mjs`, `python3 -m unittest
tools/testinfra/overlap/test_bleed.py tools/testinfra/overlap/test_seethrough.py` (synthetic windows:
a popup at alpha 0.85 and 0.95 over text is caught, an opaque one isn't, a header's partial-alpha
last row is a seam at scale 1 and 1.25).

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

The sandbox's D-Bus session starts no services: a desktop portal, a keyring or the accessibility bus
answers `ServiceUnknown` there. A test that needs one starts the sandbox with `--services`; the
machine's own services then start on demand inside it, with the sandbox's runtime directory and
display but with your home directory (give `start` a `HOME` of its own if they mustn't write there).
`stop` ends whatever the bus started and unmounts what it mounted (a document portal's
`$XDG_RUNTIME_DIR/doc`) before anything is deleted, and exits 1 if a process or a mount stays; `start`
deletes nothing below a folder that still has a mount in it.

Self-test: `compositor-sandbox/sandbox.sh selftest sway` (and `kwin`, `hyprland`) starts a sandbox
with two outputs, injects a move, click, wheel, keys and text into `wev` and checks every event
arrived, plus a screenshot.
`compositor-sandbox/test_sandbox.py` tests the private bus and `stop` with a stand-in compositor and
a made-up caller's session (dbus-daemon only; its mount tests are skipped where there is no
unprivileged user namespace).
