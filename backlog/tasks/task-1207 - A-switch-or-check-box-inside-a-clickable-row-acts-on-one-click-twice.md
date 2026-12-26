---
id: TASK-1207
title: A switch or check box inside a clickable row acts on one click twice
status: In Progress
assignee:
  - '@callbar-agent'
created_date: '2026-12-26T10:30:00Z'
updated_date: '2026-12-26T14:43:00Z'
labels:
  - desktop
  - bug
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A click on a switch or a check box that sits inside a row with its own TapHandler acts twice. Qt 6 delivers one click to every TapHandler under the point when the inner one keeps the default gesturePolicy (DragThreshold, a passive grab): measured offscreen on Qt 6.11 (2026-12-26), an inner default TapHandler fires together with its parent's, whatever the parent's policy; an inner TapHandler with WithinBounds or ReleaseWithinBounds, a MouseArea or a Controls Button fires alone.

So where the row does the same as the switch, a click right on the switch changes nothing (it flips twice), and only a click beside it works; where the row does something else, both happen.

Found on main (coordinator, reading PR #1041, 2026-12-26):
- KeyboardShortcuts.qml, View options, "Highlight shortcuts from other apps" and "Bring shortcuts from other apps to top": SettingsParts.Toggle (its own TapHandler) inside vrow, whose TapHandler flips the same setting: a click on the switch leaves it as it was.
- MeetingForm.qml, the Outlook options' switch rows (osmRow): OutlookSwitch (its own TapHandler) inside a row whose TapHandler calls the same osm.toggled(index): the same fault.
- PersonalFilesTab.qml, a file row's Check (its own TapHandler, toggles the selection) inside the row, whose TapHandler opens the file: a click on the check box selects the file and opens it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A click on the View options switches in Keyboard shortcuts (on the track, on the name, on the row's empty part) changes the setting exactly once
- [x] #2 The same holds for MeetingForm's Outlook option switches, and a click on a file row's check box in Personal files selects it without opening the file
- [x] #3 Every other place in desktop/qml where a control with its own drag-threshold TapHandler sits inside an element with a TapHandler is reviewed, and each one that acts twice is fixed or recorded with the reason it is right
- [x] #4 A QML test clicks the switch, the name and the row's empty part and counts exactly one change each, with a red drill by name
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The inner TapHandlers of the three places in the description take gesturePolicy ReleaseWithinBounds (SettingsParts.Toggle, MeetingForm's OutlookSwitch, PersonalFilesTab's Check; a file row's More too): the click is theirs alone, and a drag that starts on them still scrolls a list around them (measured offscreen, Qt 6.11).
2. desktop/tests/tst_nested_row_taps.qml: clicks on the switch, the name and the row's empty part count one change each; a file's check box selects without opening; a switch row's description link opens with no change. Red drill by name without the policy.
3. #3 stays open in this task: the PR goes in as partial, then the scan's 288 hits are read here one by one, sorted by harm: first where the second action deletes, sends, calls or opens something, a harmless double last; each one fixed (with a test) or recorded with the reason it is right.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scan of desktop/qml on main da5220d81 (2026-12-26, a script reading each file's element tree; not exact: it can take a sibling for a child, so each hit needs reading): 288 places where an element with its own default-policy TapHandler (or a component that has one: Avatar, Toggle, Check, OutlookSwitch, Btn, HeaderButton, CardAction, BarButton and others) sits inside an element whose TapHandler takes the same mouse button; 13 more where the outer handler only takes the focus or closes something were left out. 100 of the 288 are an Avatar, whose TapHandler acts only where the avatar opens a card. Read so far and confirmed: the three in the description. Read and not a fault: PreJoin.qml's speaker button (the scan took the Radio and Toggle before it for its children). Per file: ChatList.qml 33, TitleBar.qml 19, SearchView.qml 17, OneDriveView.qml 14, PhoneAudioDialog.qml 11, EventsView.qml 10, SettingsView.qml 9, PreJoin.qml 9, MeetingForm.qml 9, FileActions.qml 9, ChannelPosts.qml 9, CallsDialPane.qml 8, QuickListView.qml 7, MtmaHub.qml 7, ProfileCard.qml 5, MenuPopup.qml 5, ChannelMeetingsPane.qml 5, OneDriveShare.qml 4, MentionsView.qml 4, ChatBubble.qml 4, OutlookEmailReminder.qml 3, FindPane.qml 3, ComposeBox.qml 3, CalendarView.qml 3, YourTeams.qml 2, WhoReacted.qml 2, TransferDialog.qml 2, ThreadsPane.qml 2, TagsView.qml 2, SearchSuggest.qml 2, ScheduledMeetingCard.qml 2, PersonalFilesTab.qml 2, PeopleView.qml 2, PeopleTagPicker.qml 2, PeoplePane.qml 2, MeetView.qml 2, MeetingReportDialog.qml 2, MeetingRecapsView.qml 2, MeetingPeoplePicker.qml 2, HeroCard.qml 2, GroupPictureDialog.qml 2, EffectTile.qml 2, CreateTeamPage.qml 2, ChannelCalendarTab.qml 2, CallsView.qml 2, AddMembersDialog.qml 2, WorkPlanCard.qml 1, VoicemailTransferPicker.qml 1, TeamSettingsView.qml 1, TagDialog.qml 1, SharingControlBar.qml 1, ShareForm.qml 1, ShareChannelDialog.qml 1, RingOthersDialog.qml 1, RecapWindow.qml 1, RecapShareDialog.qml 1, QuoteCard.qml 1, PersonalEventPage.qml 1, PaPane.qml 1, NewChat.qml 1, ModeratorsDialog.qml 1, MembersView.qml 1, MeetingChatPicker.qml 1, MeetingChatOptions.qml 1, ManageAppsView.qml 1, KeyboardShortcuts.qml 1, HoverCard.qml 1, ForwardDialog.qml 1, FileCard.qml 1, EventPeoplePicker.qml 1, EditTeamDialog.qml 1, DraftsView.qml 1, DatePickerField.qml 1, CrossPostDialog.qml 1, CreateChannelDialog.qml 1, Conversation.qml 1, ContextlessDialog.qml 1, ChannelModeration.qml 1, ChannelFiles.qml 1, BreakoutRoomsPane.qml 1.

Built so far (#1050): on task-1207-nested-tap (969d79ba4, on main 5770c42cf with #1041's name and On/Off taps): #1, #2 and #4 below; #3 open: the scan's other places are read here after this PR, sorted by harm.
- #1, #2, #4 (2026-12-26, laptop, offscreen qmltestrunner Qt 6.11, tree 969d79ba4): tst_nested_row_taps.qml 6/6 pass: View options' "Highlight shortcuts from other apps": a click on the switch, on the name and on the row's empty part change the setting once each; an Outlook option's switch and its row toggle once each; a file's check box selects the file and doesn't open it, More doesn't open it, a click on the row opens it once; a switch row's description link opens once and changes nothing. tst_settings_view_rows.qml (#1041's test of the name and On/Off taps) 6/6 pass.
- Red drill by name: without the three policies, test_view_options_switch_name_and_row_each_change_once fails "a click on the switch: one change" (Actual 2), test_outlook_option_switch_and_row_each_toggle_once fails (Actual [1,1]), test_file_check_box_selects_without_opening fails "the check box doesn't open the file" (Actual 1); without More's policy alone, that test fails "More doesn't open the file". With them back: 6/6.

Built so far (#1061): on task-1207-nested-tap-3 (518589e14, on main cc18617c3): #3, every other nested tap in desktop/qml reviewed; the 61 that acted twice fixed.
- #3 (2026-12-26): the scan's 296 places on main da5220d81 each read; the table, with file:line of the outer and inner handler, the verdict and why, is docs/qa/nested-taps-review-da5220d81.tsv: 185 right (the outer handler never sees the point: its own popup, a sibling laid out beside it, guarded by enabled/visible, or a scan error), 36 harmless (the outer tap only restarts a timer) and 13 benign (it only moves focus), 61 acted twice, each fixed with ReleaseWithinBounds on the inner handler.
- Tests, each red on the old code: tst_nested_taps_sends, _recap, _joins, _events, _calls, _opens, _proof, _proof_rename, _proof_form (a press-drag from a fixed button still scrolls the list or moves the tile). ghbuild qml-tests (Qt 6.10.2): all 162 files pass; qmllint 0 above the baseline; harness-tests identity_mask and a_player_page_gets_its_profile_before_its_address pass.
- The recap's player is PinnedPlayerWeb.qml, loaded by its address while there is a recording; PinnedPlayerWeb sets its address after the shared profile. Open: a live look that a recap still plays (a second recording in the same window, and the page ending with the window), in callbar's next Teams/OST slot.
<!-- SECTION:NOTES:END -->
