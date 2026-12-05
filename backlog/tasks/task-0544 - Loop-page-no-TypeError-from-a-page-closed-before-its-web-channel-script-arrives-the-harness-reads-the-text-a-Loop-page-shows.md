---
id: TASK-0544
title: >-
  Loop page: no TypeError from a page closed before its web channel script
  arrives; the harness reads the text a Loop page shows
status: Done
assignee:
  - '@claude'
created_date: '2026-12-05T05:13:00Z'
updated_date: '2026-12-05T05:24:00Z'
labels:
  - bug
  - loop
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in TASK-0543's live runs, on main and with the new bundle: making a Loop component in the compose box logs 'LoopPage.qml:250: TypeError: Property 'start' of object LoopPage is not a function' (the web channel script's request answering a LoopPage that is being destroyed), and --loop-compose-test logs an empty 'typed' line although the typed text shows in the component.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Loop page closed before its web channel script arrives drops the request; making a Loop component logs no TypeError
- [x] #2 The harness's text read (textForTest) returns the text the Loop page shows, including text in nested frames, and says what it found when nothing shows
- [x] #3 Checked live with a test account: the compose Loop test logs the typed text and no TypeError, and a Notes page still loads
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause of the TypeError: LoopPage's Component.onCompleted reads qwebchannel.js with an XMLHttpRequest and its callback calls root.start(). A LoopPage destroyed before the answer comes (seen when a Loop component is made in the compose box) got the callback after its functions were gone. Fix: the request is kept in channelRequest; Component.onDestruction clears its handler and aborts it, and the callback only acts for the current request.
- Cause of the empty "typed": textForTest read only the first iframe's body.innerText. In the compose box that read came back empty though the text showed. It now walks every same-origin frame, nested ones too (to depth 4), joins their drawn text, and when nothing shows says what each frame held (name:text length:editables).
- Live (linuxlt, ost-test1 as spatest; release harness build of this branch):
  - --loop-compose-test --loop-compose-discard: no TypeError (main logged one each run); LOOPCOMPOSE typed "OST TEST 85 loop OST\nLoop body typed in OST" (main logged an empty line); discarded.
  - --loop-test=notes on OST group test with --loop-type: page ready, "typed found", "reloaded found", "removed gone", "removed after reload gone"; no TypeError.
- qmllint --strict (Qt 6.10.2): LoopPage.qml 0 above the baseline.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A Loop page closed before its web channel script arrives now drops the request (no more 'Property start … is not a function'), and the harness's textForTest reads the text a Loop page shows in every same-origin frame, saying what it found when nothing shows. Checked live: the compose Loop test logs the typed text and no TypeError; the Notes Loop test still types, finds, reloads and removes.
<!-- SECTION:FINAL_SUMMARY:END -->
