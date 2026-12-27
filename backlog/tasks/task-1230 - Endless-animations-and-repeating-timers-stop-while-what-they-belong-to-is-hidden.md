---
id: TASK-1230
title: >-
  Endless animations and repeating timers stop while what they belong to is
  hidden
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-26T23:24:00Z'
updated_date: '2026-12-27T02:26:00Z'
labels:
  - performance
  - qml
dependencies: []
references:
  - desktop/qml/AnalyticsView.qml
  - desktop/qml/LoopChromeBar.qml
  - desktop/qml/ReasoningBlock.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An animation written as 'SequentialAnimation on opacity { running: parent.visible; loops: Animation.Infinite; ... }' doesn't read its own item's visible: an animation has no parent property, so the bare name is looked up in the component and gives the parent of the component's root. The animation therefore keeps running while its item is hidden, which costs power for nothing.

Seen by reading the code (2026-12-26): AnalyticsView.qml:161 and LoopChromeBar.qml:128 (loading skeletons). ReasoningBlock.qml:247 has the same line inside an inline component; its effect isn't checked yet. The pattern was confirmed in a small QML test (item hidden, its opacity still animated), not in the app.

Look for every case of the kind, not only these three: running: parent.<x> inside an animation, running: true with loops: Animation.Infinite inside something that can be hidden, and repeating Timers with the same pattern. Read each through the item's own id.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every endless animation and repeating timer in desktop/qml is listed in the notes with what stops it while its item is hidden, or why it has to go on
- [x] #2 AnalyticsView's and LoopChromeBar's loading skeletons run no animation while hidden, and still animate while shown
- [x] #3 ReasoningBlock's spinner is decided by a test: fixed if it runs while hidden, else noted as right
- [x] #4 A QML test counts the running animations of a hidden skeleton: red on the code before the fix, green after
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. List every endless animation and repeating timer in desktop/qml, and read what stops each while its item is hidden
2. Read what shows through the item's own id where nothing does
3. A QML test that counts what moves, hidden and shown, red on main; a Node test that keeps the pattern out
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Done 2026-12-27, for its PR.

#1: the list below, made by a script from the source and the 38 others read one by one. Seven places ran on while hidden and are fixed: AnalyticsView, LoopChromeBar, ReasoningBlock (a bare parent), and ChatList's typing dots, EventsView's event card clock, RecapTemplateEditor's loading lines, ClipEditOverlay's caret (a state alone).
#2, #3, #4: desktop/tests/tst_hidden_animations.qml. On main's QML red: Analytics 5 hidden skeletons moving, Loop header 1, reasoning block 2 finished steps' spinners, chat list 3 dots; the event card's clock and the clip caret red too. On the fix green, 8 runs in a row at a load of 22. All 173 QML test files pass on Qt 6.10.2, and CI's qmllint 6.10.2 has nothing above the baseline and one finding less in three of the files, which the baseline now holds (cloud run lint0782, 2026-12-27, on main 974d456c6).
desktop/tests/hidden_animations.test.mjs: no endless animation or repeating timer may read a bare parent, and an endless animation must read .visible or .opened. RecapTemplateEditor has only this rule: with its old line back the test names RecapTemplateEditor.qml:226.
Not measured: how much power it saves. Not looked at live.

Every endless animation and repeating timer in desktop/qml, 107 (read 2026-12-27 on the fix).

Read whether they show or are open, by themselves (58): AdaptiveCard 556; AgendaTimerRow 56; AnalyticsView 162; AudioFlyout 91; AudioRecapPlayer 146; AudioSettingsPane 98; AudioTestDialog 84, 214; CalendarView 515; CallHealthPane 37; CallWindow 770, 1848, 1853, 2068, 2078, 3732, 6572; CastWindow 115; ChannelCalendarTab 53; ChannelPosts 425; ChatList 2796; ChatNotesTab 52; ClipEditOverlay 165; ContentCameraDialog 189; Conversation 3189, 6520; CopilotPopover 380; CopilotUpsellView 35; DiscoverView 104; EventStagePreview 46; EventsView 734; FaceCaptureDialog 105; LiveMeetingsDialog 45; LoopChromeBar 129; MeetingTile 165; MeetingTimerStrip 64; MessagesLoadError 25; MtmaHub 110; PersonalPeopleView 70; PreJoin 143, 195, 1336; PremiumDialog 331; ReasoningBlock 249, 263; RecapTemplateEditor 226, 373; RecapWindow 949; RoomAutoExit 60; RoomHome 44, 50; RoomRemotePane 113; SettingsView 2829, 3742, 3948, 3965, 3986; VideoClipRecorder 699.

The others, read one by one (38):
- CallWindow.qml:559: ends by itself: clears the reactions, each a few seconds long
- CallWindow.qml:841: stops itself when no participant is shown with a poor connection any more
- CallWindow.qml:6241: has to go on behind another window: hears you speak with your hand raised, then offers to lower it
- CallWindow.qml:6448: has to go on: the held main meeting's time, shown in its own window
- CallWindow.qml:8892: has to go on: watches the call's media path, to reconnect a dropped call
- ChannelAgentToast.qml:49: ends by itself: waits at most 2 minutes for a new team to be listed
- ChatList.qml:1281: has to go on: loads the communities' news (unread) each minute
- ContentCameraDialog.qml:158: stopped as the dialog closes (stopPreview) unless the camera is being shared; at the first stable picture or its time limit
- Conversation.qml:999: ends by itself: only while a call's end in the open chat is younger than the attendance report's delay
- DiscoverWindow.qml:38: ends by itself: at most 20 s after the window closes, for the preferences on their way
- EventsView.qml:324: ends by itself: while the service makes an event's highlights and its page is open
- FaceCaptureDialog.qml:144: stopped in onClosed
- Main.qml:855: has to go on: it trims memory while OST is away (TASK-0492)
- Main.qml:1426: stopped as the new chat goes
- Main.qml:1480: has to go on: the update check, once a day after the first
- Main.qml:2909: has to go on: the live meeting bar comes and goes by the clock on every page
- Main.qml:3180: has to go on: renews the browser sign-in in time
- Main.qml:3375: has to go on: activity in your other accounts, shown on every page
- Main.qml:3529: ends by itself: once the kept first messages are sent
- Main.qml:3889: ends by itself: once the views are made ahead
- Main.qml:4191: has to go on: unloads web apps not used for a while
- NewTeamJump.qml:50: ends by itself: at most 6 tries, 3 s apart, for a new team to be listed
- NotificationBanners.qml:369: only while a banner shows (running reads root.toasts)
- RoomAutoExit.qml:37: only in a Teams Room's connected meeting, for its end; decides itself when to show
- RttBox.qml:52: active is the box's own visible
- StyleMyRoomView.qml:183: gives up as the view hides; at most 10 s
- ThreadsPane.qml:124: ends by itself: at most 6 s
- TitleBar.qml:1547: has to go on: other accounts' state, in the title bar, which every page shows
- VideoClipRecorder.qml:236: closing the recorder ends playing (reset: the stage)
- VideoClipRecorder.qml:318: takes a picture only while recording; closing ends the recording
- VideoClipRecorder.qml:329: closing the recorder ends the recording
- VideoClipRecorder.qml:402: cameraWanted reads opened
- VideoClipRecorder.qml:407: the camera closes with the recorder (cameraWanted reads opened)
- VideoClipRecorder.qml:677: active reads opened
- VideoClipRecorder.qml:1135: not repeating (repeat: false); restarted for each word while the teleprompter plays
- VideoEffectsState.qml:89: has to go on: tells when a video effect applied to your camera stops working
- VideoFilterHost.qml:149: stops itself once the filter is ready or no longer runs
- VoiceCaptureDialog.qml:88: closing the dialog ends listening (onClosed)

Test tools, not made in normal use (11): ChatKeysTest 38; ChatOverlapTest 79; DrivePerfTest 195; FlyoutsTest 98; KbDialogTest 23; KeysTest 19; MenuKeysTest 110; QuickViewsTest 70; ThreadOpenTest 55; VideoItemTest 79, 102.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Seven endless animations and timers no longer run on while hidden: the loading skeletons of Analytics and the Loop header, the spinners of finished reasoning steps, the chat list's typing dots, an event card's clock, the recap template editor's loading lines and the clip text's caret. Nothing visible changes. tst_hidden_animations.qml covers six of them and hidden_animations.test.mjs the pattern in every file. The power saved wasn't measured.
<!-- SECTION:FINAL_SUMMARY:END -->
