---
id: TASK-0910
title: >-
  Calls: 'in a call on another device' without polling: OST reads the user call
  store every minute while idle, Teams reads it only on pushes
status: Done
assignee:
  - '@calls-agent'
updated_date: '2026-12-20T23:20:00Z'
created_date: '2026-12-19T10:10:00Z'
labels:
  - calls
  - performance
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the compose agent's idle-traffic measurement (OST Test 2 on testpc2, against Teams desktop 26334.1703): in 10 idle minutes OST read the userstore active-calls endpoint (flightproxy) 10 times, and Teams made no requests. The reads come from Main.qml's 60 s Timer calling callBackend.refreshOtherDeviceCalls (other_device.rs, TASK-0399), which backs the banner 'You're in <title> on another device. Want to join on this one?'. Teams reads the store at start, when the app becomes active again, and on ActiveCallStart / ActiveCallEnd pushes (push events 115 / 116, relayed by SlimCore in the desktop app; src/api/active_calls.rs). OST gets no SlimCore pushes, so it polls. Built so far: the store read and the banner (TASK-0399/0408), plus reads at sign-in, on window activation, on a chat push that says a call started or ended (event_hub::call_activity), and 3 s after OST's own call starts or ends. To do: find what tells Teams (web as well as desktop) about a call on another device without polling. Candidates: a Trouter or registrar event type (115/116 through a registration OST makes or could make), a chat-service push, or an endpoint-presence change. Check whether OST already receives it or can subscribe. Then drop the timer and rely on that push plus the existing triggers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What tells Teams about a call on another device is named with evidence (bundle code path and a live capture), and OST receives it (already, or through a subscription it now makes)
- [x] #2 The once-a-minute store read is gone; OST reads the store only on that push and the existing triggers (sign-in, activation, call-activity chat push, own call start or end). Idle for 10 minutes, it makes no store reads, as Teams makes none
- [x] #3 Live: with OST idle, the other device starting a call shows the banner (and ending it takes it down) about as quickly as in Teams
- [x] #4 If no push OST can get exists, that is shown with evidence before any timer is kept, and a kept timer is the slowest that still meets the live check
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-19, Teams' bundle (26304 web build): what tells Teams about a call on another device.
  - ActiveCallStart (115) and ActiveCallEnd (116) reach Teams' JS only as SlimCore "proxied-push-notification" events. calling-electron's SlimCoreElectronCallRegistry._onProxiedPushNotification raises "proxiedPushNotification" {eventId, payload}, and the app's processProxiedPushNotification handles it, registered with eventingService.registerHandlerForExternalEvent.
  - So the pushes come over SlimCore's own native Trouter connection and registration in the desktop app. Teams web, which is pluginless with no SlimCore, has no source for them in this bundle.
  - Next: find SlimCore's registrar registration (appId, templateKey) from a live capture on testpc2, and check whether OST's registrations (TeamsCDLWebWorker, SkypeSpacesWeb, NextGenCalling) could carry 115/116. Also check whether Teams web shows the banner without them (start and activation only).
  - Teams desktop's SlimCore ECS cache (testpc2, sc-tfw/slimcore-ecs-cache.data) names the PNM registrar REST endpoint (https://teams.microsoft.com/registrar/prod/V2/registrations, "PushNotificationRegistrarImpl":"REST"). The templateKey isn't there; it's in the native code.
  - OST already registers NextGenCalling with templateKey "DesktopNgc_2.5:SkypeNgc" and path NGCallManagerWin (src/trouter/registrar.rs), the desktop NGC template, so 115/116 may already reach OST and be dropped. on_call_event drops non-invitation call events at debug level. No "unhandled data frame" line (info level) appears in the 54 saved OST logs on testpc1.
  - Live experiment asked for: OST test3 idle with teams_cli::trouter and calling at debug level, while Teams web as test3 starts and ends a Meet now. Read every frame OST gets.
- 2026-12-20 19:08–19:15 UTC, retry 2: B joined a fresh Meet now of its own on testpc2 (main 22bbd83ee, with the harness js fix).
  - A, test3 idle on testpc1, got a push on its existing NextGenCalling registration (`/v4/f/…/NGCallManagerWin`) at B's join (19:11:49.85) and at B's hangup (19:13:59.84).
  - The push carries the user call store's entry: correlationId, conversationController, groupContext.threadId/messageId, meetingInfo and userJoinTime. That is Teams' UserCallInfo, what SlimCore relays as 115/116, so AC #4 doesn't arise.
- Fix (#812):
  - api::active_calls::is_user_call_push makes on_call_event read the store again.
  - The store is also read again on Trouter connected, message loss and lag (#800's signals), each logged with its cause.
  - The 60 s timer is gone. A read at sign-in replaces its first tick.
  - The test `a_pushed_user_call_entry_is_recognised` fails with the trigger stubbed off (red drill).
- Live re-check, 2026-12-20 22:35–22:52 UTC: debug harness of the branch (bd4a0b24f95329c5) on both boxes; A and B both test3.
  - **IDLE 10 min:** A made 0 store reads; the timer made 10.
  - **LEG 1:** B joined at 22:48:03; A's push re-read showed calls=1 at 22:48:05.6 and the banner was on (otherdevice=yes). B hung up at 22:49:42; A read calls=0 at 22:49:44.8 and the banner went off. That was 2 reads in all.
  - **LEG 2:** B joined, and A read calls=1 with the banner on. Then only A's Trouter socket was dropped (sudo ss -K to the Trouter host; OST stayed active). A reconnected in about 1 s. Both "the push channel connected" and "pushes may have been lost" triggers fired, the re-reads said calls=1, and the banner stayed on. B's hangup push then took the banner down (calls=0).
  - **Checks:** 0 binding-loop lines on A and B. B's meeting chats were hidden and both boxes cleaned; logs, scrubbed, are in ~/.cache/ost-agents/calls/r910d.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST no longer reads Teams' user call store every minute while idle. It reads it, as Teams does, in these cases:
- when a call starts or ends on one of the account's devices (the call store entry pushed to OST's NextGenCalling registration, the push Teams desktop gets as ActiveCallStart/End);
- when pushes may have been missed (Trouter connected again, message loss, lag);
- at sign-in, when the window is active again, after OST's own call, and on the chat push's call event.

Live: 0 store reads in 10 idle minutes instead of 10. The "on another device" banner turned on and off within about 2.5 s of the other device's join and hangup, and it survived a dropped push connection.
<!-- SECTION:FINAL_SUMMARY:END -->
