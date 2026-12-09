# Channel and chat tabs — Teams desktop behaviour (spec)

Source: the Teams client itself (build 26276.513, Windows desktop). Its
modules were read from the published client bundles. They were checked
against the running Windows app on winpc, signed in as ost-test1, through
the WebView2 debugger. Module ids are given so this can be re-checked
against later builds.

## Components (module 454179: tab list and tab item; module 565846: header layout)
- **Tab item** (`Ut`/`Vt`) props: `isActive`, `isLive`, `tabItem`, `isOverflowEnabled`,
  `measuredWidth`, `maxTabWidth`, `moveTab`, `index`, `visualIndex`,
  `canMoveTabLeft`, `canMoveTabRight`, plus drag-and-drop refs.
- The **active** tab with a `submenu` shows a chevron button
  (`data-tid="tab-item-chevron"`). Clicking the active tab, or its
  chevron, toggles the submenu. Clicking an inactive tab dispatches
  `setActiveTabId`, unless the tab has `disableActive`.
- A **right-click** on a tab that has a `rightClickSubmenu` opens that
  menu, whether or not the tab is active.
- **Drag to reorder**: dnd-kit sortable. Tabs with `isNotDraggable` (the
  predefined ones) can't be dragged. Measured on winpc 2026-11-09:
  - The picked-up tab leaves an empty slot; a DragOverlay card follows the
    pointer from the tab's top-left: white (colorNeutralBackground1),
    radius 4, shadow8, padding 10, the name 14/20 #242424, 48 tall, at
    most 15rem wide.
  - "Over" is the tab under the pointer. Movable tabs between the slot and
    "over" slide by the dragged tab's width (250 ms); fixed tabs never
    move, and the dragged slot moves onto a fixed tab's place.
  - Over a fixed tab the card shows Prohibited (12) at the press point +
    (10, 22) (`iconOffset`, in 0.1 rem of a 10 px rem), and a drop there
    does nothing. Esc cancels.
  - A drop calls moveTab with the new index: one PATCH of the moved tab's
    order, as Move left/right.
  - Announcements: "Grabbed {tab}" (". First draggable tab." / ". Last
    draggable tab."), "Moved to beginning/end of draggable tabs", "Moved
    after {previousTab} and before {nextTab}", "Tab dropped", "Cancelled".
- **Move left / Move right flags**, set per rendered tab:
  - `canMoveTabLeft = !isNotDraggable && !isActiveOverflowPlaceholder`.
    It is forced false for the first draggable tab.
  - `canMoveTabRight = !isNotDraggable && index < lastIndex`. It is
    forced false when the tab list has overflowed.
- **Overflow**: tabs that don't fit (by measured width) move into an
  overflow list. Tab list props include `isOverflowEnabled`,
  `isDropdownAtSmallViewports` (at small widths the tabs collapse to a
  dropdown) and `maxTabWidth`.
- **Header layout** (`De`, module 565846) props: `emblem`, `title`,
  `accessories`, `tabsControl`, `fitTitleWidth`, `useEntireWidth`,
  `allowTabsToMoveUnderTitleAtSmallWidths`, `forceTabsUnderTitle`. At
  small widths the tabs move under the title. → TODO: read the exact
  breakpoints in 565846.

## Menu contents (module 277379, `We`; filters in module 542104)
Items are added in this order (`We`, the inputs):

| key | label (en-us) | added when |
|---|---|---|
| Popout | Open tab in new window | entry point is not a meeting, and sdkHostType == "Desktop". A real Page tab uses its own Page popout (`enableChannelPagesPopout`) |
| ExpandTab | Expand tab | entry point is Channel or Chat, and the `disableExpandTabAction` flag is off |
| Reload | Reload tab | always |
| GoToWebsite | Desktop: `stage_view_header_go_to_website_button_label` ("Open in browser"); else `open_in_new_window_button_label` | always |
| copyLink | Copy link to tab (`extension_tabCopyLinkMenuOption`) | entry point is not a meeting |
| ConfigDivider | — | always |
| Rename, Update | Rename; Settings (`platform_tab_update_settings_action_content`) | `isAllowedToUpdateTabs` and the tab is manageable |
| DevicePermissions | App permissions | the tab is manageable, the tab is an ExtensionTab or StaticExtensionTab, and its declared device permissions can be enabled |
| About | About this tab | always |
| MoveTabAccessibilitySection | Move left; Move right | the `enableMoveTabMenuItems` flag is on. Rendered as two items, **disabled, not hidden**, using the flags above |
| RemoveDivider, Remove | —; Remove | `isAllowedToUpdateTabs` and the tab is manageable |

Then each item is kept only if the per-tab filter allows it. A tab with
`baseInfo.isPredefinedTab` gets **no menu**. There are two filters:
- `c` builds the **submenu**, opened from the chevron on the active tab.
- `m` builds the **right-click menu**. It is the same as `c` but leaves out
  Reload and ExpandTab.

Per item, the tab types allowed:
- **Remove, RemoveDivider**: WebsiteTab, ExtensionTab, FileViewTab, PowerBiTab, OneNoteTab,
  LegacyDocumentLibraryTab, FolderTab, the Lists FileViewTab, LegacyWikiTab,
  the other kinds `r.Mp`/`r.LC`, the calendar app tab, and a real Page
  (ChannelPageTab that isn't `isLieChannelPageTab`). All need `isAllowedToUpdateTabs`.
- **Rename, ConfigDivider**: WebsiteTab, ExtensionTab, FolderTab, the Lists FileViewTab,
  LegacyWikiTab, the calendar app tab, and a real Page. All need `isAllowedToUpdateTabs`.
- **Popout**: ExtensionTab, FileViewTab, a real Page, and `r.Mp`; never the app `o.j`.
- **About**: ExtensionTab, WebsiteTab, FileViewTab, PowerBiTab, OneNoteTab,
  LegacyWikiTab, LegacyDocumentLibraryTab, `r.Mp`, `r.LC` and the calendar app tab.
- **copyLink**: ExtensionTab, WebsiteTab, FileViewTab, PowerBiTab, OneNoteTab,
  LegacyWikiTab, LegacyDocumentLibraryTab, a real Page, `r.Bp`, and the calendar app tab.
- **Reload** (submenu only): StaticExtensionTab, ExtensionTab, WebsiteTab, FileViewTab,
  PowerBiTab, OneNoteTab, LegacyWikiTab, LegacyDocumentLibraryTab and the calendar app tab.
- **ExpandTab** (submenu only): the same types as Reload.
- **Update**: needs `isAllowedToUpdateTabs` and `r.eb(tab)`.
- **DevicePermissions**: `r.g_(tab)`.
- **GoToWebsite**: the tab has a website URL (`r._p`) and `!r.n4`.
- **Move section**: always allowed.

## Verified on the live client (winpc, OST Test Team › General, 2026-11-06)
These are the tab items' resolved props, read through the WebView2
debugger, with `[key](kind)` as the client names them:

| tab | order | isNotDraggable | canMoveLeft / Right | submenu (chevron on the active tab) | right-click menu |
|---|---|---|---|---|---|
| Posts | 1 | yes | no / no | none | none |
| Shared | 2 | yes | no / no | expandTab, reloadTab, move section | move section |
| Page | 10 | no | **no** / yes | popOutChannelPage, copyLink, divider, renameTab, move section, divider, removeTab | the same |
| Notes | 10000 | no | yes / **no** | popOutTab, expandTab, reloadTab, goToWebsite ("Open in browser"), copyLink, divider, renameTab, devicePermissions ("App permissions"), aboutTab, move section, divider, removeTab | the same, without expandTab and reloadTab |

- The first movable tab can't move left, and the last can't move right.
  Both items are still shown, disabled.
- Shared (Files) is predefined but still has Expand tab and Reload tab.
  So the `isPredefinedTab` early return applies to Posts and the
  conversation tab, not to Files. → Check which flag Shared carries.
- New Pages are created at order 10 and Notes at 10000. Tabs added
  later take orders between these. OST's renumbering (×100) must not
  collide with them.

## Actions
- **Rename / Remove / Update** dispatch an action through the tab-actions
  hook (`q.r`), with `actionType` set to Rename, Remove or Update, the tab
  and app ids, the conversation and type, and `entryPoint: TabContextMenu`.
  The dialogs live in the `platform-modal` module. Rename's strings:
  `platform_tab_rename_dialog_title`, `platform_tab_rename_input_label`,
  `tab_rename_duplicate_name_error`, `tab_rename_empty_name_error`.
  Remove's: `remove_tab_dialog_remove_button`, `tab_remove_fail_error_message`.
  → TODO: read platform-modal for the dialog layouts and the service calls.
- **Copy link** builds a deep link from the host origin, the tab, a
  chat-or-channel flag, the conversation id, `subEntityId`, the team
  `groupId` and the tenant id (`Se.h`). If the tab has a display name,
  the clipboard gets rich text, so the link reads as the tab's name.
  A WebsiteTab with `enableDeprecateWebsiteTab` copies its website URL
  instead.
- **Copy link, exact format** (modules 137308, 407834 and 428148):
  - Link: `{origin}/l/{kind}/{a}/{b}?{query}`, where origin is the host
    page's (`https://teams.microsoft.com` on desktop) and:
    - kind `channel` (or `chat`): `a` = encodeURIComponent(conversationId), `b` = encodeURIComponent(tab.id);
    - if the tab has an `entityId`: kind `entity`, `a` = the app's definitionId,
      `b` = `_djb2_msteams_prefix_` + djb2(`${definitionId}:${entityId with "+"→" "}`).
  - djb2: `u = 5381; for each char: u = (ToInt32(u) << 5) + u + charCode`, and the result is `u >>> 0`.
  - Query, in this order:
    - `webUrl=` (only when there is a subEntityWebUrl);
    - `label=` (only when there is a subEntityLabel);
    - `context=` encodeURIComponent(JSON `{"subEntityId":…,"channelId":conv}`), or in a chat `{"subEntityId":…,"chatId":conv,"contextType":"chat"}`;
    - `groupId=`;
    - `tenantId=`.
  - Clipboard: HTML `<div itemprop="…"><a href="{link}" title="{link}" data-origin-known="true">{escaped tab name}</a></div>`, plus the link as plain text.
  - A WikiTab has no link.
- **Reload** routes by app: the calendar app, the Lists app, then
  "is it a Page tab?" (`U.yA`), and otherwise re-renders the tab with
  `reloadTabTrigger` toggled.
- **Expand tab** opens the tab full screen (`isFullScreenMode`) and calls
  `expandTabRequestCallback(true)`.
- **Move**: `moveTab(index, visualIndex ± 1)`. The order is saved through
  the middle tier's pinned tabs, `PATCH {mt}/beta/{scope}/{scopeId}/tabs`
  (`UpdatePinnedTabs`, module services-apps-platform). That is verified
  working from OST (commit f82a451).

## Website tabs open in the browser (module 339525; flag `enableDeprecateWebsiteTab`, on live)
With the flag on (as on winpc), a WebsiteTab:
- gets `disableActive: true`, so it never becomes the selected tab and never shows a chevron;
- opens `websiteUrl` in the system browser when clicked (`onWebsiteTab`; "Opening website tab in browser with url");
- has a tooltip: the URL, then a WindowNew icon (module 787554);
- keeps its right-click menu.

So Teams itself shows no website inside the app. OST does the same.

## About this tab (platform-modal `un` / `fi` / `Br`; about-tab-renderer 160381)
- **Surface**: padding 27 / 32 / 42, width 600, radius 8, shadow 64.
- **Header**: the app's name (20 semibold) and a close button ("Close").
- **Body row**: the app's `largeImageUrl` logo, 36×36 with radius 4, then a column with:
  - the description, converted as markdown-it's "zero" profile (link, emphasis, list,
    newline and escape; each line its own block; `[#LI]x[/#LI]` becomes a bullet);
  - the developer's name, linked to `developerUrl`, in brand colour with an underline.
- **Not full trust**: "{{tabName}} needs access to:" in bold, then "Team member's email
  addresses and information that can identify your team and organization name. Data may be sent to a
  third-party service".
- **Privacy line**, when the app has both URLs: "By using this tab, you agree to the developer's
  privacy policy and terms of use.", with both links in brand colour.
- **Source**: the app definition, `GET {mt}/beta/users/apps/definitions/{appId}`.
  Teams' copy of OneNote's text has a stray "{:target=_blank}" after a link that the
  middle tier's text doesn't have. → TODO: find which source Teams' About reads.

## Tab order (worker modules 80574, 66811, 61009)
Constants: `orderLeftWall 100000`, `defaultOrderGap 10000`, `minOrderGap 50`,
`staticTabOrderBeginning 100`, `staticTabOrderGap 100`, `legacyOrderGap 100`.

**Moving** a tab gives only the moved tab a new `order`, saved with one
`UpdatePinnedTabs` PATCH of that tab. `newOrder(i, tabs)`, where `tabs` is
the list after the move and `i` the moved tab's new index:
```
mid(a, b): if a < WALL and b > WALL then a = WALL
           c = (a + b) / 2; f = floor(c); return f > a ? f : c
if i == 0 and len == 1:            WALL + GAP
elif i == 0 (or, in a chat, the left neighbour has no order):
    R = tabs[i+1].order
    R > WALL ? mid(WALL, R) : max(mid(0, R), R - MIN_GAP)
elif i == last:                    max(tabs[i-1].order, WALL) + GAP
else:                              mid(tabs[i-1].order, tabs[i+1].order)
```
**Adding** a tab: `last.order > WALL ? last.order + GAP : WALL + GAP`.

**New tab names** are made unique as `Name (n)`, where n is one more than
the highest existing number, matched case-insensitively against
`^Name$|^Name \((\d+)\)$`.

## Tab types (worker module: app id → kind)
- `com.microsoft.teamspace.tab.web` → webpage-tab (WebsiteTab)
- `…tab.extension` → extension-tab (ExtensionTab)
- `…tab.file` → files-tab
- `…tab.file.staticviewer.{excel,pdf,powerpoint,visio,word}` → files-pin-tab
- `…tab.files.sharepoint` → files-custom-spo-tab
- `…tab.notes` → notes-tab2
- `…tab.classnotes` → notes-class-tab
- `…tab.powerbi` → powerbi-tab
- `…tab.wiki` → wiki-tab
- `…tab.odata` → odata-tab
- `…tab.bot.query` → bot-query-tab
- `44263ed4-f1ac-4e96-93aa-d24dd50459ea` → calendar-tab
- `com.microsoft.teams.callable-channel` → callable-channel-tab
- `5ae80e49-7ada-461a-a6bd-c5df2e0cdb06` (Pages) → channel-page-tab (ChannelPageTab)

Files (`3ed5b337-…`, entityId `FileBrowserTabApp`) is a **StaticExtensionTab**.
That explains its menu: Expand tab and Reload tab only. A legacy OneNote
tab, with settings that include `sectionUrl` and `notebookId`, maps to
**OneNoteTab**. The current Notes app (`0d820ecd-…`, entityId NOTES) is
offered Rename on Windows, so it maps to an app tab (ExtensionTab).
Built-in chat tabs are BasicTab or StaticExtensionTab: Chat (order 1),
Chat Page (`com.microsoft.chattabs.chatnotes`, 3), Q&A and Whiteboard
(6), Storyline (7).

## Channel calendar (calendar-tab; Teams on the web, 2026-12-09)
Microsoft's Channel calendar app (`44263ed4-f1ac-4e96-93aa-d24dd50459ea`)
has no configuration page and no content address: Teams draws both.
- **Adding** it from **+** opens Teams' own dialog (600 x 279): the app's
  icon and "Channel calendar", About, Close; "You're adding a calendar to
  **<channel>** channel." and "All events created and shared to the channel
  will be added to this calendar." (14/20); "Tab name" with the field
  holding "Channel Calendar"; Back and Save. No "Post to the channel".
  Save writes only the thread property:
  `{"id":"tab::<guid>","order":110000,"definitionId":"44263ed4-…",
  "directive":"extension-tab","name":"Channel%20Calendar","type":"tab:",
  "settings":{"subtype":"extension","url":"","dateAdded":"…"}}`.
- **The tab**: a 40 px bar (Today, ‹ ›, "December 2026 ▾" 14/700; at the
  right "+ Add new event" and "Work week ▾"), 60 px day headers (the date
  24/600 #616161, today's 24/700 in brand; the day 12), 81 px hours with a
  dashed half hour, off hours #F5F5F5 and working hours #FAFAFA (today's
  white), the mailbox's work days. Its events come from the team's group
  calendar (`{mt}/v2.0/groups/smtp:<team mail>/calendars/default/calendarView`).
- OST (ChannelCalendarTab.qml) draws the tab natively from the channel's
  meetings (api::channel_meetings, as the channel's Meetings pane), and
  adds it through `add_app_tab` → `add_calendar_tab`. 
- **Events** (a channel meeting made from its Add new event, 2026-12-09):
  2 in from the slot and 16 short of the column's edge; a 4 px brand bar,
  then #DCDFFA (radius 0 4 4 0) with the subject (12/600) and "<place>
  <organizer>" (12, #3D3E78) on 18 px lines from 10 in; while it can be
  joined a Join button (24 tall, brand, 14/600) 8 from the right. A new
  meeting showed only after Reload tab. Add new event opens Teams' New
  meeting form with the channel filled in. The view menu: Day, Work week,
  Week (a check by the current one).
- **The tab's menu**: Expand tab, Reload tab, Copy link to tab | Rename,
  About this tab, Move left, Move right | Remove (no new window, no
  browser, no tab conversation).

## Dialogs (module platform-modal)
Shared header (`dn`):
- the app's icon and name, when given;
- the title as an `h3` in semibold;
- a transparent **"About"** link button (`platform_app_configuration_about_link`) that opens the app's About dialog;
- a transparent **close X**, with the tooltip `platform_app_configuration_close_dialog` and the title.

**Rename** (`Gr`):
- Title: "Rename {{displayName}}".
- Label: "Tab name", with the error text next to it (`role=alert`).
- Text input: focused on open, holding the current name. At its end it shows a validity icon: a green check while the name is valid, a red filled dismiss icon while it isn't.
- Validation, on every change:
  - empty after trimming → "Name is required";
  - longer than **128** characters → "Tab name cannot exceed 128 characters.";
  - equal to an existing tab name (trimmed, case-insensitive) → "You already have a tab with that name. Try a different one."
- **Save** button: primary. Disabled while the name is invalid, and once clicked, so it can't be pressed twice. Enter in the field submits. There is no Cancel button; the header X closes the dialog.
- Saving:
  - GraphQL `updatePlatformTab` with `{threadId, tab: {id, displayName, appInstallScope, settingsForChannelPageTab: {isTabNameSynced: renameSettings.syncTabName ?? true}}, storageOptions}`. So renaming a Page renames the page too, by default.
  - The service behind it is the middle tier's pinned tabs (`UpdatePinnedTabs`).
  - On failure the dialog shows "Unable to save {{tabName}} tab configuration."

**Remove** (`$l`), for a tab with no remove listener:
- Title: "Want to remove this tab?". For a Page, "Want to remove this page?".
- Body: "The {{displayName}} tab will be permanently removed.". For a Page, "The page will be removed, not deleted. You can still access it from Microsoft Loop."
- One primary **Remove** button. It is disabled after the first click, and the label becomes "Removing". There is no Cancel button; the header X closes the dialog.
- On failure the dialog shows "We couldn't remove your tab. Please try later."
- Removing: GraphQL `removePlatformTab(threadId, tabId, tabType, storageOptions, options: {appInstallScope})`, then the client-side `updateTabDeletionResult`.
  - Captured on winpc 2026-11-16 (a website tab in General): the worker
    sends `PUT {chatsvc}/v1/threads/{channel}/properties?name=tab::{id}`
    with `{"tab::{id}": null}`, the same as in a chat (add-a-tab.md). OST
    removes tabs that way.
  - The middle tier's `DeletePinnedTab` (`DELETE {mt}/beta/{scope}/{scopeId}/tabs/{tabId}`) also works; OST used it before.
- A website tab's menu has no "Open in browser" (its `!r.n4` test fails for
  a deprecated website tab): Copy link to tab, Rename, About this tab, Move
  left / right, Remove (right-click, winpc 2026-11-16).
- A tab whose app has a `removeUrl` (remove listeners) shows "remove_tab_with_listeners_dialog_title", with the app's own remove page inside the dialog.

## Measured on the live client (CSS px at 150%, winpc)
- **Menu surface**: padding 4, radius 4, white, shadow `0 0 2px rgba(0,0,0,.12), 0 8px 16px rgba(0,0,0,.14)`,
  sized to its content (about 203 wide for the Notes menu).
- **Menu items**: 32 tall with a gap of 2, padding 6, radius 4, white.
  - Icon 20×20, then a 4 gap, then the label (14/20, #424242).
  - A disabled item's text and icon are #BDBDBD.
- **Dividers**: 1 device px, with 4 above and 4 below.
- The right-click menu opens at the pointer. The chevron menu opens below the tab.
- **Dialog surface** (Rename and Remove): width 600, padding 24, radius 8, white,
  shadow `0 0 8px rgba(0,0,0,.12), 0 32px 64px rgba(0,0,0,.14)`, centred on the window.
- **Dialog header**: starts 19.4 below the surface's padding.
  - Title: semibold, 16.38/20, #242424.
  - Then, at the right: "About", a transparent button 96×31.3 (padding 5/12, text #4F52B2 at 14),
    and the close button, 32×31.3 with a 20px dismiss icon in #424242.
- **Rename**:
  - "Tab name" label, 14/20, 20 below the header.
  - 10 below it, the field: 32 tall, #F5F5F5, radius 4, input padding-left 12,
    the full content width (550.7), and a 20px validity icon 10 from its right edge
    (check in #4F52B2 while valid).
  - 20 below the field, **Save**: primary, 96×31.3, #5B5FC7, white semibold 14, right-aligned.
- **Remove**:
  - The body text, 14/20 #242424, 20 below the header.
  - 20 below it, **Remove**: primary, 96×31.3, right-aligned.

## Expand tab (modules 277379, 339525 `ExpandedTabHeader`; measured on winpc, 2026-11-09)
- Expand routes to the tab with `isFullScreenMode: true`. Anything else that routes (another tab, channel or app) leaves it, and Collapse routes back with `false`.
- The chat list goes; the tab fills everything right of the app rail.
- The channel header gives way to the tab's own `entity-header`:
  - 61 tall, white, with a 0.67 px #E0E0E0 line under it, padding 0 7 0 20;
  - the app's icon, 32 px at 20, 14.2 down: the app's `largeImageUrl` on #FAFAFA, border-radius 50% with `corner-shape: superellipse(2)` (the squircle |x|^4 + |y|^4 = 1);
  - the **tab's** name (h2, 18/25.7 bold, #242424) 20 after the icon;
  - the actions at the right: "Show tab conversation" when the tab can have one, then **Collapse tab** (30 x 44, radius 4, the filled 20 px arrow-minimize in #242424, title "Collapse tab").
- Pixel check (1280 css wide in both): icon 88,62 to 120,94; "Shared" glyphs 141.3,72 to 197.3,85.3; the collapse glyph 1250,70 to 1266,86. OST matches within a pixel.

## Open tab in new window (popOut; measured on winpc, 2026-11-09)
- An app tab (ExtensionTab, FileViewTab) opens in a child window, 946 x 593 css:
  - Teams' child-window title row, titled "<team> / <channel>". Its Settings and more menu has Pin window on top (Ctrl+Shift+T), Zoom and Report a problem.
  - The `entity-header` as above, but with the **app's** name ("OneNote", 18/25.7 bold, black) at 72 and the icon at 20, 14.2 down.
  - Header actions (`PlatformTabHeader`, worker list), each 30 x 44, padding 12 5, a 20 px icon in black:
    1. Show tab conversation (32 x 20, when the tab can have one);
    2. Reload tab (`reload`), always;
    3. Go to website (`goToWebsite`), when the tab has a website URL;
    4. Copy link (`copyLink`, no title);
    5. About this tab (`aboutTab`);
    6. App permissions (`devicePermissions`), when the app asks for device permissions.
  - The tab's content under the header.
- A channel Page (`popOutChannelPage`) opens in a 946-wide window titled with the product's name ("Microsoft Teams"; "OST" in OST). It has no tab header: the Loop page's own row (the page's icon and title, then Shared locations, Copy component, See who has access) and the page fill it.

## Tab conversation (measured and captured on winpc, 2026-11-09)
- **Which tabs:**
  - app and website tabs (`canHaveTabConversation`) have one;
  - a channel Page, Posts and Shared don't;
  - the middle tier lists the root post as the tab's `messageId` ("0" while there is none).
  - Its source is the channel thread's `tab::{id}` property, `replyChainId`.
- **Button:** `btn-tab-conversation`, 32 x 31.3, just before Meet now in the channel header.
  - "Show tab conversation" / "Hide tab conversation"; the Chat icon, filled and brand while the pane is open.
  - In the tab's own window it is the first header action (32 x 20).
  - The expanded tab header showed none for Notes.
- **Pane:** `end-slot-conversation-pane`, 360 wide, a 0.67 px #E0E0E0 line on its left.
  - Header: 61, padding 0 20, "Conversation" 16/22 semibold, Close 32 x 21.3.
  - **No conversation yet:** centred, the 40 px chat glyph; 30 below "Go ahead and start talking!" (16/22 semibold); 15 below "Whatever you post here will also show up in the main channel." (14/20, 340 wide); 15 below "Start conversation" (brand, 31.3, padding 5 12).
  - **Then:** the thread as a chat (bubbles, yours on the right) with "Reply in thread".
- **Start conversation** (captured), in order:
  1. `POST {chatsvc}/v1/users/ME/conversations/{channel}/messages`: Text "Added a new tab at the top of this channel. Here's a link.", with `properties.files` holding the tab as a `deeplink` file (itemid / id = the tab id, fileName / title = its name).
  2. `PUT {chatsvc}/v1/threads/{channel}/properties?name=tab::{id}` with `{"tab::{id}": "<the property's JSON with replyChainId = the new post>"}`.
  3. `PUT …/conversations/{channel}/rcmetadata/{root}` with `{"ch": root}`.
- **The tab card** (`deep-link-chiclet-{name}`):
  - white, radius 4, a 0.67 px #F0F0F0 border, shadow 0 2 4 -0.75 rgba(0,0,0,.12), padding 7 3 7 11;
  - the app's icon (38, radius 4) and the tab's name (14/20 semibold) at 60.7;
  - the bubble's width; clicking it opens the tab.

## Reload tab
- Teams renders the tab again (`reloadTabTrigger`), so its own state goes.
- In OST:
  - Shared opens the channel's folder afresh;
  - a Page reloads its web view.

## OST status against this spec
- [x] Rename, Remove and Move through the middle tier's pinned tabs, as Teams does.
- [x] Chevron only on the active tab, and only when the tab has a menu; a right-click menu on any tab.
- [x] Item order and visibility exactly as above, per tab type; Move left/right disabled, not hidden.
- [x] Rename and Remove dialogs matching platform-modal (the empty, 128-character and duplicate name errors).
- [x] Copy link byte-identical to Teams' clipboard; Open in browser opens the tab's website.
- [x] Reload, Expand and Open tab in new window (the header, the window and its actions, as measured); About and App permissions.
- [x] Show tab conversation: the header button, the pane, Start conversation, the tab card, and replies (TASK-0079).
- [x] Overflow ("+N" and the open tab's name).
- [x] Drag to reorder, not on predefined tabs (TASK-0080).
- [x] Settings (`updateTab`) for configurable app tabs (TASK-0191, below).

## Settings (updateTab; measured on winpc 2026-11-20 with SharePoint)
- Offered (after Rename) for an ExtensionTab whose app's
  `galleryTabs[0].canUpdateConfiguration` is true (Teams' tabPermission
  .canUpdateConfig; module 189744 `eb`), a CalendarTab likewise, a
  FileViewTab always, never a website tab while enableDeprecateWebsiteTab
  is on; it needs isAllowedToUpdateTabs. Icon: Settings.
- The dialog is the app's configuration dialog (platform-modal): 600 x
  602.3, the header (the app's icon and name, About, Close; named "<app>
  settings dialog"), the configurationUrl framed 550.7 x 412 at (24.7,
  93.9) with the tab's context (frameContext settings), and a footer with
  only Save (96 x 31.3, at 454.7 of 550.7; off until the page reports a
  valid setup).
- Save posts `settings.save`; the page answers `settings.setSettings
  [{contentUrl, websiteUrl, entityId, suggestedDisplayName}]` and
  `settings.save.success`; Teams rewrites the tab's channel-thread
  property in place (`PUT {chatsvc}/v1/threads/{channel}/properties?name=
  tab::{id}`: `settings.url`, `websiteUrl`, `entityId` replaced; the name and
  `dateAdded` kept, the suggested name ignored) and the tab's page is
  framed again at the new address (beforeUnload, readyToUnload, load).
- OST: `api::tabs::menus` (AppFlags.can_update_config), the tab's
  `config_url`, `TabConfigDialog.startUpdate`, `--tab-settings-test`.
