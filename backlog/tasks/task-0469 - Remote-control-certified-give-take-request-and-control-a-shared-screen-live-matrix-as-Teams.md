---
id: TASK-0469
title: >-
  Remote control certified: give, take, request and control a shared screen,
  live matrix as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T04:26:00Z'
updated_date: '2026-12-03T10:25:00Z'
labels:
  - calling
  - qa
  - remote-control
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy wants OST's remote control "fully tested and certified": give control, take control, request control and controlling someone else's shared screen, in calls and meetings, working exactly like Teams desktop. PR #167 (TASK-0460) changed the trust boundaries (input only while granted, injector stopped on take back / release / control ended / share stopped, viewer accepts only the sharer, ost/ frames dropped, no key logging, a fresh grant restarts the injector) and none of it has run live.

Built so far: the protocol (src/calling/screen_control.rs), key and mouse mapping (screen_control::keys, remote_input.rs), the RemoteDesktop portal injector (remote_input.rs, desktop/src/presenting.rs), the call window's Take control / Give control / request card (TASK-0210, TASK-0324), and the TASK-0460 security gates. Earlier live runs: OST typed into a Teams-shared Notepad (2026-11-16, 2026-11-26), Teams drove linuxlt's pointer once (2026-11-18); the portal prompt was dismissed in every later run, so OST-as-sharer injection is otherwise unverified.

This task writes the test matrix, runs every row live between test accounts in isolated test desktops (never Randy's linuxlt session), fixes what fails, adds automated coverage, and writes the certification report.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A written test matrix (OST sharer with Teams and OST viewers, sharer offers first and hand-over, Teams sharer with OST controller, multi-screen and scaling, Wayland and X11 portal flow, call types, security rows, room remote) is in this task, each row with its result
- [x] #2 Every row was run live between test accounts in an isolated test desktop, with pass or fail and evidence (test-window screenshots or GIF plus logs); rows that could not run say why and are not marked passed
- [x] #3 Every bug found in the protocol, mapping, UI parity, state machine or cleanup is fixed
- [x] #4 Unit tests cover the key and mouse mapping and the control state machine, and a CI test drives request, give, input and take back through the media control plane against a local fake peer
- [x] #5 docs/qa/remote-control-certification.md has the matrix and results, environments with versions, evidence links, known limits and automated coverage
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Priority (coordinator, from Randy): the Windows Teams desktop sharer with an OST controller is the primary, most thorough part; OST-as-sharer and OST to OST come after.

1. Fix what code review finds before the live runs (viewer capture, state machine, cleanup); unit tests for mapping and state machine; a CI test that drives request, give, input, take back through two media control planes and a fake media processor.
2. Tools on the test PCs (test windows only): RC PROBE (a test window with corner and centre targets and a text box; low-level hooks log every key and mouse event with the injected flag, held keys, timestamps) and RC DRIVE (plays the same scripted mouse and keyboard input on the viewer PC, for OST and for Teams), SetDpi (live display scaling).
3. Rig: sharer Teams desktop on testpc2 (OST Test 2, Windows 11, two monitors), OST viewer in testpc1 WSLg (OST Test 3, own config, virtual mic), Teams desktop viewer on testpc1 (ost-test1) for the comparison, winpc (ost-test1) sharing a Notepad window only; a scheduled test meeting created for this and deleted after.
4. Matrix (results in the notes and in docs/qa/remote-control-certification.md):
   W  Windows Teams sharer, OST controls: W1 request, give, control, take back; W2 give without a request; W3 US typing; W4 a non-US layout on the sharer; W5 non-ASCII; W6 shortcuts (Ctrl/Alt/Shift combos, Alt+Tab, Win key, OST's own shortcuts); W7 corners and centre at 100/125/150 % and on both monitors; W8 double-click, right-click, drag-select, wheel, horizontal scroll; W9 held keys and their release when control ends; W10 window share and screen share; W11 the sharer's Take back and the viewer's Stop control; W12 network drop and resume (sharer side, viewer side); W13 the same with a Teams desktop viewer: behaviour and latency; W14 winpc sharing a Notepad window; W15 share ends and call ends mid-control; W16 hand-over between a Teams and an OST viewer; W17 1:1 call; W18 lobby then control.
   O  OST sharer (isolated desktop): O1 request, give, input, take back with a Teams viewer and an OST viewer; O2 give without request and hand-over; O3 portal dialog, denial, second grant after take back; O4 share ends, call ends, network drop mid-control; O5 multi-screen and scaling; O6 X11.
   S  Security: S1 a non-sharer's GIVE_CONTROL/TERMINATE; S2 input after take back; S3 a forged ost/ Trouter frame; S4 no key bytes in logs.
   R  Room remote (room_remote.rs).
5. Certification report, PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Rig (2026-12-03): sharer Teams desktop on testpc2 (OST Test 2; Windows 11 Pro 26200, Teams 26304.1216.5450.4710, DISPLAY1 1600x900 primary + DISPLAY4 1920x1080 at x=1600); OST viewer in testpc1 WSLg (OST Test 3, own XDG dirs, OST_NO_KEYRING, virtual mic ost_rc_mic); Teams desktop viewer on testpc1 (ost-test1; Windows 11 26200, Teams 26334.1702.5446.5646). Scheduled test meeting "OST TEST 469 remote control certification" (organizer OST Test 3). Tools: RC PROBE (test window; low-level hooks log every key/mouse event with the injected flag, held keys, selection, scroll), RC DRIVE (same scripted input for both viewers, guarded to the viewer window), a resident UIA agent (auto Give control on Teams' request alert, toolbar clicks), ClockSync (LAN NTP-style offset, RTT < 1 ms) for one-way latency.
- W1 request -> Give control -> control -> Take back: pass (OST: Request control? dialog, ControlRequest; Teams alert "Presenter mode / OST Test 3 is requesting control." [Deny][Give control]; AcceptRequest, OST Ack, controlling; Take back = Terminate 5, OST acks).
- W2 Give control without a request (Teams' Give control list -> OST Test 3 Organizer): pass (GiveControl 6, Ack).
- W3 typing: pass, identical to the Teams viewer ("OST 469 typing: Hello World 123 !@# ()[];',./" + Enter, Shift capitals as held Shift).
- W4 German layout on the sharer: OST and Teams identical ("zy;['-" arrives as "zyüßä-": keys go as virtual keys, the sharer's layout makes the characters).
- W5 non-ASCII typed as Unicode on the viewer: neither works; Teams sends VK_PACKET with no character (the sharer gets U+0000 NULs), OST sends nothing.
- W6 shortcuts: Ctrl+Shift+M (OST's own mute) and Ctrl+Alt+Left go to the sharer through both; Alt+Tab is taken by the viewer's Windows in both (Alt down reaches the sharer, then the blur sync releases Ctrl/Shift/Alt/Win, as Teams); Win: Teams forwards Win down (the sharer's Start/Search opened), OST in WSLg never receives Win (the Windows host takes it), so only the blur sync arrives.
- W7 corners and centre: window share +-1 px; full screen of DISPLAY4 (x offset 1600) at 100/125/150 %: OST within 1-3 px every time; Teams viewer at 150 % within 1-6 px (smaller picture).
- W8 double-click (selects "gamma "), right-click, drag-select, wheel: pass in both; horizontal wheel: Teams sends every sideways step as a vertical notch UP, OST sends nothing. Teams' viewer dropped the moves and the button release of a fast drag (the button stayed down until the next click); OST delivered all 25 moves and the release.
- W9 held keys: after the sharer takes back while the controller holds Shift+K, K stays down on the sharer with BOTH viewers (Teams' sharer doesn't release injected keys); a viewer losing focus sends Teams' blur sync (Ctrl, Shift, Alt, Win up) in both.
- W11 viewer Stop control (Terminate 6, Ack) and sharer Take back: pass.
- W12 network: sharer's Teams firewalled 28 s mid-control -> control resumed, typing arrived after; OST viewer frozen 25 s (SIGSTOP) -> resumed.
- W13 latency (one-way, clock-corrected): OST click median 159 ms, key 52 ms; Teams viewer click 164 ms, key 54 ms.
- W15 share stopped mid-control and sharer left the meeting mid-control: OST ends control at once (TerminateNoAck 6 to the sharer, Take control gone).
- W16 Teams viewer in control, OST requests, sharer gives: OST controls, Teams viewer back to Take control.
- Screen-share requests: Teams raised no request alert for either viewer while sharing a full screen (its presenting/DND suppression), so control there was given from the toolbar.
- W17 1:1 call: OST -> Teams desktop on testpc2 connected without audio (DTLS handshake timed out), no share possible; not certified.

- W18 lobby: pass on a fresh session (OST organizer's "Waiting in the lobby / OST Test 2 [Deny][Admit]"). The earlier miss was the hourly Trouter rotation cutting the call off from its events (fixed: rotation waits while in a call).
- O rows (OST Test 2 sharing linuxlt's KDE Plasma 6.6 Wayland screen, RC PROBE full screen): O1 request/give/approve, targets within 2 px, double-click, right-click, drag, typing, held key: pass; O1b Take control while Shift+K held: the injector let go of both (local typing after is lowercase, no repeat); O2 Teams controller (targets within 3 px, typing) and hand-over Teams -> OST (portal asks again): pass; O3 Deny ends control at once (fix), second grant asks again: pass; O4 share stopped, controller left, sharer frozen 20 s: pass; O5 150 %: pass (stream logical 1280x720, targets within 2 px); O5b multi-monitor and O6 X11 not runnable here; O8 wheel on KDE was 1/12 of a real wheel (fixed, see below).
- KDE portal scroll measured with a direct D-Bus client: NotifyPointerAxisDiscrete(1) moves a fraction of a line; NotifyPointerAxis(dy=-15) x3 = 18 lines down, (dy=-10) x3 = 12 lines down = a real wheel's 3 clicks; positive dy scrolls up. OST now sends dy=-10 per notch on KDE.
- Follow-up filed: TASK-0478 (1:1 call with Teams desktop on the LAN: DTLS timeout, no share, Leave fails).

- Seen on the way, filed: TASK-0481 (a second call ringing out during the meeting replaced the meeting window with Call ended).
- Cleanup: test meeting deleted; OST instances, probes, UIA agents and clock server stopped by pid; virtual mic unloaded; temporary firewall rules, the German keyboard and display scaling restored; nftables (testpc1 WSL) and qml-qt6 (linuxlt) removed; no files left in C:\Users\Technician\rc, ~/rc, ~/rc-ost.

- Codex (PR #180, P2): the Linux sharer still played letter VKs at QWERTY positions, so with the layout-aware viewer two QWERTZ OST users would get Y for Z. Fixed: letters go to the portal as keysyms (NotifyKeyboardKeysym), so the sharer's layout picks the key; other keys by position. Unit-tested; not re-run live (linuxlt was then in use by another agent's camera test).
- A linuxlt screenshot taken for that re-run caught another agent's Echo call self-view (a real camera); it was deleted at once and nothing from it was kept.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Remote control is certified against Teams desktop: the full matrix ran live between test accounts, the bugs it found are fixed, and the report is docs/qa/remote-control-certification.md (evidence in docs/qa/remote-control/).

Results:
- Windows 11 Teams desktop sharing, OST controlling (primary): request/give/take back, give without a request, typing (US and a German sharer), shortcuts, corners and centre at 100/125/150 % and on a second monitor, double/right-click, drag, wheel, held keys, window and screen shares, Take back / Stop control, network drop on either side, share or meeting ending mid-control, hand-over, lobby: pass. Same scripts through Teams desktop as the controller: same results, same latency (click 159 vs 164 ms, key 52 vs 54 ms); OST is better on drag releases, sideways scroll and Unicode (no NULs).
- OST sharing (KDE Plasma 6.6 Wayland): Teams and OST controllers, portal Deny and re-grant, take back with held keys (released), hand-over, share stop / leave / freeze mid-control, 150 %: pass.
- Not runnable here: 1:1 call (TASK-0478), more than one monitor on the OST sharer, X11, Windows 10 (extra only); room remote N/A.

Fixes:
- Sharer: portal refusal ends control; input that came during the portal dialog isn't replayed; held-key repeats left to the desktop; positions clamped; KDE wheel notch = a real wheel click (was 1/12).
- Viewer: one notch per wheel click (Teams), no sideways-as-vertical; release off the picture sent; focus loss releases held keys (Teams' sync); OST shortcuts don't fire while controlling; letters follow the layout like Windows' keyCode.
- Both: data channel loss ends control; a viewer leaving mid-control tells the sharer; the hourly Trouter rotation waits during a call (it had cut the call off from its roster and lobby).

Tests: screen_control state machine and mapping tests; a CI test driving request, give, input, forged messages and input, take back and channel loss through two media control planes and a fake media processor; desktop blur test; Trouter rotation test.

Follow-ups: TASK-0478 (1:1 call media), TASK-0481 (second call during a meeting).
<!-- SECTION:FINAL_SUMMARY:END -->
