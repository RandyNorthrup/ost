# Test coverage

OST's target is **80% of statements** in the Rust code (CONTRIBUTING.md,
"Test"; the OpenSSF Best Practices silver criterion
`test_statement_coverage80`).

## How it's measured

The [Coverage workflow](../../.github/workflows/coverage.yml) runs the unit
tests of the engine (`teams-cli`), the desktop backend (`ost-desktop`) and
the video effects (`ost-vfx`) under
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov), with the
features CI tests (`teams-cli/audio,video,screencast`), in the same Ubuntu
26.04 container and distribution Rust as CI. Statement coverage is
llvm-cov's **line** coverage: the share of source lines with code that ran
at least once. Like every cargo-llvm-cov report, the count includes the
`#[cfg(test)]` modules compiled into the crates.

It runs on every push to `main`, every Monday, by hand, and on pull
requests that change the workflow. The run's summary has the totals and a
per-file table; the `coverage-lcov` artifact has `lcov.info` for editors and
other tools.

**The floor.** The run fails when line coverage is below
`COVERAGE_FLOOR` in the workflow. Raise the floor as coverage grows; never
lower it to make a run pass: add tests instead.

Run it locally (it needs `llvm-cov`/`llvm-profdata` matching rustc's LLVM;
on Ubuntu 26.04 that's the `llvm-21` package):

```bash
LLVM_COV=/usr/bin/llvm-cov-21 LLVM_PROFDATA=/usr/bin/llvm-profdata-21 \
cargo llvm-cov --lib --bins -p teams-cli -p ost-desktop -p ost-vfx \
  --features teams-cli/audio,teams-cli/video,teams-cli/screencast --summary-only
```

## Testing network code

Most of the engine talks to Microsoft's services. Its tests run the real
request code against a local HTTPS server instead
([`src/test_support.rs`](../../src/test_support.rs), test builds only):

- `MockServer::start()` starts a server with its own certificate authority
  and points the test thread's shared HTTP clients
  (`token_hosts::http_client`, `transfer_client`, `plain_client`) at it.
  They keep every production setting (https only, the redirect policy, the
  timeouts) but resolve every host to the server and trust only its
  authority, which signs a certificate for whatever host is asked for.
- `server.sign_in()` gives the thread a signed-in test configuration in
  place of the user's profile and keyring (`Config::shared`/`load` return
  it, `Config::save` replaces it) and returns a `TeamsClient` over it.
- Routes answer by method and URL prefix (`server.json`, `server.on`,
  `server.sequence`); unmatched requests get a 404 naming them.
  `server.requests()` returns what was sent (method, URL, headers, body)
  for the test to check.

Tests that use it run on one thread (plain `#[tokio::test]`). Nothing they
do reaches the network, the keyring or the real configuration.

## Left out of the measurement

Only code that can't run in CI is left out: it needs hardware (cameras,
audio devices, HID telephony headsets, Bluetooth), a desktop portal, a live
Microsoft service, or the Qt thread of the running app with a signed-in
account. CI's distribution Rust has no `#[coverage(off)]`, so these are
whole files, matched by `COVERAGE_IGNORE` in the workflow. Whatever in them
can run without the device (parsers, state) is still tested; the lines
those tests reach just don't count.

**Both figures are reported.** Every Coverage run prints line coverage with
these files left out (the figure the floor applies to) and with nothing
left out, side by side in the run's summary. Quote both.

| File | Lines (llvm-cov) | Why it can't run in CI |
|------|-----------------:|------------------------|
| `desktop/src/backend_qobject.rs` | 23,005 | The desktop backend QObject's QML-facing invokables (the cxx-qt `impl qobject::Backend` block, moved out of backend.rs unchanged). Each runs on the Qt thread of the running app and drives the signed-in account's live services; a unit test has neither a Qt event loop nor an account. The helpers they call stay in `backend.rs` and are measured. |
| `desktop/src/video_item.rs` | 190 | The `VideoFrame` QML item: a scene-graph item that uploads each decoded frame as a texture, so it needs a QQuickWindow on a GPU. |
| `desktop/src/camera_feed.rs` | 133 | The `CameraFeed` QML item: opens a real camera (PipeWire, the Camera portal or V4L2) for the clip recorder and face capture. |
| `desktop/src/clip_mask.rs` | 124 | The `ClipMask` QML item: segments frames from the clip recorder's camera video sink and paints the mask on the Qt scene graph. |
| `desktop/src/lock_watch.rs` | 38 | The machine's lock state from logind on the system bus (`LockedHint`, suspend and resume). |
| `desktop/src/window_tool.rs` | 27 | The `WindowTool` QML item: asks the compositor (through Qt's native window) whether its window is shown and places it in a layer-shell layer. |
| `desktop/src/key_typer.rs` | 20 | The `KeyTyper` QML item: sends real key events into its own window. |
| `src/calling/call_test.rs` | 1,169 | The Test call: a real call to Microsoft's echo service (live Trouter session and media relays). Its parsing is tested. |
| `src/calling/camera_pw.rs` | 1,325 | Cameras through PipeWire and the Camera portal. |
| `src/calling/camera.rs` | 852 | V4L2 camera capture and the camera list. |
| `src/calling/camera_controls.rs` | 361 | V4L2 camera controls (zoom, pan, exposure ioctls). |
| `src/calling/content_camera.rs` | 136 | Frames from a real camera for the content camera. |
| `src/calling/hid_telephony.rs` | 1,213 | USB/Bluetooth headsets' call buttons and lights over hidraw/hiddev, and its device thread. Its report parsing is tested. |
| `src/calling/hfp.rs` | 395 | Bluetooth hands-free audio through PipeWire. |
| `src/calling/audio.rs` | 925 | Microphone capture and speaker playback through cpal. |
| `src/calling/audio_test.rs` | 199 | Settings' speaker and microphone test: plays on the speaker, records the microphone. |
| `src/calling/ringtone.rs` | 103 | Plays the ringtone on the speaker. |
| `src/calling/pw_defaults.rs` | 277 | PipeWire's default audio devices. |
| `src/calling/system_sound.rs` | 318 | Capture of the computer's sound through PipeWire (Include computer sound). |
| `src/calling/screencast.rs` | 500 | Screen capture through the ScreenCast portal and its PipeWire stream. |
| `src/calling/remote_input.rs` | 178 | Remote control input through the RemoteDesktop portal. |

Line counts are llvm-cov's (lines with code) when the file was left out.

## The figures

| Date | Nothing left out | With the files above left out | Floor |
|------|-----------------:|------------------------------:|------:|
| 2026-12-03 (before the tests in TASK-0529..0537) | 51.5% | 51.5% (nothing listed) | none |
| 2026-12-05 (#222, #226, #227, #228, #236 merged, the files above left out (#234); CI run 47451514406) | 72.53% (52,997 of 192,932 lines missed) | 84.37% (25,310 of 161,976 lines missed) | 84% |
| 2026-12-05 (TASK-0536 and TASK-0537's tests (#244), six more desktop files left out; CI run 47480550148) | 75.28% (47,717 of 193,015 lines missed) | 87.93% (19,498 of 161,527 lines missed) | 87% |
| 2026-12-05 (main after #244 merged, head c68981dc; CI run 47500796279) | 75.27% (47,726 of 193,019 lines missed) | 87.92% (19,509 of 161,531 lines missed) | 87% |

The files left out hold 31,488 of the 193,019 measured lines (16%), of
which `backend_qobject.rs` is 23,005. Quote the two figures together, as in
the table: line coverage is 87.92% of the code that can run in CI and
75.27% of all of it (main's run 47500796279).
