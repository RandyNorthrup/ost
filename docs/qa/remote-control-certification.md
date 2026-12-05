# Remote control certification

Give control, take control, request control and controlling someone else's
shared screen, in OST against Teams desktop. Run live on 2026-12-03 between
test accounts in a scheduled test meeting (TASK-0469). Every row below says
what was run, what was seen and where the evidence is. A row that couldn't
run says so and isn't counted as passed.

## Summary

| Area | Result |
| --- | --- |
| Windows 11 Teams desktop sharing, OST controlling (the primary case) | **Pass**, behaviour and latency match Teams desktop as the controller; OST is better on three points (drag release, sideways scroll, no NUL characters) |
| OST sharing (Linux, KDE Plasma Wayland), Teams and OST controlling | **Pass**, including a second monitor (fixed, B15); X11 not runnable here; OST releases held keys on take back, which Teams on Windows doesn't |
| Security rows | Pass (live where it can be forged, unit and CI tests where it can't) |
| 1:1 call with Teams desktop on Windows 11 (W17, O9) | **Pass** (TASK-0503): OST takes the call's data line and runs give / take control on it as Teams' clients do; Teams' Give control and Take control light up, and request, give, input, take back, stop, deny and the share or call ending mid-control all work both ways. After a hold (the call moves to Teams' mixer) both shares and control work there too (TASK-0504), and a hold ends any control (Take back) with no input getting through while held or after resume until control is given again (S5, S6). With Teams desktop 26334 and 26304, which now place 1:1 calls without a sharing line, either side's share works in a call Teams places (OST takes the sharing line Teams adds, or adds its own; TASK-0523), and OST's own offer carries the data line, so control is offered at once in a call OST places (TASK-0524) |
| Lobby, Windows 10, X11, room remote | See the rows: not all could run |

## Environments

| Role | Machine | OS | App | Notes |
| --- | --- | --- | --- | --- |
| Windows sharer | testpc2 | Windows 11 Pro 26200 | Teams desktop (new Teams) 26304.1216.5450.4710, OST Test 2 | DISPLAY1 1600x900 (primary), DISPLAY4 1920x1080 at x 1600; scaling 100/125/150 % on DISPLAY4 |
| OST controller | testpc1, WSLg | Ubuntu 26.04 in WSL 2 (kernel 6.18.58.1), Weston (WSLg) | OST at this branch, OST Test 3 | own config and data folders, tokens without the keyring, virtual microphone |
| Teams controller (reference) | testpc1 | Windows 11 Pro 26200 | Teams desktop 26334.1702.5446.5646, ost-test1 | the same input scripts as OST |
| OST sharer | linuxlt | Ubuntu 26.04, KDE Plasma 6.6 (KWin 6.6.6, Wayland), xdg-desktop-portal-kde 6.6.6 | OST at this branch, OST Test 2 | 1920x1080 |
| 1:1 calls (W17, O9; TASK-0503) | linuxlt and testpc2 | as above | OST (OST Test 3) on linuxlt as the controller and the sharer; Teams desktop 26304.1216 (OST Test 2) on testpc2 | a direct call, OST calling; the Windows probe shared as a window; linuxlt's probe full screen under a screen share |
| 1:1 calls with Teams 26334 and 26304 (W17b, O9b; TASK-0523, TASK-0524), 2026-12-04 | linuxlt, testpc1, testpc2 | as above | OST (OST Test 3) on linuxlt; Teams desktop 26334.1702 (ost-test1) on testpc1 and 26304.1216 (OST Test 2) on testpc2; calls both ways | speakers and microphones muted throughout; evidence 1to1-teams-26334-26304-live.txt |
| A 1:1 call put on hold while OST shares (S7; TASK-0538), 2026-12-04 | linuxlt, testpc1, testpc2 | as above | OST (OST Test 3) on linuxlt calling Teams desktop 26334.1702 (ost-test1) on testpc1 and 26304.1216 (OST Test 2) on testpc2; holds from both sides | speakers and microphones muted throughout; evidence hold-share-live.txt |
| 1:1 calls after a hold (S5, S6; TASK-0504), 2026-12-04 | linuxlt, testpc1, testpc2 | as above | OST (OST Test 3) on linuxlt; Teams desktop 26334.1702 (ost-test1) on testpc1 and 26304.1216 (OST Test 2) on testpc2; for the camera, a second OST (ost-test1) on linuxlt with a v4l2loopback test camera | speakers and microphones muted throughout; evidence hold-control-live.txt |

Meeting: "OST TEST 469 remote control certification", scheduled by OST Test 3
for this run and deleted afterwards.

### How it was measured

- **RC PROBE**, a test window on the sharer (Windows: WinForms; Linux: QML).
  It has magenta targets at the four corners and the centre, a text box for
  typing, double-click, drag-select and scrolling, and on Windows low-level
  hooks that log every key and mouse event with its "injected" flag, which
  keys are held, the selection and the scroll position, with timestamps. It
  is the only thing that was ever shared or controlled.
- **RC DRIVE** plays the same script of mouse and key input on the
  controller's PC for OST and for Teams, guarded so that it only ever acts
  on the controller's own window. The scripts are generated from each
  viewer's picture (the probe's targets found in a screenshot), so both
  controllers aim at the same sharer pixels.
- A resident UI Automation helper on the sharer answers Teams' request alert
  ("Give control") and presses Teams' toolbar buttons (Take back, Give
  control ▸ person, Stop sharing, Leave).
- One-way latency: the two Windows PCs' clocks were compared over the LAN
  (NTP-style, round trip under 1 ms), and each driver event was matched to
  the probe's hook event.

## Matrix and results

### W. A Windows 11 Teams desktop user shares, OST controls (primary)

Teams desktop on testpc2 shares; OST on testpc1 controls. The same steps
were run with Teams desktop on testpc1 as the controller (column "Teams").

| # | Row | OST | Teams | Evidence |
| --- | --- | --- | --- | --- |
| W1 | Request control → the Windows user gives → OST controls → the Windows user takes back | **Pass.** "Request control?" ▸ Request sends ControlRequest; Teams shows its alert "Presenter mode / OST Test 3 is requesting control." [Deny] [Give control]; Give control → AcceptRequest, OST acks and controls; Take back → Terminate (5), OST acks, Take control comes back | Pass (same messages) | w1-ost-control.log, w1-teams-alert.txt |
| W2 | The Windows user gives control without a request (Give control ▸ OST Test 3) | **Pass.** GiveControl (6) → Ack → controlling; "You have been given screen control" | — | w1-ost-control.log |
| W3 | Typing, US layout: letters, digits, punctuation, Shift capitals, Enter | **Pass**: `OST 469 typing: Hello World 123 !@# ()[];',./` + Enter arrived exactly | Pass, identical | w3-typing.txt |
| W4 | A non-US layout (German) on the Windows sharer | **Pass, as Teams**: the keys `zy;['-` arrive as `zyüßä-`; keys go as virtual keys and the sharer's layout makes the characters | identical | w4-german.txt |
| W5 | Non-ASCII typed as Unicode on the controller (é ü € ß) | **Not supported, as Teams**: OST sends nothing for a character that has no key | Teams sends VK_PACKET with no character: the sharer gets four U+0000 NULs | w5-unicode.txt |
| W6a | Shortcuts: Ctrl+A/C/V/Z, Shift+Home, Ctrl+Home, Ctrl+Alt+Left, OST's own Ctrl+Shift+M | **Pass**: all reach the sharer; Ctrl+Shift+M goes to the sharer, not OST's mute | identical | w6-shortcuts.txt |
| W6b | Alt+Tab inside the share | **As Teams**: the controller's Windows switches its own windows; the sharer sees Alt down, then the focus-loss release of Ctrl, Shift, Alt and Win | identical | w6-shortcuts.txt |
| W6c | The Windows key | Differs by environment: OST under WSLg never gets the Win key (Windows takes it); the sharer sees only the focus-loss release | Teams forwards Win down: the sharer's Start/Search opened | w6-shortcuts.txt |
| W7a | Corners and centre, window share (100 %) | **Pass**: all five targets hit, within 1 px | within 2 px | w7-targets.txt |
| W7b | Corners and centre, full-screen share of the second monitor (x offset 1600) at 100 %, 125 %, 150 % | **Pass**: within 1–3 px at every scale | at 150 %: within 1–6 px (its picture was smaller) | w7-targets.txt, w7-sharer-display4-150.png |
| W8 | Double-click, right-click, drag-select, wheel | **Pass**: double-click selects a word, right-click opens the context menu, drag selects a line, 3 notches down and up scroll 3 lines each way | Pass, but its fast drag lost the moves and the button release (the button stayed down on the sharer until the next click) | w8-mouse.txt |
| W8b | Horizontal scroll (tilt wheel) | OST sends nothing (no protocol field for it) | Teams sends every sideways step as a vertical notch **up** | w8-mouse.txt |
| W9 | Held keys and their release when control ends | Key repeat: a held key repeats at the controller's rate. Focus loss releases Ctrl, Shift, Alt, Win and any other held key. **When the Windows user takes back while a key is held, the key stays down on the sharer**: Teams' sharer doesn't release injected keys | the same: K stayed down after Take back with the Teams controller too | w9-held.txt |
| W10 | Window share and full-screen share | **Pass** both (W1–W8 on a window share, W7b on a screen share) | Pass | — |
| W11 | The Windows-side Take back; the controller's Stop control | **Pass**: Take back → Terminate 5 → Ack; Stop control → Terminate 6 → Ack | Pass | w1-ost-control.log |
| W12a | The Windows sharer's network drops for 28 s mid-control (Teams firewalled) and comes back | **Pass**: the call and control carried on; typing after the drop arrived | — | w12-network.txt |
| W12b | The OST controller is frozen for 25 s mid-control and resumes | **Pass**: control carried on; typing after it arrived | — | w12-network.txt |
| W13 | Latency, one way, clock-corrected | click median **159 ms** (min 103, max 174), key median **52 ms** (min 21, max 77) | click 164 ms, key 54 ms | w13-latency.txt |
| W15a | The share ends mid-control | **Pass**: OST ends control at once (TerminateNoAck, Take control gone) | — | w15-ends.log |
| W15b | The Windows sharer leaves the meeting mid-control | **Pass**: control ends, Take control gone | — | w15-ends.log |
| W16 | Hand-over: the Teams controller has control, OST requests, the Windows user gives | **Pass**: OST controls; the Teams controller's button returns to Take control | — | w16-handover.log |
| W17 | 1:1 call (OST Test 3 in OST on linuxlt calls OST Test 2 in Teams desktop on testpc2, Windows 11): the Windows user shares, OST controls | **Pass (TASK-0503).** Earlier: the call had no media (TASK-0478, fixed), then control was unavailable because OST turned down the call's data line. Now Teams' first re-offer adds `m=x-data` (bundled), OST answers it and the data channel comes up in the call's DTLS session. Teams shared its window RC PROBE 503; OST watched it (Available to Teams' data line SSRC), Teams answered AvailableAck, OST showed **Take control** and Teams' presenter toolbar enabled **Give control**. Request → Teams' alert "OST Test 3 is requesting control." [Deny] [Give control] → Give control → Ack. Real input from linuxlt reached the probe: the four visible targets within 2 px, `OST on Teams 1:1: Hello World 123 !@# ()[];,./` + Enter, double-click selects a word, right-click, 3 wheel notches each way (−120 / +120 each), a 40-move drag with its release, Home, Shift+End, Ctrl+C / Ctrl+V / Ctrl+Z. Take back (Terminate 5), Give control ▸ OST Test 3 without a request (GiveControl 6), OST's Stop control (Terminate 6), Teams stopping its share mid-control (OST sends TerminateNoAck 7) and Teams leaving the call mid-control (DataChannelError) all end or hand over control as in meetings. Found on the way: in a 1:1 call Teams sends as 0xFFFFFFFE (it has no data source of its own in a 1:1 roster) and, as the sharer, takes input only from the controller's source as it knows it, which is also 0xFFFFFFFE; OST sends as that too (with its own SSRC the protocol worked but Teams dropped every input) | Teams to Teams: Teams' own Give control / Take control are offered in a Teams-to-Teams 1:1 call too | w17-1to1-ost-controls.txt (earlier runs: w17-1to1.log, w17-1to1-fixed.log, w17-1to1-share-control.txt) |
| W17b | 1:1 call Teams desktop 26334 (testpc1) or 26304 (testpc2) places to OST, whose offer has audio and video only (TASK-0523) | **Pass.** Before: Teams' share came in a sharing line added by re-offer (`appsharing_3`, bundled, H264 pt 107 like the camera, its own SSRC range), which OST turned down, and OST couldn't share ("This call can't take a shared screen"). Now OST answers that line with its idle sharing line moved to Teams' mid and payload type, and routes it by Teams' SSRC range (a later share on the same line brings the next range, which OST follows): Teams' share shows in OST, and OST requested and was given control (26334; typed `t523` into the probe). OST can share in such a call: on Teams' line once taken, or in a sharing line of its own its re-offer adds; Teams shows it and offers Take control, and later shares by Teams on OST's line show too. Stopping is accepted each time | 1to1-teams-26334-26304-live.txt (runs 1 to 3) |
| W18 | Lobby | **Pass** on a fresh session: OST, the organizer, showed "Waiting in the lobby / OST Test 2 [Deny] [Admit]", admitted, and the admitted user then shared and was controlled (O rows). Earlier in the run OST missed a lobby entry after an hour in the meeting: its Trouter session had rotated and the call's events went to the old address (fixed, B13) | — | — |
| W19 | Request alerts while Teams shares a whole screen | Teams showed no request alert for either controller (its presenting status suppresses it): control there was given from the toolbar | the same | — |
| W20 | Windows 10 (winpc) | Not run: winpc is extra coverage only and Windows 11 passed | — | — |

### O. OST shares (Linux, Wayland portal), Teams and OST control

OST (OST Test 2) on linuxlt shares its whole screen (KDE's "Share screen
with" ▸ Laptop screen) with a full-screen RC PROBE on top; OST on testpc1
and Teams desktop on testpc1 control it. linuxlt is Randy's spare laptop,
now fully available to tests; no other person's work was on it.

| # | Row | Result | Evidence |
| --- | --- | --- | --- |
| O1 | An OST controller requests, the OST sharer gives (its "Presenter mode / OST Test 3 is requesting control." card, Teams' layout), the desktop's Remote Control dialog is approved; corners and centre, double-click, right-click, Esc, drag-select, typing, held key | **Pass**: targets within 2 px; double-click selects a word; the drag selects; `OST 469 on Linux: Hello World 123 !@# ()[];',./` typed; a held x repeats at the sharer's own rate (the controller's repeats aren't replayed twice); the card turns into "OST Test 3 has control. [Take control]" | o-probe.txt, o-sharer-control.log, o1-ost-request-card.png, o1-ost-has-control-card.png |
| O1b | The OST sharer takes control back (Take control) while the controller holds Shift+K | **Pass**: control ends (Terminate 5, Ack), the injector session ends and lets go of Shift and K: local typing on the sharer afterwards is lowercase with no K repeat. Better than Teams (W9) | o-probe.txt |
| O2 | A Teams desktop controller requests, the OST sharer gives, the portal asks again (a new grant after the take back), approved; then the OST controller requests while Teams controls and is given control (hand-over) | **Pass**: Teams' clicks within 3 px and typing `Teams on OST: Hello 123 !@#` arrive; on the hand-over Teams' control ends (its button returns to Take control), the injector session restarts and the portal asks for the new controller, whose typing arrives | o-probe.txt, o-sharer-control.log, o2-handover-portal-again.png |
| O3 | The portal's Deny; a second grant after a take back | **Pass**: Deny ends the controller's control at once (Terminate 5; before this fix the controller stayed "in control" with nothing happening); every later grant asks again and works | o3-kde-remote-control-dialog.png, o-sharer-control.log |
| O4a | The OST sharer stops sharing mid-control | **Pass**: control ends, the injector session ends, the controller sends TerminateNoAck and shows Take control no more | o-sharer-control.log |
| O4b | The OST controller leaves the meeting mid-control | **Pass**: the sharer ends control and the injector session when the controller leaves the roster | o-sharer-control.log |
| O4c | The OST sharer frozen 20 s mid-control (SIGSTOP), then resumed | **Pass**: control carried on; typing after it arrived | o-sharer-control.log |
| O5a | Scaled display: linuxlt at 150 % (logical 1280x720) | **Pass**: the portal's stream is the logical size; targets within 2 logical px | o-probe.txt |
| O5b | More than one monitor on the OST sharer | **Found and fixed (B15, TASK-0507)**. linuxlt got a second monitor for the test (HDMI-A-1, 1920x1080 at 1920,0, through an i915 EDID override; removed afterwards). OST shared the second monitor (KDE's picker: Laptop screen / HDMI-A-1 / full workspace / virtual screen / region) in a meeting and gave control to OST under WSL on testpc1. KDE's Remote Control dialog (Approve / Deny, no screen choice) hands over the **whole workspace** (no position, 3840x1080), so a click at the centre of the shared picture landed on the boundary between the monitors. Now the shared monitor's part of the workspace is used: the same centre click put KWin's cursor at 2880,540, the second monitor's centre | o5b-two-monitors.txt |
| O6 | X11 | **Not run**: no X11 session with a screen-sharing portal can run on linuxlt beside the Wayland session. No X11 session is installed (`plasma-session-x11` isn't installed; no GNOME). xdg-desktop-portal-kde 6.6 offers ScreenCast and RemoteDesktop only on Wayland (it uses KWin's Wayland screencast and input), so even an X11 Plasma session under Xvfb or Xephyr would have no portal for OST's share or its injector. Installing GNOME to run an X11 session there would change Randy's laptop for one row. OST's injector only uses the portal, so on X11 it works where the desktop's portal offers RemoteDesktop (GNOME's mutter does on X11) | — |
| O7 | OST sharing a **window** | As designed: a window share answers AvailableNack SharerControlDisabled (no Take control for viewers), since Wayland gives no window position | spec |
| O9 | 1:1 call (TASK-0503): OST (OST Test 3, linuxlt) calls Teams desktop (OST Test 2, testpc2), shares Laptop screen; Teams views and controls | **Pass.** Teams' first re-offer adds the data line in its BUNDLE group; OST answers it and the data channel comes up in the call's DTLS session. Teams, viewing OST's share, sends Available (from 0xFFFFFFFE, Teams' "no data source yet" in a 1:1 call), OST answers AvailableAck and Teams' bar shows **Take control**. Request control? ▸ Request → OST's request card → accept → KDE's Remote Control dialog approved → Ack. Teams' real mouse and keyboard on testpc2 reached RC PROBE: the five targets within 4 px, `Teams on OST 1:1: Hello 123 !@#` + Enter, double-click selects a word, drag selects, right-click opens the context menu, wheel scrolls, Ctrl+A. OST's Take back (Terminate 5, acked; Teams back to Take control), Deny (RejectRequest 1), OST stopping its share mid-control (control and the injector session end; Teams' control ends with the share), Teams' Stop control (Terminate 6, acked) and Teams leaving the call mid-control (control and the injector session end) all as in meetings | o9-1to1-teams-controls.txt |
| O9b | 1:1 call OST places to Teams desktop 26334 (testpc1) and 26304 (testpc2) (TASK-0524) | **Pass.** Before: Teams 26334 added no data line in two minutes, so control wasn't offered. Now OST's offer carries a bundled `m=x-data` line (as Teams desktop's own offers do); both Teams versions take it in their answer and the data channel is up at connect. Sharing OST's screen, Teams' bar shows Take control at once and Teams sends Available; Request reaches OST (26304), and Teams 26334 was given control and its input reached OST's probe window (a target click, the text box, "abc") | 1to1-teams-26334-26304-live.txt (run 4) |
| O8 | Wheel on the KDE sharer | **Fixed (B3)**. Before: three notches from either controller scrolled one line (a real wheel: twelve). KDE's portal measured directly: `NotifyPointerAxis(dy = -10)` three times scrolls twelve lines down, exactly a real wheel's three clicks; `NotifyPointerAxisDiscrete` moves a fraction of a line. OST now plays a notch on KDE as `dy = -10` (`inject::KDE_WHEEL_CLICK`). End to end on the final build: three notches up from the OST controller arrived as three wheel events and scrolled twelve lines, as three clicks of a real wheel do | o8-wheel.txt |

### S. Security

| # | Row | Result | How |
| --- | --- | --- | --- |
| S1 | A participant who isn't the sharer sends GIVE_CONTROL / TERMINATE to a viewer | Pass: ignored | unit (`a_viewer_hears_only_its_sharer`) and the CI cycle test, where a third data source forges Terminate/TerminateNoAck to the viewer and Terminate to the sharer: nothing changes |
| S2 | Input after take back, and input from anyone but the controller | Pass: not played | unit (`input_only_from_the_acked_controller`, desktop `no_input_after_take_back`) and the CI cycle test (forged input from a stranger and from the viewer after take back never reaches the injector) |
| S3 | A forged `ost/` Trouter frame | Pass: dropped | unit tests in src/trouter (`ost/controlInput/` and `ost/screenControl/` paths, top level and nested); can't be sent live (only Microsoft's Trouter service pushes frames) |
| S4 | Key bytes never logged | Pass | unit (`logs_input_bytes`); the live logs of every run above hold key counts only |
| S5 | A 1:1 call put on hold while the other side controls our screen (O9 direction; holding also starts a consult) | **Pass (live, testpc2, 2026-12-04).** OST's Hold takes control back at once (Terminate 8, reason 5, acked) and ends the injector session; Teams' clicks on its share view while held and after resume reach nothing on linuxlt's probe; Teams offers Take control again, and control needs a new request and accept. Held the same way on the mixer after an earlier hold (Teams' mixer data source) | live (hold-control-live.txt, runs B and C) |
| S6 | A 1:1 call put on hold while we control the other side's screen (W17 direction) | **Pass (live, testpc1, Teams 26334, 2026-12-04).** OST's Hold stops control (Terminate 8, reason 6, acked) and the viewer role (no longer watching, Take control gone); Teams stops sharing on hold. After resume Teams' new share is watched again on the mixer (Available, AvailableAck, Take control back) and control needs a new request and Give control; then input works again. Teams' Hold while OST controls ends control too (TerminateNoAck 7), and OST's input reaches nothing during or after it | live (hold-control-live.txt, run A) |
| S7 | A 1:1 call put on hold while OST shares its screen (either side holds) | **Pass (live, Teams 26334 on testpc1 and 26304 on testpc2, 2026-12-04, TASK-0538).** Before: the hold moves the call to Teams' mixer in a new media session, which had no share. Nothing was sent, every description of our lines to the mixer said recvonly (the roster showed our sharing stream recvonly), and OST's window still said it was sharing. Teams desktop itself never carries a share through a hold: at its own Hold it first re-offers without its sharing line, and it stops sharing when the other side holds too (S6), and it isn't sharing after the resume. OST now does the same. Its own Hold ends its share (stop, then the window shows Share again), and so does the other side's Hold, which on the mixer only the roster tells. During the hold Teams shows neither the share nor Take control; after the resume a new share shows with Take control on both versions | hold-share-live.txt |

### R. Room remote

Not applicable: `room_remote.rs` is Teams Rooms' "Control Room System" remote (a nearby attendee works the room's mic, camera, volume, layout and Leave over a Better Together session). It carries no screen-control input and has no shared screen; its own checks are in TASK-0273. No room device with a beacon was available to pair with here.

## Bugs found and fixed

Each is fixed in this branch and covered by a test where it can be.

| # | Found | Fix | Test |
| --- | --- | --- | --- |
| B1 | OST as the sharer: when the desktop refused control (the RemoteDesktop portal denied or closed), the controller stayed "in control" with nothing happening | the injector's failure ends their control (Terminate, also before their Ack) | live O3; unit `take_back_before_the_ack` |
| B2 | OST as the sharer: input that arrived while the portal dialog was open was replayed in a burst once it was approved | dropped (logged as a count) | live O1 (`stale=1`) |
| B3 | OST as the sharer, KDE: a wheel notch scrolled about a fifteenth of a real wheel click (three notches moved the text one line; a real wheel moved it twelve), as KDE's portal plays a discrete step as one axis unit | on KDE a notch is played as a smooth scroll of a wheel click's value | unit `wheel_notches_scroll_like_a_wheel_click`; live O8 |
| B4 | OST as the sharer: a controller's key repeats were played as extra key presses on top of the desktop's own repeat of the held key | a press of a key already held isn't passed on | unit `a_held_keys_repeats_are_left_to_the_desktop` |
| B5 | OST as the sharer: a position of 65535 landed one pixel past the stream's edge | clamped to the last pixel | unit `positions_land_inside_the_stream` |
| B6 | The data channel closing (network change, media move) left the sharer's injector running (holding keys) and the controller "in control" | both ends end control with DataChannelError; the injector stops and lets go of held keys | unit `the_data_channel_closing_ends_control`; CI cycle test |
| B7 | A controller that stopped watching (the share left its view) went back to Take control without telling the sharer, which kept showing them in control | it sends TerminateNoAck (ViewerTerminated) | unit `a_viewer_leaving_the_share_mid_control_tells_the_sharer`; live W15, O4 (action 7 sent) |
| B8 | OST as the controller: a release off the picture after a drag wasn't sent (the button stayed down on the sharer) | the release of a button pressed on the picture is always sent, at the picture's edge | live W8 |
| B9 | OST as the controller: a wheel notch was dropped now and then under WSLg (it reports less than 120 a click and the remainder was carried over), and a sideways scroll was sent as a vertical notch down | one notch per wheel click as Teams does (small touchpad steps still add up), nothing for a sideways scroll | live W8 |
| B10 | OST as the controller: losing the focus left keys held on the sharer | Teams' focus-loss release (Ctrl, Shift, Alt, Win up) plus any other held key | unit `blur_releases_modifiers_and_held_keys`; live W9 |
| B11 | OST as the controller: OST's own shortcuts (Ctrl+Shift+M mute, Ctrl+Shift+H leave…) fired instead of reaching the sharer | while the picture has the keyboard, every key is the sharer's (Teams' stopPropagation) | live W6 |
| B12 | OST as the controller: letters were sent by their US position, so a QWERTZ or AZERTY controller's Z or A came out as another letter on the sharer | a letter key goes as the letter the layout puts on it (Windows' keyCode), other keys by position | unit `viewer_keys_follow_the_layout_like_windows` |
| B14 | Found in review (Codex): with B12 the Linux sharer still turned letter keys into QWERTY positions, so between two QWERTZ OST users a Z would type Y | the Linux sharer plays a letter as its keysym, so its own layout picks the key (other keys by position, as Windows' keyCodes for them are) | unit `letters_go_as_keysyms_for_the_sharers_layout`; not run live (see Known limits) |
| B15 | Found in O5b: an OST sharer with two monitors that shared the second one let the controller move over the whole workspace (KDE's RemoteDesktop dialog gives all screens as one stream), so clicks landed off the shared screen | the controller's positions go to the shared monitor's part of the workspace stream (the share's portal geometry); a stream without the shared screen ends control | unit `the_shared_monitor_is_found_inside_the_controlled_workspace`, `streams_compare_by_their_place_on_the_desktop`; live O5b |
| B13 | After an hour in a call OST's Trouter session rotated, and the call's own events (roster, share, lobby, control) went to the old session's address: OST stopped seeing who joined, left or waited in the lobby | the hourly rotation waits while a call is on | unit `session_rotation_waits_for_a_call`; live W18 (the lobby showed again on a fresh session) |

## Known limits

- **Keys held on a Windows sharer when control is taken back stay down** (Teams' injector doesn't release them), whichever app controls. OST's own injector (OST sharing) releases everything when control ends.
- **Unicode characters with no key** (typed through an IME, emoji panel or Alt codes) can't be sent: the protocol carries Windows virtual keys only. Teams sends NULs for them; OST sends nothing. Characters come from the sharer's layout (W4).
- **Horizontal scrolling** isn't in the protocol: Teams turns it into a vertical notch up, OST leaves it out.
- **The Windows key and Alt+Tab** are taken by the controller's own desktop before any app sees them (Windows, and Windows hosting WSLg). Teams on Windows forwards Win down; OST under WSLg can't. On a native Linux desktop OST maps Meta to Win.
- **OST as the sharer asks the desktop's RemoteDesktop permission for every grant** (after a take back, a hand-over or a new controller): the injector session ends with control, by design (TASK-0460). Teams on Windows doesn't ask.
- **OST as the sharer controls the screen the RemoteDesktop dialog gives it**: KDE's dialog has no screen choice and, with more than one monitor, gives the whole workspace; OST controls the shared monitor's part of it (B15). A stream that doesn't contain the shared screen (KDE's "virtual screen" share) ends control instead. The workspace is taken to start at the layout's top-left (monitors at negative positions would be offset). Only a screen can be controlled; a window share answers AvailableNack SharerControlDisabled (Wayland gives no window position).
- **Teams shows no request alert while it shares a whole screen** (its Presenting status): give control from its toolbar there.
- **1:1 calls**: give and take control run on the call's own data channel (TASK-0503). Teams lists the data line in BUNDLE with OST; a data line offered outside BUNDLE (as two Teams desktops run it between themselves) is turned down. The bottom-right camera tile of OST's 1:1 share view covers that corner of the shared picture (Teams puts the tiles beside the share).
- **A hold in a 1:1 call** moves it to Teams' mixer for good, in Teams desktop too (TASK-0504: measured between two Teams desktops, b-hold-teams-to-teams.txt; sharing there still works). OST answers the mixer's move as a meeting processor's (data channel and media control plane, as after a lobby admission): Teams' share after a hold shows in OST and give / take control runs on the mixer's data channel. The mixer's acknowledgement of the move (its `callLeg` null) names an `updateMediaDescriptions` link; OST takes it, for placed and answered calls, and from then on describes its camera and share to the mixer as in a meeting: **OST's share after a hold now reaches Teams** (live on testpc2, Teams showed it and offered Take control, hold-control-live.txt run C; and OST to OST, run E), and the other side's camera shows from its receive slot (OST to OST, run D). A description sent while the move is still under way is refused (406, 491 "Escalation in progress") and is retried.
- **Teams desktop 26334 and 26304** place 1:1 calls with audio and video only and add the data line (about 50 s in) and each share's sharing line by re-offer; OST takes both (W17b). In a call OST places, Teams 26334 adds no data line of its own: OST's offer carries one (O9b). An OST share re-offer sent while Teams' own re-offer is under way is refused ("Negotiation is in progress"); sharing again a moment later works.
- **A hold ends OST's share**, whichever side holds, as Teams desktop's hold ends its own (S7, TASK-0538). Share again after the resume. A share started while the other side holds isn't stopped by it (the roster said so before the share started).
- **Letters as keysyms on the Linux sharer (B14)** came from the code review after the live runs; the O rows above ran with letters by position on a US layout. A live re-run needed linuxlt, which another agent was using for a camera test by then, so it wasn't repeated. The portal call (`NotifyKeyboardKeysym`) is the one KDE and GNOME document for this.
- **A second call ringing out during a meeting** replaced the meeting window with "Call ended" (the meeting went on unseen): fixed in TASK-0481 (a call, placed call or meeting counts as busy; the second call isn't shown and its end is its own; Activity gets the missed call). Teams desktop also rings it with a toast meanwhile (call waiting): OST does the same since TASK-0502 (the toast; Accept holds the call and answers, Decline declines only the second; evidence docs/qa/call-waiting/).
- **A Trouter reconnect forced by the network** (not the hourly rotation) during a call still moves the session to a new address; Teams desktop re-registers its call callbacks then, OST doesn't yet.

## Automated coverage

In CI (`cargo test --lib`, `cargo test -p ost-desktop`):

- `calling::meeting_media::tests::control_cycle_through_a_fake_media_processor`: two real media control planes (the code that runs in a meeting) joined by a local fake media processor that names them and relays the data channel. It drives the Available handshake, a request, the sharer's accept and the Ack, the controller's key down and up reaching the sharer's input path, a stranger's forged Terminate/TerminateNoAck (to the viewer and the sharer) and forged input (ignored), take back, input after it (not delivered, whether sent by the viewer or forged), Give control without a request, and the data channel closing mid-control on both ends.
- `calling::screen_control` (state machine and mapping): request/accept/ack/take back, give/stop, denials, timeouts and Available retries, a controller leaving, a viewer hearing only its sharer, hand-over between two viewers, take back before the Ack, a viewer leaving mid-control, sharing stopping mid-control, the data channel closing, input only from the acked controller; Teams' wire formats; the key tables both ways, the viewer's keys following the layout like Windows, positions, held-key repeats and the wheel.
- `presenting` (desktop): no input after take back; the focus-loss release.
- `trouter`: OST's internal `ost/` paths dropped from the network (top level and nested), the hourly rotation waiting for a call.
- 1:1 calls (TASK-0503): `webrtc_audio::a_one_to_one_reoffers_data_line_is_answered_with_ours` (Teams' data line answered with ours, bundled, SCTP, our role and SSRC; their data source from their SSRC range), `datachannel::a_dtls_server_answers_on_the_peers_channel` (a peer's even channel is acknowledged and carries ours), `mcp::a_peer_session_is_up_as_the_unknown_source`, `meeting_media::a_one_to_one_peer_sends_as_the_unknown_source`, `meeting_media::the_role_waits_for_a_data_channel`, desktop `presenting::a_one_to_one_peer_is_named_by_its_data_line`.
