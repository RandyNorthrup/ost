# Store, in-context Store (Add agent) and Teams' live settings

Measured on winpc on 2026-11-09 against Teams 26276.513. The sources are:

- the dialog's DOM (read-only CDP);
- a startup network capture;
- the worker's IndexedDB caches;
- Teams' bundles: `services-io-store-apps`, and the web worker's `inner_b`, `inner_c` and `inner_services_i` chunks;
- the burnt-in `config-prod`.

## 1. Teams' live settings (ECS)

At start, Teams desktop's settings provider asks:

`GET https://config.teams.microsoft.com/config/v1/MicrosoftTeams/49_1.0.0.0`

The request needs no auth. Its query parameters, in order:

- **Client:**
  - `environment=prod`, `experience=react-web-client`, `buildType=production`, `virtualization=`;
  - `browser=edge`, `browserVersion`, `osPlatform=windows`, `wipChannel=`, `wipRing=`, `osVersion`;
  - `isOcdi=false`, `isPwa=false`.
- **User:** `id` and `aaduserid` (the object id), `tenantId`.
- **Build:** `experienceBuild` (the web build, 26101515220) and `desktopVersion` (26276.513.5241.9675).
- **Licence and region:**
  - `teamsLocale=en-us`;
  - `teamsLicenseCategory` (authz `licenseDetails.experimentationTeamsLicenseCategories`, e.g. TeamsSmb);
  - `mtmaCount=1`;
  - `TeamsMeetingRoomLicenseCategory` (None when empty);
  - `Region` (amer);
  - `TeamsLicenseCategory` (SmbLicense is sent as TeamsSmb).
- **Session:** `sessionId` and `clientId` (per-session ids).
- **Agents:** `agents=TeamsNorthstar,TeamsBuilds,Segmentation,TeamsNorthstarUserOverrides`, then `ECSCanary=1`.

The reply (about 430 KB) holds the agents plus `Headers` (with an `ETag`) and `ConfigIDs`.

- A setting is read from TeamsNorthstarUserOverrides, then TeamsNorthstar (namespace, then key). Teams' burnt-in `config-prod` defaults sit underneath.
- Without the licence filters, the reply lacks whole namespaces, such as `extensibility`.
- OST reads authz `licenseDetails` (`teams_cli::auth::skype`) and keeps it in the config. `teams_cli::api::ecs` makes this request, caches `ecs.json` with its ETag, and serves `setting(ns, key)` and `segment(key)`.

## 2. Store data

### Store content
- **The doc:** `https://res.cdn.office.net/teamsappdata/evergreen-assets/storecontent/{link}.json?ts={floor(now / 7200000)}`.
  - `{link}` is `apps` + `/smb` for SMB users (`/edu` for student or teacher licences) + `/` + ECS `extensibility.storeAppsCollectionsDoc`.
  - The doc is `Enterprise/NewStoreCustomization/storev3` for ost-test1; the burnt-in default is `storev2?v=2`.
  - A query in the doc goes after `.json`.
  - It is cached 480 minutes (`storeContentCollectionsMaxAgeInMinutes`).
- **Collections:** `collectionsList[] {id, order, group, isInFeed, feedOrder, title, subtitle, description, templateType, isHidden, itemsList[{id, title}]}`.
  - A collection whose single item has the collection's own id is a linked category.
  - Others list their apps.
- **Base collections:** the burnt-in `storeAppsCollections` (collectionId, title key, linkedEntities, group, order, feedOrder, activeFlags, nav…). The content doc overrides order, title and visibility per id (the worker's merge `_`).
  - Linked entities name catalog categories.
  - copilotplugins links `cp_copilotExtensions` when enableCopilotExtensions and enableStoreWorkerDataProvider are on, otherwise `cp_copilotPlugins`.

### Ranked catalog
- **Request:** `POST {middleTier}/beta/users/apps/store` with headers `x-client-ui-language`, `x-ms-client-caller` and `x-ringoverride`. The body is:
  - `appCategories[]` and `defaultAppsSortType: "RankedByLocale"`;
  - `appsStoreOptions {includeIndustries, includeSuggestedApps, includeSubscriptionApps, includeTotalAppsCount, includeFrequentCollaboratorsApps, includePluginsForCopilot, includePreinstalledApps, includeAgentBlueprints}`.
- **Reply:** `appCategoriesDictionary {category: {apps[{id, metaCapabilities, ranking, rating{average, count}, version}], totalAppsCount, blockedAppsCount}}`.
  - `all` and `popularApps` hold the whole ranked catalog (3305 apps).
  - The `cp_*` capability categories come back only with an `appFilter`.
- **Search:** `POST {middleTier}/beta/users/apps/search` with `{searchQuery, includeOpenAiPlugins, includeSharedApps}`.
- **App fields** (name, developer, icon, descriptions, scopes) come from the catalog definitions (`beta/users/apps/definitionsv2`, see app-details.md).

## 3. In-context Store ("Add agent to the chat", `in-context-store-dialog`)

- **Opens from** the @ picker's "Add agent to the chat" (group chats) or "Add agent to the channel".
- **Collections:** ECS `extensibility.inContextStoreCollectionIdsOverwrite[kind]` gives the ids in order (`app:co:{collectionId}`).
  - The kind is `BotGroupChat` for a group chat and `BotTeam` for a channel.
  - For ost-test1, BotGroupChat is copilotplugins, tenantapps, suggestedapps, abcbot4, popularapps, abcbot1, productivity, abcbot2, abcbot3, microsoft, education. A collection hidden in the Store still shows here.
- **Apps:** only apps whose bot supports the conversation's scope (GroupChat; Team for channels). For example:
  - Workday, ServiceNow Otto, monday.com, Dropbox and Mural are Personal-only and were left out of Agents;
  - Jira, Confluence Cloud, Adobe Acrobat, Box, Asana and so on kept the catalog ranking.
- **Layout** (CSS px; the dialog is 901.3 × 647.3, radius 8, white):
  - **Search box:** "Search for agents and bots", 836 × 32 at (32, 32), #F5F5F5, radius 4, search icon 20 at the right. The focus line is brand.
  - **Top grid** (`in-context-grid`): 100 × 96 tiles (radius 6). Each has a 48 px round icon 6 down and the name 12/16, centred. It shows the bots the user already has (Power BI, Updates).
  - **Divider:** "Add a new agent or bot" (16/16 semibold #424242) on a centred rule.
  - **Each collection:**
    - a header row 78 tall: title 12/16 semibold (H2) and "See all" (12/16 semibold #4F52B2) at the right;
    - three cards 834 × 86, 12 padding, radius 4, white (hover #F5F5F5), 98 apart;
    - each card has a 32 px round icon, the name 14/20 bold, a 20 px badge (agent sparkle), the short description 12/16 and the rating (16 px star, bold average 12/16 and "(N ratings)").
  - **Footer** (60 tall): manage-apps (32 × 31.3, bottom left), Close (96 wide) and "Get more apps" (brand, 118.8 wide).
- **See all:**
  - The heading is the collection title, 12/24 semibold.
  - The full list follows, in cards 848 × 122 with 134 between them. Each card has the developer (12/16) under the name, the description at 166 and the rating at 192.
  - A Back button sits at the bottom left.

### Adding an agent (captured on winpc, adding Polls to OST group test)
- Clicking a card opens the app's details in place of the Store. A back arrow at the top left returns to the Store. "Add" adds the app to the conversation.
- **Requests:**
  - `POST {mt}/beta/users/apps/entitlements`, for you (when you don't have the app);
  - then `POST {mt}/beta/chats/{threadId}/apps/entitlements`. For a channel this is the team's endpoint, with `X-Ms-Appinstall-Channelid`.
  - Each body is the app's definition (as batchedDefinitions returns it). Each reply is `{value: {id, state: "Installed", installedVersion, …}}`.
- **Afterwards:**
  - A bot that only sends notifications gets "About this bot": "This bot sends notifications only. You're not able to chat with or @mention it." with OK.
  - Other bots start an @mention in the compose box.
- **In the chat:**
  - The bot's own AddMember / DeleteMember events are not shown.
  - The app's events are shown instead: `ThreadActivity/AddCustomApp` reads "{name} added **{app}** here." and `DeleteCustomApp` reads "{name} removed {app} from the chat.", both with the Apps icon.
  - The first time, Teams may add "Try an action below to see how it works." with the app's action buttons.
- **Manage apps ▸ Remove** sends `DELETE {mt}/beta/chats/{threadId}/apps/entitlements/{appId}` after "Remove {app}? Are you sure you want to remove {app}?".

## 4. The Store (Apps)

Measured on winpc on 2026-11-09. OST: `StoreView.qml`, plus `store_home`, `store_page` and `search_store` in `api::store_content`.

### Header
- 60 tall: "Store" (18/24 bold), then the tabs Home, Featured ▾ and Categories ▾ (14/20, 12 × 10 padding, brand underline), then Devices ▾ and the "Manage your apps" button.
- **Featured** is a 256-wide menu of the collections with `navSection` "featured", grouped by `navSubSection` (divided) in `navSectionOrder`: Built for your org | Agents | Popular on Teams, Trending with your peers.
- **Categories** lists the category groups (content `navSection` "category") alphabetically: Business operations, Content and collaboration, Data and learning, IT and developer tools, Navigation and mapping, Productivity, Support and tools.
- Menu icons come from `storeGroupCollectionIconMap`, by "app:co:{id}" or by title key: Guest, Agents, StarEmphasis, ArrowTrending, Building, ChatMultiple, DataPie, Code, Map, Briefcase, Headset.

### Banner
276 tall:
- "Do more in Teams" (40/56 semibold);
- "Discover agents and apps that can help you tackle any task." (14/20);
- a 580 x 48 pill search, "Search agents and apps": white, radius 24, a `0 2px 4px rgba(0,0,0,.06)` shadow and a 2 px brand line 12 in from each end at its foot (always shown).
- Behind it (and 24 px into the feed) a 300 tall layer: `linear-gradient(#E8EBFA 80%, #FFFFFF 100%)` with Teams' ribbon pictures at both ends, 345 x 300 and 356 x 300, from Teams' public evergreen assets (`{staticsPath}/evergreen-assets/apps/store/header_ribbon_left.png` / `_right.png`; `_dark` in dark and high contrast; `staticsPath` is `https://teams.public.onecdn.static.microsoft`). They are left out below 720 px. OST loads them at run time (TASK-0358, measured on testpc1 2026-11-27).

### Marks after an app's name (store item `Gt`)
- "Microsoft 365 certified" (ShieldCheckmark 20, drawn at 16) when the item is Certified;
- "Includes an agent and uses AI" (Sparkle 20, drawn at 16) for a Copilot extension (and, with ECS `enableRebrandBotsAsAgents`, any bot; off for ost-test1);
- each in a 26 x 20 box after the name, the glyph 6 in and 3 down, with its words as the tooltip.

### Feed
- The collections with `isInFeed`, by `feedOrder`. The content doc overrides the burnt-in placement and description.
- For ost-test1 the feed is:
  - Added by your org
  - Popular on Teams
  - Agents We Love
  - Productivity tools
  - Built by Microsoft
  - Project management
  - Create effective online surveys
  - Review and approve leaves
  - Education
- Each collection is 90 in:
  - the title (18/24 bold) at 26;
  - the description (14/20 #424242) at 54;
  - "See all" (14/16 semibold, brand) at the right.
- Then up to nine apps, three to a row from 92. Cards are 330 × 128 (104 without ratings), 16 apart, radius 12, with a hover fill. Each card has:
  - a 52 px squircle icon at (16, 16), with a 24 px check circle when you have the app;
  - the name (16/20 semibold) at (84, 21);
  - two lines of description (14/20) at 45;
  - the rating (12/16) at 91. `disableRatings` collections (your org's) leave it out.

### Pages
- See all, a menu entry and search open a page: Back (32), the title (30/36 semibold) and the description (16/22).
- Then cards 340 apart, with the developer (12/16) under the name. A category group instead shows its child collections as on the feed.

### The Store doc path depends on the licence
- For SMB users, Teams asks for `apps/smb/…`. Without authz `licenseDetails` OST asked for the Enterprise doc instead, which has different collections and featured entries.
- OST now fetches `licenseDetails` when the config lacks them (`api::ecs::license`).

## 5. Devices (Teams' device store; measured on winpc 2026-11-20, TASK-0077)

OST: `api::devices`, `StoreView.qml` (device pages, the band, the filter),
`DeviceDetailsDialog.qml`, `DeviceCartDialog.qml`, `--store-devices-test`.

### Data
- **Catalog** (no sign-in): with ECS `marketplace.enableCatalogOneCdn` (on),
  `GET {catalogOneCdnBaseUrl}/{catalogOneCdnVersionTTL}/pointer` (e.g.
  `https://res.cdn.office.net/devicescatalog/5mttl/pointer` → `"2026/11/20"`),
  then `…/{catalogOneCdnTTL}/{version}/US_en-us/AllDevices` (510 devices:
  `deviceId, deviceName, manufacturerName, shortDescription, thumbnailImage
  {blobURI, altText}, price, collections[], isFeatured, availabilityStatus,
  certifiedDate, connectionType, wearingStyle, useCase, color,
  accessoryType, fulfillerPartner "UC"…`) and `…/US_en-us/{deviceId}` (one
  device: also `fullDescription`, `images {small, medium, large, actual}`,
  `overview [{Key, Value}]` (Highlights), `techSpecs [{Key, Value}]`).
  Without OneCDN: `{deviceStoreCatalogCDNHost}/catalogdata/US_en-us/AllDevices`.
- **Collections** (ECS `extensibility.storeDevicesCollections`, worker module
  2636): featured 24 (lists `isFeatured`), headsets 9, webcameras 5,
  speakerphones 8, deskphonesandteamsdisplays 7, monitors 11, teamsrooms 6,
  roomsystemsaccessories 10; titles and descriptions are Teams' strings;
  icons (storeGroupCollectionIconMap) Star, Headset, Video, Speaker,
  DeviceMeetingRoom, Desktop, SurfaceHub, DeviceMeetingRoomRemote.
- **Order**: Teams' default sort Availability (Available, LowStock,
  AvailableIn3Weeks, OnBackOrder, OutOfStock, the rest), then the device id
  compared as text (Headsets: 100, 1000, 1004, 1021 …). 147 headsets; 24
  shown, more as you scroll.
- The market: the United States ("USA"; tooltip "Your region is set to
  United States."); prices as `Intl.NumberFormat("en-US", currency USD)`.

### Layout (CSS px, the area right of the app bar)
- The header's Devices ▾ menu (247 wide, 32 px items with their icons).
- A device page: a 28 tall #F5F5F5 band under the header: globe 16, "USA"
  (14/20 semibold #424242), the cart pill flush right (brand, 43.8 x 24, a
  20 px cart and the count 12/16 white). Then, on the lavender page: Back at
  (45.5, 62), the title (30/36 semibold) at (85.5, 60), the description
  (16/22, 580 wide) at 108; the filter button (32, round) 64 under it,
  96.5 from the right; the tiles 74 under that: 239 x 312, radius 12, 255
  apart, four to a row 323 apart: the picture 207 x 160 on white (radius 4)
  at 16, the name 12/16 semibold at 188, the maker 12/16 at 208, the price
  14/20 bold at 232, the short description 12/16 (two lines) at 264.
- Its filter shows Teams' generic tree with only an empty "App features"
  group (Filter / Clear, the group's checkbox); nothing filters (as Teams).
- **Details** (a 720 x 640 dialog): Close (16 px) at (667.3, 20.7); the
  large picture 324.3 x 186.4 at (32.7, 48.7); at 407.3: the name 18/24 bold,
  the maker 14/20 #616161, the price 18/24 bold, "Free shipping in most of
  the US" (12/16 semibold, a van in a 24 px #E8EBFA circle, an info button),
  "Quantity" 12/16 over a 112 x 31.3 dropdown (1–9, 10+) and Share ▾ (Copy
  Link), then Add to cart (112 x 31.3 brand); once in the cart, View Cart
  (brand) and Add to cart (outline). The tabs Overview, Highlights, Tech
  Specs (14/20, 44 tall) at 368.7 scroll to their sections (Overview: the
  short description 14/20 bold and the full one; Highlights: each Key bold
  over its Value; Tech Specs: a table, key 14/20 semibold, value at 162,
  rows on #FAFAFA with hairlines). Footer 72 tall: "Powered by
  UnifiedCommunications.com". Scrolled, Teams pins a compact header (the
  thumbnail, "<maker> - <name>", price, quantity, Add to cart, the tabs);
  OST does too.
- **Cart** (720 x 640): "Your cart" 18/22 bold; columns Item, Item Price,
  Quantity, Price (12/16 #616161); rows 96.7 tall (picture 92.5 x 56.1, name
  14/20 semibold, price, a 83.5 wide quantity dropdown, Delete, the line
  price 14/20 bold); Subtotal with "US" and the amount (18/20 bold),
  "Shipping and taxes will be calculated at checkout."; footer "Powered by
  UnifiedCommunications.com." Privacy | Terms of service
  (unifiedcommunications.com/docs/teams-marketplace/en-us/…) and Checkout
  (265 x 31.3). Empty: "Your cart is empty", Continue shopping.
- The cart lives on the device (Teams' IndexedDB store cart per market; OST
  keeps it in its settings). Checkout (not pressed on winpc) opens Teams'
  DeviceStoreCart dialog with the Client Store app (ECS
  `marketplace.appManifestUC`, personal tab
  `https://clientstore.unifiedcommunications.com/`) in its host, which reads
  the cart with TeamsJS `marketplace.getCart` (answered `[null, cart]`) and
  may change it (`addOrUpdateCartItems`, `removeCartItems`,
  `updateCartStatus`). OST hosts it the same way (app_host.js); unverified
  past opening, since checking out would place an order.

## 6. See all filter (measured on winpc 2026-11-20)
- The collection filter (`collection-filter`, a 32 px round button, 96.5
  from the right, 64 under the page's description) opens Teams' filter tree
  (`store-collection-filter-tree`): "Filter" (14/20 bold) and "Clear" (14/20
  semibold, #BDBDBD until something is picked), then 220 wide columns:
  Availability (Ready to add, Requires approval), Pricing (Free to add,
  Subscription plans available), Certification (Microsoft 365 certified,
  Publisher attested), Supported Channel (Shared Channel, Private Channel)
  in one, App features (Bot, Connector, Agent, Group Chat, Meeting,
  Messaging, Personal, Tab) in the other; each group's title row (14/20
  semibold) checks all its options; rows 34 tall with the 16 px checkbox
  (#616161 edge, radius 2; brand when on) at 184. Only options the page's
  apps have are listed.
- An app's features (worker `KDr`): Personal (every static tab personal),
  Connector, Shared/PrivateChannelTypeSupported (supportedChannelTypes),
  Available / Blocked, Bot, MessageExtension, Tab (+ Meeting for a group chat
  tab in meetingSidePanel / meetingStage), Free / Paid (subscriptionOffer),
  Certified / PublisherAttested (securityComplianceInfo.status),
  CopilotPlugin (copilot capabilities). OST: `store_content::app_features`.
- The page keeps apps with **any** picked option (the worker's
  includedFeatures). Picked options show as pills (brand, 25 tall, radius
  12.5, 14/20 white) left of the button; a pill removes its option. The
  button reads "Filter (n), n filters applied".

## 7. Header buttons, Manage your apps (measured on winpc 2026-11-20)
- At the header's right, 32 x 33.3: "Your agents and apps" (library, 84
  from the right) and "Manage your apps" (gear, 48 from the right). On a page
  the search moves into the header (384 x 32, radius 16, 96 from the right).
- The gear's update badge (26304, testpc1 2026-12-12; TASK-0722): a 6 px dot
  while an installed app has an update you haven't seen, until Manage your
  apps is opened; the gear's tooltip and name are then "App update available"
  or "n app updates available". Teams keeps "seen" in memory (`appsBadgeRead`);
  OST keeps which app and version per account (`app_updates_seen.rs`).
- **Your agents and apps**: a page ("See all the apps and agents you added,
  your org added for you, or people shared with you.") with chips Added by
  you, Created by you, Added by your org, Built for your org, Shared with
  you, and your apps as cards.
- **Manage your apps** (GraphQL installedAppsForUser; OST
  `api::manage_apps`, `ManageAppsView.qml`, `--manage-apps-test`): Back, the
  gear tile, "Manage your apps" and the Apps tab; Get more apps, Upload an
  app, Sort (Recently used, A-Z, Z-A), Find by name; rows 65 tall (caret,
  36 px icon, name 14/20 bold, publisher 14/16 #616161, ··· = View details,
  Copy link). The list: personal entitlements Installed / AdminPreInstalled /
  InstalledAndFavorited / PreConsented, apps shared with you (`GET
  {mt}/beta/users/apps/entitlements`, enableSharedInstalledAppsInManageApps;
  keyed by app id only, so a shared Planner beside your own Planner is a
  second row, as Teams lists it, winpc 2026-11-21), and apps installed
  in your teams (TASK-0237: the same `aggregatedEntitlements` POST with your
  teams' threads as the body answers `teamsEntitlements` {thread: [{id,
  state}]} with the definitions; `GET {mt}/beta/chats/{team thread}/apps/
  entitlements` only gives the tenant's permanent apps, so SharePoint Pages,
  Forms, Lists and the SharePoint tab app were missing; Installed /
  AdminPreInstalled / InstalledAndFavorited); the multimodal AI bot hidden.
  Sorted by your apps usage (`beta/users/apps/usage` `apps`, the order
  Teams keeps), the rest after in Teams' insertion order (shared, personal,
  then your teams' apps), updates first. Expanded: "Recently used" (i) then "Personal app" and each team
  with Remove (`DELETE {mt}/beta/{users|teams/{thread}}/apps/entitlements/{app}`
  after "Remove {app}?").
- Upload an app: a 600 wide dialog with one card, "Submit an app to your
  org" (a .zip for your admin: `POST {mt}/beta/users/tenantapps/definitions/
  appPackage`, uploadTenantStagedApp). Not submitted from OST in tests.

## 8. App bar and View more apps (measured on winpc 2026-11-20, TASK-0238)

**Data.** The bar and its flyout are your personal apps: `POST {mt}/beta/users/
apps/aggregatedEntitlements?appbarview=userpinned` (body `[]`), each
entitlement with `isAppBarPinned` and `appBarOrder`. The bar shows the pinned
ones by order (Activity 1, Chat 3, Chat-separate 4, Teams 5, Calendar 6, Calls
7, OneDrive 8, Copilot 9 for ost-test1), View more apps the rest. Core ids
(async-entry module 318854): activity 14d6962d…, chat (separate view)
86fcd49b…, simple collab (unified Chat) 3b64df9d…, channel (Teams)
2a84919f…, calendar ef56c0de…, calling 20c3440d…, files 5af6a76b…, Events
a63f7012…, People 7831feaf…, Meeting Recaps 981bbfd0…, Store ac40aa4a…,
Copilot b5abf2ae… (a platform app). Store keeps its own place after the
pinned apps; Copilot opens the Microsoft 365 Copilot app's page full screen.

**Tooltips** (Fluent's Tooltip, read over CDP 2026-11-29, TASK-0407): hovering
an app shows its name and shortcut ("Calendar (Ctrl+3)"; on the web
Ctrl+Shift+3) after Fluent's 250 ms, positioned "after" the button: 4 px right
of the 68 px bar, centred on the button, 28 tall. colorNeutralBackground1, a
1 px transparent stroke (white in High contrast), radius 4, padding 4 11 6,
12/16 colorNeutralForeground1, the depth-8 shadow (0 0 2 and 0 4 8), at most
240 wide. It is a layer of its own, over the chat list or whatever pane is
beside the bar.

**Pinning** (worker `appBarManager`; captured): Pin gives the app the highest
order + 1; Unpin removes it and moves every app after it up one; Move up /
Move down give the app its visible neighbour's order (`reorderApp`: the apps
in between shift one). Each change posts `POST {mt}/beta/users/apps/pinned
{"appBarPinnedApps": [{appId, appBarOrder}, …]}` with the changed apps first,
then every other pinned app; unpinned ones are left out. E.g. Calendar 6 ▸
Move up (unified view, neighbour Chat 3): Calendar 3, Chat 4, Chat-separate 5,
Teams 6.

**Store's Unpin** is the appBar client preference `isStoreUnpinned` (kept on
the device); Store then is the flyout's last row under a divider, with Pin.

**The tile menu** (TileContextMenu, 180 wide here; beside the bar, centred
on the tile): groups split by dividers — Open in new window | About, Share
app, the app's own actions (Chat: New message Ctrl+N, New message in new
window Ctrl+Shift+N; bots: Block bot conversation) | Move up, Move down (not at
the ends), Pin or Unpin | Uninstall | Customize app bar. About and Share app
only for platform apps (OneDrive, Copilot, Word…), not core ones; Uninstall
only when Teams' canBeUnacquired: not core and the state isn't
InstalledAndPermanent, AdminPreInstalled or RequireConsent. View more apps'
rows have the same menu without moves and Customize app bar (Events: Open in
new window, Pin; People and Meeting Recaps: Pin). Icons: open-window,
info, share-invite, arrow-up, arrow-down, pin / pin-off, delete, settings.

**Uninstall** asks "Remove {app}" / "Are you sure you want to remove {app}?"
(Cancel, Remove; 420 wide), then `DELETE {mt}/beta/users/apps/entitlements/
{app}` and reloads your apps.

**Open in new window** is on platform apps with a personal tab (Teams'
enablePersonalAppsPopOut) and on the core apps ECS `core.allowedCoreAppsPopOut`
names (simple collab, chat, channel, activity, calling, events; Calendar via
the M365 calendar's own action). Measured on winpc 2026-11-20: each opens a
946 x 593 window with Teams' 32 px child-window title row (the app's name,
Settings and more) and no app bar; Chat: the whole chat list (280 wide), the
picked chat's header (61) and messages beside it; Activity: the feed (280)
and the item beside it; Calls: its page as in the main window. OneDrive (a
platform app with a personal tab; TASK-0402, winpc 2026-11-30): Open in new
window | About | Share app | Move up | Move down | Unpin | Customize app bar,
and its window titled OneDrive holds the whole app (OneDrive's file browser
frame, 946 x 561 under the title row), so at that width without OneDrive's
left pane (it shows from 1024; see onedrive-rows.md). The window keeps its
own place: the main window's OneDrive can be in My files while it shows Home.

**Block bot conversation** (Unblock when blocked) follows About and Share app
for a platform app with a bot when you have a 1:1 chat with that bot (Teams'
hasBotChat; ECS enableBlockUnblockBotChatForPersonalApps). It sets the chat
thread's `messagingdisabled` property: `PUT {chat}/v1/threads/{chat}/
properties?name=messagingdisabled {"messagingdisabled": "true"}` ("false" to
unblock). The conversations list leaves that property out, so the state is
read from `GET /v1/threads/{chat}`.

**Customize app bar** opens Settings ▸ Appearance (`openSettingPage`,
settingId `app-bar-settings`) with the App bar card in view and focus on Show
app names' switch (its focus outline drawn).

**The flyout**: 300 wide, centred on View more apps, a 268 x 32 search box 15
in and 13 down, rows 269 x 40 on a 42 px pitch from 55 (eight in view, the rest
scroll): a platform app's tile, a core app's glyph in a bordered 28 px tile,
the name at 40.
- A platform app's tile (TASK-0402, read on winpc 2026-11-30) is the app's
  colour icon stretched over a 24 x 24 <img> 4 in from the row's left: its
  background colorNeutralBackground2 (#FAFAFA) shows through the icon's
  clear parts, `border-radius: 50%` with `corner-shape: squircle` (the
  curve |x|^4 + |y|^4 = 1) clips it, and a 1 px colorNeutralStrokeAlpha outline
  (rgba(0, 0, 0, 0.05); offset -1 px) runs inside its edge. So SharePoint,
  Loop, Visio, Excel and PowerPoint (clear icons) sit on a light squircle with
  a faint rim, and Updates and Shifts (square purple icons) are purple
  squircles.

## 9. Quick start ("Let's go", TASK-0358; measured on testpc1 2026-11-27)

Teams' store item click (module 320414, with `enableStoreTileDesignWithoutCta`): an app you have personally opens the app details dialog straight in its ContextlessConfigPicker view; apps you don't have open their details. The view is short (620 tall) when the app has no team, group chat or meeting place (worker features, module 389117).

- **Layout** (520 x 720, radius 8): an accent band 486 x 136 at (16, 0) (`accentColor` 0 → 20% alpha, `#242424` for white; a white-clear-white veil over it); the app's 96 px picture at (211, 56); the name 16/22.86 semibold at 164; "Let's go" 28/40 semibold at 232.8; the line 15/21.43 at 280.8; Open (173 x 32 brand) at 334.3; "Or choose a place to use the app" at 390.3; the search (456 x 40, #F5F5F5) at (32, 435.7).
- **Wording:** Open and places: "How would you like to use this app today?"; Open only: "Let's head straight to the app ..."; places only: "Choose a place to use the app."; the search names the places ("Search for a channel, chat or meeting", "… or …", one alone).
- **Which places an app has** (app details 597282's install options, 512365 `aG` / `Qy`, enableStaticTabsInStore on): channels when the app works in teams (a bot, connector, gallery or static tab with that scope), isn't only a message extension, and has a team bot, connector or static tab, or any tab with no context or the ChannelTab context (gallery or static, whatever its scope); chats when it works in group chats (message extensions count) and has a group chat bot or any tab with no context or the PrivateChatTab context. So Linkando Playbooks (a MeetingSidePanel group chat tab and personal static tabs with no context) offers meetings, then chats, and no channels (Teams web, 2026-11-29). Open (the personal place) needs a personal static tab or bot, or a message extension for the personal scope with a compose box command (one with no context counts; 939871 `Z1` with disableCommandCheckForMessageExtensions off): Facilitator's message extension has no commands, so Teams web shows it no Open, only "Choose a place to use the app." (TASK-0393).
- **Places** (worker resolver `appInstallOptions`): channels of your teams ordered by your last read (consumption horizon), favourite team, General, the teams' order and name, with Teams' reasons a channel can't take the app (archived, owners only, guests, private or shared channels the app doesn't support); chats (muted last; the rule below); the Teams meetings in Teams' calendar store (below), upcoming (soonest end first) then past (latest end first), each place once, then other meeting chats.
- **Which meetings** (TASK-0391; shared worker 40799 `Ge`/`Se`/`ze`/`Ae` read in Teams 26304, and the same code live in Teams web as ost-test1 on 2026-11-29 with a logpoint on the resolver's result and its calendar store read from IndexedDB):
  - The resolver takes `calendarManager.getEvents()`: Teams' calendar store (IndexedDB `Teams:calendar:…`, store `calendar`), not the calendar service. With the Microsoft 365 calendar (`enableM365Calendar`, on for ost-test1; Outlook's calendar keeps its own events, so browsing Teams' Calendar adds nothing to the store, checked live) the store holds the week Teams' calendar sync fetches at the day's first start: `CalendarSync:onStartup`, `U2(new Date)` (this week's Sunday, local midnight) to `MA(e, 6)` (Saturday's local midnight), so Saturday itself is left out. Later starts the same day skip that sync (`enablePrefetchCalendarEventsOnStartUp` with `enableCalendarGCVOptimizations` and a successful sync today), and the store is pruned at most every 8 hours to the week before through two weeks after this one. Calendar push notifications can sync more; not seen.
  - Of those, the Teams meetings (`skypeTeamsDataObj`) with a subject, cancelled or not (there is no `isCancelled` check). A private meeting is keyed by its chat (`cid`) and listed whether that chat has started or not (`enableContextlessConfigUninitializedMeetings`, true for ost-test1: the option carries `isConversationInitialized` false, and after Go Teams calls `showPrivateMeetingConversation`). A channel meeting (`private` false) needs its channel in one of your teams, the team not deleted or archived, a post (`mid`) and an iCalUID. Upcoming first (end not passed, soonest end first), then past (latest end first), each chat or post once.
  - Then the picker (571721 `useGetMeetingOptions`) adds the resolver's chats that are meetings (`isMeeting`). The resolver's chats are the chat rule's: for ost-test1 its 13 chats held no meeting chat, and Teams' "Meeting chats" filter listed none.
  - Searching (any length, the debounced text), the picker also asks `searchMeetings`: `POST https://substrate.office.com/search/api/v2/query` with one `Event` entity request on Exchange (`EntityData`, size 25, `QueryType` "Meetings", scenario "powerbar", the time zone), filtered to events starting before local midnight 30 days ahead and ending after local midnight 30 days back (services-search `addMeetingDateFilter`). From each result's `SkypeTeamsProperties` it adds channel meetings in your teams' channels not listed yet, and private meetings only when their chat is among the resolver's chats (so in practice none it hasn't listed already). The additions stay for later searches until the dialog closes, and are matched like the rest.
  - Live (ost-test1, Sunday 2026-11-29, Teams web in a fresh profile): View more listed Weekly team sync, Weekly docs review, Design review, Release prep, Design review (the channel meeting), Customer demo prep, 1:1 with OST Test 2, Release go/no-go, Team offsite (all day), Server migration, Roadmap planning: the store's 11 events. With test events added, "Canceled: OST TEST 391 cancelled" (cancelled by its organizer, OST Test 2) came first and "OST TEST 391 Sunday past" (that morning) 13th, past the 12-row cap; searching "391" showed both; "OST TEST 391 Saturday" (Saturday 10:00) wasn't in the store or the dialog. Searches for "meeting", "recap" and "calendar" showed no meeting; "review", "sync", "Test 3", "Just me" and "OST" only this week's.
- **Meetings an app can't use** (TASK-0393; picker 571721 `useGetMeetingOptions` with 962312 `l`, 512365 `sC`/`Uu` and 266405 `rD`/`TA`, read in Teams web and checked live as ost-test1 on 2026-11-29):
  - The meeting place shows when the app works in meetings at all (`sC`): a bot for group chats or teams, or a meeting tab for either. A meeting tab is a configurable tab with a meeting context (meeting chat, details, side panel or stage) or the side panel surface, or (enableStaticTabsPhase1, on) a static tab whose contexts include the meeting chat. So a team bot alone (Azure Boards) brings meetings.
  - Every channel meeting and private meeting is listed whatever the app supports. Then the picker checks the app per scope: channel meetings need a team bot, a team connector or a meeting tab for teams; private meetings need a group chat bot or a meeting tab for group chats. A channel meeting the app can't use gets "App isn't supported in channel meetings. Select another meeting." (in place of its channel's own reason); a private meeting "App is made for channel meetings only. Select a channel meeting." ECS's appDetailsExclusionList excludes none of these for meetings.
  - Like any place that can't take the app, these show only while searching, under "Can't add to the following meetings". The row has a disabled radio (border #F0F0F0, colorNeutralStrokeDisabled) and normal text, and a 16 px info icon (#242424) at x 418 of the 456 row, 21 down, whose tooltip (with its arrow) holds the reason. A channel row keeps its team under its name. Rows that can take the app have no icon.
  - Live (Teams web, ost-test1, this week's store): **Facilitator** (a group chat bot) offers chats and meetings. "Design" shows Chats: Design review, Meetings: Design review (the private one), and Can't add: Design review (the channel meeting, "App isn't supported in channel meetings…"). "review" adds Weekly docs review to Meetings; "Weekly" and "sync" list only private meetings. **Loop** (a channel tab that goes on a team meeting's stage) offers channels, chats and meetings. Its Select a meeting lists only the channel meeting. Searching "review" shows Meetings: Design review (channel), and Can't add: Weekly docs review and Design review (private), "App is made for channel meetings only…".
  - Not copied: a race in Teams' picker. The meetings view keeps its rows in state set when it mounts. When the resolver's reply arrives after that (the first open after Teams starts), the state starts empty. The empty-text meeting search (`oj` with "") then adds the channel meetings Substrate finds, and from then on those are the only rows: Teams web's first Facilitator dialog listed no meetings, and its first Power BI dialog only "Design review" (the channel meeting). Opening the dialog again shows them all. OST lists the meetings as the second open does.
- **Which chats** (shared worker module 40799 with `enableAppDetailsConversationsManager` on: its conversations filter is 80647 `Q9` and `we`, then the dialog's `zd`; read 2026-11-27): the chats Teams' chat list shows, so not hidden (Hide's `historyHiddenTime`, Remove chat history's `clearHistoryTime`, until a newer message), not one you left (`lastleaveat` after `lastjoinat`), not a lobby chat, not empty, not a 1:1 with a bot (its bot shows as `28:` in the chat), not a 1:1 with a phone number or an anonymous user, not an external access thread (the thread's `cfet` "true", with enableExternalChatAppAccess; the chat list's conversations don't carry it, OST reads it where it reads the thread), and not a meeting chat (meetings have their own list). A 1:1 with someone on Teams free stays. Muted chats go last.
  - Checked with Power BI as ost-test1 against testpc1 (2026-11-27): Teams lists twelve chats (OST Personal 2, OST Test 3, OST Test 2, Release planning, Docs updates, Design review, Customer feedback, Q1 planning, Team lunch, Marketing launch, Support rotation, OST group test); OST lists the same twelve in the same order, then "OST large chat test". OST used to add three OST TEST 348 chats it had left, "Just me" (cfet) and Workflows (a bot), and to drop OST Personal 2.
  - "OST large chat test" (TASK-0372, Teams web as ost-test1 in headless Chrome, 2026-11-29, logpoints in the worker and the page): the resolver returns it (13 chats, limit `appInstallOptionChatLimit` 1000, not external, `membersLimited` 3), so the chat rule keeps it. Teams leaves it out because of the picker's section cap: `oo` shows at most 12 places of a kind (`C.filter(e=>!e.unsupportedText).slice(0,12)`), and it is the thirteenth. Searching "OST" shows it (it is then within the first 12 that match).
- **Sections as the picker draws them** (module 571721 `oo` / `or` / `ol` / `ot`, Teams web 2026-11-29; every kind, channels, chats and meetings alike):
  - A kind's places: the place picked when the view opened first (the bubbled option: the main view's `useState(() => selectedOption)`, View more's likewise), then those that can take the app, at most 12. The ones that can't (`unsupportedText`: archived, permissions, private or shared channels, channel meetings) are left out unless you search; then they follow in their own section, at most 12, headed "Can't add to the following channels" / "Can't add to the following meetings" (chats never have one), with no View more.
  - Without a search: the kind's title ("Select a channel" …) and View more, always (not only past three rows), then three rows. View more: the kind's 12, under a header naming it ("Chats").
  - Searching: the section is headed by the kind ("Channels", "Chats", "Meetings"), shows up to 12 rows and has no View more. Scope pills sit 16 under the search box (x 32, 8 apart, 24 tall, padding 3/8, 12/16 text, #E8EBFA with its own colour as border, radius round; hovered #DCE0FA with a #C7C7C7 border; picked: #5B5FC7, white text, hovered #4F52B2 with the #C7C7C7 border); a picked pill keeps only its kind, picking it again lets them all back. Sections start 20 under the pills.
  - Chats while searching (`useGetChatOptions` with `enableAppDetailsContextlessInstallPowerBarSearch` on, live): the chats that match (more words matched first), with earlier searches' powerbar chats among them, then, more than three letters and 800 ms after typing, what Teams' powerbar suggests for the text (`searchBoxFetchSuggestions`: `POST substrate …/suggestions?scenario=powerbar`, the title bar's request without its people-centric dimension, Cvid and LogicalId zeros): its Chats group then its top-hit chats not already offered, and the 1:1 chat of each person it suggests (People, then top-hit people), one of each at a time, as Teams' `oh` lets them (yours, not a bot or meeting chat, not external, and a chat you hid too: Teams web added the hidden "OST 0.2.0 release" for "Release" and "OST TEST group call" for "group" on 2026-11-29; OST also leaves out external access (`cfet`) threads, as its chat rule does), added whether their names match or not. Seen live with "Test 2" (OST Test 2's 1:1 added) and "Q1 plan".
  - Local suggestions (TASK-0388, Teams web as ost-test1, logpoints on the worker's suggestion result and its Substrate replies, 2026-11-29): the picker's request takes the resolver's standard route (no scopes), not go-to, so `processedLocalGoToSuggestions` never applies to it. Its groups are Substrate's (`Chat` suggestions become TOPHITS group chats); the worker's IndexedDB search stands in only when Substrate is slower than `localSearchDelayInMs` (1000 ms). Substrate answered every search tried in 0.3–0.4 s. "Just me" adds no powerbar chat in Teams: "Customer feedback" comes from the picker's own match ("me" is in "customer"), as in OST. 14 searches gave the same chats in both (Just me, ost-test2, Personal, group, planning, Docs u, Release, lunch, 348, large, Workflows, Test 3, meeting, sync).
  - The words (571721 `rU`): the text as typed, lower case, without accents (lodash `deburr`), split at each single space, each word once, one-letter words (and a blank) only first. A place counts the words its name holds (`rZ`); a channel adds its team name's count to its own. The search box waits 200 ms (`w2`).
  - The meetings: the calendar store's, then the resolver's meeting chats, which pass the chat rule (not hidden, not left, not empty); a search adds `searchMeetings` hits (above), then matches them like the rest.
  - Not copied either: Teams' web list sometimes repeats a chat a powerbar suggestion found again (e.g. "Q1 planning" twice after searching "Test 2" then "Q1 plan"), and its sort's comparator returns 1 for equal counts (in the searches tried it kept the list's order, as OST's stable sort does). One-letter words after the first don't count ("Test 2" searches "test").
- **Open only** (Teams' `isShortDialog`: no place but personal, e.g. Avatars): 620 tall; the picture and name stay, "Let's go" (286.8), "Let's head straight to the app ..." (334.8) and Open (388.3) sit 54 lower than in the long dialog; nothing under Open.
- **Preferred place** (app details `wt`, Teams 26304 and web): an app's manifest `defaultInstallScope` ("Team", "GroupChat", "Meetings") puts that place first (its section and its scope pill); its heading has "Recommended" (`contextless_config_preferred`) 10 to the right: 80 x 20, radius 4, a 1 px colorBrandStroke2 border (#C5CBFA) on colorBrandBackground2 (#E8EBFA), 10 px semibold colorBrandForeground2 (#4F52B2) centred (Teams web, Polly as ost-test1, 2026-11-29). Searching keeps it ("Channels Recommended"); the "Can't add to …" section and View more don't show it.
- **Sections:** "Select a channel" / "Select a chat" / "Select a meeting" with "View more" (the kind's places, at most 12, under a header naming it, Back in the footer); three 56 px rows each (radio at 52, 32 px picture at 88, name 14/20 at 132, a channel's team 12/16 under it); the picked row #EBEBEB.
- **Scrolling** past 240 (220 without Open) shows a 486 x 88 header: the 48 px picture (radius 6) at (32, 20) and "Choose where to get started" 16/22 semibold at (96, 33).
- **Go** (96 x 40 brand in a 72 tall footer): the app is used there — its tab is set up (the Add a tab configuration) when it has one for that scope, else it is added to the conversation (bots get an @mention, notification-only bots "About this bot").

## 10. Blocked apps, compose-bar pins and private channels' apps (TASK-0640; Teams 26304, 2026-12-09)

**Request for a blocked app.** In the tenant's app-centric management an
app is blocked for whoever isn't in its availability ("Specific users or
groups"); the Store then lists it under "Requires approval". Teams' worker
(`userAppRequestService`, read from Teams 26304's own code on winpc):
- `POST {mt}/beta/users/apps/{appId}/appAccessRequests` sends the request,
  with `{"reasonForRequest": …}` when a reason is given
  (`createUserAppRequestRequest`);
- `GET` on the same address reads yours: `{id, status, createdBy,
  createdDateTime, fulfillmentState}` (`GetUserAppRequestResponseSchema`).
OST: `store_content::request_app` / `app_request`. The admin center lists
the requests under Manage apps ▸ Requested apps. (The tenant had no blocked
app to show Teams' Request dialog with; see TASK-0640's notes.)

Teams' app details for a blocked app, from its own code and en-us strings
(Teams web 26304, 2026-12-09; seen live only once an app is blocked):
- The tenant setting `tenantSettingsV2.apps.appAccessRequestConfig` may
  name an `approvalPortalUrl` (Request then opens that page) and an
  `adminInstructionMessage` (shown instead of the default text).
- The info bar: "You don't have access to this app. Select Request access
  then follow your org's guidance on how to get access." (older flow:
  "This app requires approval from your IT admin to make it available for
  you to add."); the button: Request access (older: Request approval).
- Request access opens a page inside the details dialog: a header (back,
  the app's icon, name and developer, close), "Submit the request for
  {appName} app", "It will be reviewed by the request approver in your
  org. You'll be notified when it's approved or denied.", "Reason for
  requesting access (optional)" over a 200-character box ("This will help
  with my work", "{current}/{max}"), and Submit request (Submitting while
  it goes). A failure shows "Something went wrong." / "We couldn't submit
  your request. Please try again." above the form.
- After it's sent, the button reads Requested (disabled) and the bar
  "Request sent. You'll be notified when your IT admin has approved or
  denied it."; a pending request shows Request in review and "Your request
  is being reviewed. It might take some time for your IT admin to review,
  but you'll be notified when it's approved or denied."

**Pinning an app to the compose bar.** Teams' code still has
`PIN_MESSAGE_EXTENSION` / `UNPIN_MESSAGE_EXTENSION` for a personally
installed app with a message extension (`POST
{mt}/beta/users/apps/messageextensions/pinned` with `[{appId, isFavorited,
order}]`), but Teams 26304's compose box offers no pin: Actions and apps
(the + flyout: Schedule message, Set delivery options, Schedule meeting,
Record video clip, then the apps) has no menu on its apps (right-click and
hover tried on each app, winpc, 2026-12-09), and the compose bar shows no
app glyphs. OST matches that: no pin option.

**A private channel's apps** (Teams web 26304 as the channel's owner,
OST Test Team's "OST TASK-0640 private"): Manage channel has Members,
Analytics, Apps and Tags. Apps lists the channel's own apps
(`GET {mt}/beta/channels/{threadId}/apps/entitlements`, the worker's
`getChannelAppEntitlements`); with none it shows Teams' picture (245 px)
over "Apps are not available yet" (18/26 600), "Go to app store to add apps
to this channel" (14/20) and Open app store (brand, 124 x 32), which opens
the Store. Tags is the team's tags. OST: Manage channel ▸ Apps
(`TeamAppsView` with `channelThread`, `store_content::private_channel_apps`)
and Tags (`TagsView`), for private and shared channels.
