---
id: TASK-1359
title: >-
  The two links in the GIF picker's View Terms open by keyboard, in the app's
  language
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-27T23:37:00Z'
updated_date: '2026-12-28T00:05:00Z'
labels:
  - compose
  - keyboard
  - accessibility
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The message box's picker of emoji, GIFs and stickers ends with "GIFs powered by GIPHY" and "View Terms". Since round j of TASK-0857 View Terms opens by keyboard, but the two links in what it opens, Privacy Policy and Terms of Service, are words inside a text: only the mouse opens them, and the keyboard check doesn't see them.

Teams 26334 (read from its code, chunk 610288, module 169558; nothing run): View Terms is a button that opens a popover above it (above-start), and the popover keeps the keyboard (trapFocus: its first link has the focus, Tab goes round). Both links open in the browser (target _blank): https://support.giphy.com/hc/<the app's language>/articles/360032872931-GIPHY-Privacy-Policy and .../360020027752-GIPHY-User-Terms-of-Service.

OST before this task: the same words in the same place. By keyboard the popover took the focus but nothing in it could be reached. View Terms was a link for a screen reader. Both addresses were always the English ones (/hc/en-us/).

Not part of this: Create a team's Privacy list, round j's other spot that is mouse only. It is the shared Dropdown.qml, which TASK-0857's calendar batch makes work by keyboard.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 By keyboard, View Terms opens with the first link focused; Tab and Shift+Tab go round the two links, Enter or Space opens one in the browser, Esc goes back to View Terms
- [x] #2 The links open GIPHY's pages in the app's language, as Teams' do
- [x] #3 The mouse works as before, and View Terms is a button for a screen reader
- [x] #4 QML tests for each, red without the change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A shared part that makes the links inside a Text Tab stops, with the outline on their words.
2. View Terms uses it; the first link has the focus, the addresses follow the app's language.
3. Tests with drills, on both Qt versions.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TextLinks.qml (new, shared) is put into a Text: each <a href> becomes a Tab stop with Fluent's outline on its words, one on each line when the link wraps, and a link for a screen reader; Enter or Space does what a click does. Where the words are is read with Text's linkAt, while the Text is shown, and again when its links change. Other texts with links in OST can use it as it is (Help, the channel's notification dialog, Delete channel: TASK-0857's notes); none of them is changed here.

FunPicker.qml: opened by keyboard, View Terms' first link has the focus, as Teams' popover does it (chunk 421867: it focuses the first thing that can have it). Opened by the mouse the caret stays in the search, as before; Teams moves the focus there too. The language is Qt's default locale, which install_app_language sets to the app's; "en-us" when there is none. Only a whole "de_DE" goes into the address, since it is part of a styled text (its entry in qml_rich_text_allow.mjs is renewed).

Tests: tst_text_links.qml (new) and three cases in tst_fun_picker_keys.qml, green on Qt 6.11.2 and 6.10.2. Ten drills, each red where expected: no first focus, always English, "C" taken as a language, the link role, the outline on the first line only, the part taking the clicks, entities left in the names, no Space, the places not following a link whose address changes, a language taken without matching it whole.

A run of CI's image found two faults, both in the tests. The runner crashed in tst_text_links.qml. That is Qt's fault QTBUG-151325, fixed in 6.12 and not in 6.10 or 6.11: after a named property set (ring.from = …) compiled JavaScript keeps a raw bool where the garbage collector expects a value, and a block or a for loop's next round with a variable a closure uses stores it. A file without any OST code crashes the same way on Qt 6.10.2 and 6.11.2 when the collector is made to run often (QV4_MM_AGGRESSIVE_GC=1). In CI's image (Qt 6.10.2) the old test crashed 5 of 5 times that way, with CloneBlockContext in gdb's backtrace, and the new one 0 of 5. Without the frequent collector neither crashed in 50 runs, so the first crash there, which left no backtrace, has the same shape but isn't proven to be the same one. Qt's bytecode of all of OST's QML has the same order in one more place, the timer in ChannelPosts.qml that marks posts as read; that is a follow-up of its own. The test's loop is written without the closure now. And a click on Terms of Service went to the middle of the box round its lines, which is beside its words where the link wraps. Both files now run the same with DejaVu Sans, with DejaVu Sans Mono and with no font at all.

test_the_caption_editor (TASK-0857) in the same file was red now and then, on main too: its second Return counted on the first drawing not being over. It now asks twice with no events between, and is still red without the guard.

Not checked: GIPHY's pages themselves were not opened, in any language; its site answers a script's requests with 403.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The two links in the GIF picker's View Terms, GIPHY's Privacy Policy and Terms of Service, work by keyboard: the first has the focus when it opens, Tab goes round, Enter or Space opens the page, Esc goes back. They open GIPHY's pages in the app's language, as Teams does, and View Terms is a button for a screen reader. The shared part behind it (TextLinks.qml) does the same for any text with links in it.
<!-- SECTION:FINAL_SUMMARY:END -->
