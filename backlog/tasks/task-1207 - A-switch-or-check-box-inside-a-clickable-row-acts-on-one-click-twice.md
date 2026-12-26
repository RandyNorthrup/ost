---
id: TASK-1207
title: A switch or check box inside a clickable row acts on one click twice
status: To Do
assignee: []
created_date: '2026-12-26T10:30:00Z'
updated_date: '2026-12-26T10:31:00Z'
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
- [ ] #1 A click on the View options switches in Keyboard shortcuts (on the track, on the name, on the row's empty part) changes the setting exactly once
- [ ] #2 The same holds for MeetingForm's Outlook option switches, and a click on a file row's check box in Personal files selects it without opening the file
- [ ] #3 Every other place in desktop/qml where a control with its own drag-threshold TapHandler sits inside an element with a TapHandler is reviewed, and each one that acts twice is fixed or recorded with the reason it is right
- [ ] #4 A QML test clicks the switch, the name and the row's empty part and counts exactly one change each, with a red drill by name
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scan of desktop/qml on main da5220d81 (2026-12-26, a script reading each file's element tree; not exact: it can take a sibling for a child, so each hit needs reading): 288 places where an element with its own default-policy TapHandler (or a component that has one: Avatar, Toggle, Check, OutlookSwitch, Btn, HeaderButton, CardAction, BarButton and others) sits inside an element whose TapHandler takes the same mouse button; 13 more where the outer handler only takes the focus or closes something were left out. 100 of the 288 are an Avatar, whose TapHandler acts only where the avatar opens a card. Read so far and confirmed: the three in the description. Read and not a fault: PreJoin.qml's speaker button (the scan took the Radio and Toggle before it for its children). Per file: ChatList.qml 33, TitleBar.qml 19, SearchView.qml 17, OneDriveView.qml 14, PhoneAudioDialog.qml 11, EventsView.qml 10, SettingsView.qml 9, PreJoin.qml 9, MeetingForm.qml 9, FileActions.qml 9, ChannelPosts.qml 9, CallsDialPane.qml 8, QuickListView.qml 7, MtmaHub.qml 7, ProfileCard.qml 5, MenuPopup.qml 5, ChannelMeetingsPane.qml 5, OneDriveShare.qml 4, MentionsView.qml 4, ChatBubble.qml 4, OutlookEmailReminder.qml 3, FindPane.qml 3, ComposeBox.qml 3, CalendarView.qml 3, YourTeams.qml 2, WhoReacted.qml 2, TransferDialog.qml 2, ThreadsPane.qml 2, TagsView.qml 2, SearchSuggest.qml 2, ScheduledMeetingCard.qml 2, PersonalFilesTab.qml 2, PeopleView.qml 2, PeopleTagPicker.qml 2, PeoplePane.qml 2, MeetView.qml 2, MeetingReportDialog.qml 2, MeetingRecapsView.qml 2, MeetingPeoplePicker.qml 2, HeroCard.qml 2, GroupPictureDialog.qml 2, EffectTile.qml 2, CreateTeamPage.qml 2, ChannelCalendarTab.qml 2, CallsView.qml 2, AddMembersDialog.qml 2, WorkPlanCard.qml 1, VoicemailTransferPicker.qml 1, TeamSettingsView.qml 1, TagDialog.qml 1, SharingControlBar.qml 1, ShareForm.qml 1, ShareChannelDialog.qml 1, RingOthersDialog.qml 1, RecapWindow.qml 1, RecapShareDialog.qml 1, QuoteCard.qml 1, PersonalEventPage.qml 1, PaPane.qml 1, NewChat.qml 1, ModeratorsDialog.qml 1, MembersView.qml 1, MeetingChatPicker.qml 1, MeetingChatOptions.qml 1, ManageAppsView.qml 1, KeyboardShortcuts.qml 1, HoverCard.qml 1, ForwardDialog.qml 1, FileCard.qml 1, EventPeoplePicker.qml 1, EditTeamDialog.qml 1, DraftsView.qml 1, DatePickerField.qml 1, CrossPostDialog.qml 1, CreateChannelDialog.qml 1, Conversation.qml 1, ContextlessDialog.qml 1, ChannelModeration.qml 1, ChannelFiles.qml 1, BreakoutRoomsPane.qml 1.
<!-- SECTION:NOTES:END -->
