// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "cell_rows.mjs" as CellRows
import "focus_onward.mjs" as FocusOnward
import "key_press.mjs" as KeyPress
import "mark_key.mjs" as MarkKey

// Teams' channel Meetings pane (View meetings in the channel header's
// meeting menu and its ··· menu; measured in Teams on the web as OST Test 2,
// OST Test Team ▸ General, 2026-11-27), on the right with a line on its
// left:
// - the header (61): "Meetings" (14/20 semibold) 20 in, 16 down; Close
//   (32) 16 from the right;
// - the filters (45 tall, pills 24 tall from 12 in, 4 down, 8 apart; see
//   Pill): Date ▾ (Today, Yesterday, This week, This month, or a From / To
//   range) and Organizer ▾ (a people search over the team);
// - the meetings, oldest first, grouped by month ("December 2026", 12/17
//   #616161, 12 in, 8 above): a row per meeting (a #F0F0F0 line under it):
//   the date tile (40 x 40, 17 in, 15 down, a #D1D1D1 border, radius 4,
//   the day 14/20 semibold and the month 10/14 #616161), the subject
//   (14/20) at 73, then "Tuesday 2:00 PM - 2:30 PM", the place and
//   "{organizer} invited you" (12/16 #616161, 22 and 20 apart); at its
//   top right Edit (your own meetings), Chat with participants (24, white,
//   bordered) and More options (Copy link). A meeting opens its details. "Now" is a brand
//   line (2) with a ring (12) before the first meeting still to come;
// - none: the calendar picture, "Could not find meetings" and "Could not
//   find meetings in this channel";
// - "Send feedback" (12/20 #616161) with thumbs up and down at the bottom
//   right.
// The meetings are the team's group calendar narrowed to the channel
// (api::channel_meetings). Its width is Teams' end slot's (Theme's
// endSlotWidth).
// By keyboard (TASK-0857): Close, the filters (one Tab stop, Left and Right
// along the pills and their Clear), then the meetings (another: Up and Down
// from one to the next, Left and Right along a meeting's Edit, Chat and More).
// Date's list is a stop, the arrows only moving in it, then its fields and
// buttons; Organizer's field keeps the keyboard, Up and Down marking a person,
// and Enter takes the one marked, not whoever took their row. Other meetings
// coming in leave the keyboard on its own, or on the one in its place.
Rectangle {
    id: pane
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string teamId: ""
    property string channelId: ""
    /// The team's members ({mri, name, mail}, the roster's order): the
    /// Organizer suggestions and who invited you.
    property var roster: []
    signal closed()
    signal openChat(var meeting)
    signal openMeeting(var meeting)
    /// Edit (your own meeting): its form.
    signal editMeeting(var meeting)
    color: pane.th.surface

    property string dateKey: ""          // today | yesterday | week | month | custom
    property date customFrom: new Date()
    property date customTo: new Date()
    /// Bumped on each Apply (a new custom range with the same key).
    property int customGen: 0
    property var organizer: null
    property bool loading: false
    property bool failed: false
    property var meetings: []
    property int pastCount: 0
    property int generation: 0
    /// This pane's own requests (the main window's and a pop-out's panes
    /// share chatBackend.channelActionResult).
    readonly property string instanceKey: Math.random().toString(36).slice(2)

    function dayStart(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate()) }
    // Teams' date filter ranges (getDateRange): local days, the week from
    // Sunday, a custom range to the end of its To day.
    function range() {
        const t = dayStart(new Date())
        const add = (d, n) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n)
        switch (dateKey) {
        case "today": return [t, add(t, 1)]
        case "yesterday": return [add(t, -1), t]
        case "week": { const s = add(t, -t.getDay()); return [s, add(s, 7)] }
        case "month": return [new Date(t.getFullYear(), t.getMonth(), 1), new Date(t.getFullYear(), t.getMonth() + 1, 1)]
        case "custom": return [dayStart(customFrom), add(dayStart(customTo), 1)]
        }
        return null
    }
    function load() {
        if (!teamId || !channelId) return
        loading = true; failed = false; generation++
        const r = range()
        const arg = { organizer: organizer ? organizer.mri : "", gen: generation, pane: instanceKey }
        if (r) { arg.from = r[0].getTime(); arg.to = r[1].getTime() }
        Backends.chat.channelAction("channel-meetings", teamId, channelId, JSON.stringify(arg))
        // The team's members once per channel, not on every filter change.
        if (!roster.length) Backends.chat.channelAction("channel-organizers", teamId, channelId, "")
    }
    onVisibleChanged: {
        if (visible) load()
        // (Closed by its own button: on to what comes after it.)
        else Qt.callLater(() => FocusOnward.leave(pane, pane.Window.activeFocusItem))
    }
    onChannelIdChanged: { dateKey = ""; organizer = null; meetings = []; roster = []; if (visible) load() }
    onDateKeyChanged: if (visible) load()
    onCustomGenChanged: if (visible) load()
    onOrganizerChanged: if (visible) load()
    Connections {
        target: Backends.chat
        function onChannelActionResultChanged() {
            let r = {}
            try { r = JSON.parse(Backends.chat.channelActionResult || "{}") } catch (e) { return }
            if (r.channel !== pane.channelId) return
            if (r.op === "channel-organizers" && r.ok && r.data) pane.roster = r.data.people || []
            if (r.op !== "channel-meetings") return
            // Only the answer to the latest request (filters changed while
            // an earlier one ran).
            if (r.ok && r.data && (r.data.gen !== pane.generation || r.data.pane !== pane.instanceKey)) return
            if (!r.ok && !pane.loading) return
            pane.loading = false
            pane.failed = !r.ok
            pane.meetings = r.ok && r.data ? (r.data.meetings || []) : []
            pane.pastCount = r.ok && r.data ? (r.data.past || 0) : 0
        }
    }

    /// The rows: month headings, the meetings, and "now" before the first
    /// one still to come.
    readonly property var rows: {
        const out = []
        let last = ""
        pane.meetings.forEach((m, i) => {
            var d = new Date(m.start)
            var g = pane.th.fmtDate(d, "MMMM yyyy")
            if (g !== last) { out.push({ heading: g }); last = g }
            if (i === pane.pastCount) out.push({ now: true })
            out.push(m)
        })
        if (pane.meetings.length && pane.pastCount >= pane.meetings.length) out.push({ now: true })
        return out
    }
    /// You set the meeting up (its SkypeTeamsProperties uid; a group
    /// calendar says isOrganizer for every member).
    function isMine(m) {
        const mri = String(m.organizer_mri || "").toLowerCase()
        return !!mri && mri === String(Backends.core.userMri || "").toLowerCase()
    }
    // "{organizer} invited you": the person who set the meeting up (a
    // group calendar names the team as its organizer), none for your own.
    /// Who set the meeting up, from the team's members ({name, mail}).
    function organizerOf(m) {
        const mri = String(m.organizer_mri || "").toLowerCase()
        return mri ? pane.roster.find(x => String(x.mri || "").toLowerCase() === mri) || null : null
    }
    /// The meeting with its person organizer, for its page (a group
    /// calendar names the team as the organizer; Teams' page tracks the
    /// person).
    function withOrganizer(m) {
        const p = organizerOf(m)
        return p ? Object.assign({}, m, { organizer_name: p.name, organizer_address: p.mail || m.organizer_address, group_address: m.organizer_address }) : m
    }
    function invitedBy(m) {
        const mri = String(m.organizer_mri || "").toLowerCase()
        if (mri && mri === String(Backends.core.userMri || "").toLowerCase()) return ""
        const p = mri ? pane.roster.find(x => String(x.mri || "").toLowerCase() === mri) : null
        const name = p ? p.name : (!mri && !m.is_organizer ? m.organizer_name : "")
        return name ? qsTr("%1 invited you").arg(name) : ""
    }
    /// Copy link: the meeting's join link as plain text, as Teams desktop
    /// copies it (clicked on testpc2 as OST Test 2, 2026-11-27: the
    /// clipboard held only the meetup-join URL, no HTML).
    function copyLink(m) {
        if (!m || !m.join_url) return
        Backends.core.copyHtml("", m.join_url)
    }
    function timeText(m) {
        const s = new Date(m.start), e = new Date(m.end)
        if (isNaN(s) || isNaN(e)) return ""
        return qsTr("%1 %2 - %3", "search:k7s07q8w2").arg(pane.th.fmtDate(s, "dddd")).arg(pane.th.time(s)).arg(pane.th.time(e))
    }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: !!parent && parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: pane.th.focusRing(over)
    }

    Rectangle { z: 3; width: pane.th.tableBorder; height: parent.height; color: pane.th.pick("#E0E0E0", "#3D3D3D", "#000000") }

    Text {
        x: 20; y: 16; height: 28; verticalAlignment: Text.AlignVCenter
        text: qsTr("Meetings")
        font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.textStrong
    }
    Rectangle {
        id: closeButton
        x: pane.width - 48; y: 14; width: 32; height: 32; radius: 4
        color: closeHover.hovered ? pane.th.hover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: pane.th.onFill(closeButton, pane.th.textStrong) }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: pane.closed() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) pane.closed() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) pane.closed() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) pane.closed() }
        FocusOutline {}
        Accessible.onPressAction: pane.closed()
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Close Meetings")
    }
    Rectangle { y: 61; width: parent.width; height: 1; color: pane.th.divider }

    // Teams' filter pills (search-filter-pill; Teams on the web, OST Test 2,
    // 2026-11-27): 24 tall, round; off #E8EBFA with the name (12/16) 12 in,
    // a 12 px chevron 3 after it and 11 to the right; on brand with the
    // choice (12/16 semibold, white) 12 in and 6 after it, or for a person
    // their 20 px picture 2 in (32 wide), then Clear (18 wide, a 12 px ×).
    component Pill: Rectangle {
        id: pill
        property string label: ""
        property string choice: ""
        /// A person picked: their picture instead of a label.
        property var person: null
        readonly property bool active: !!choice || !!person
        property string name: ""
        signal clicked()
        signal cleared()
        // keyboard-group: its two stops are items of the RovingRow the pills are in (filters)
        readonly property alias face: pillFace
        readonly property alias clearer: pillClear
        readonly property real faceWidth: person ? 32 : active ? 12 + choiceText.implicitWidth + 6 : 12 + offText.implicitWidth + 3 + 12 + 11
        height: 24; radius: 12
        width: faceWidth + (active ? 18 : 0)
        color: active ? (pillHover.hovered || clearHover.hovered ? pane.th.brandHover : pane.th.brand)
                      : pillHover.hovered ? pane.th.pick("#DCE0FA", "#3D3E66", "#1AEBFF") : pane.th.pick("#E8EBFA", "#2F2F4A", "#000000")
        readonly property color ink: active ? "#FFFFFF" : pane.th.textStrong
        Item {
            id: pillFace
            width: pill.faceWidth; height: parent.height
            Text { id: offText; visible: !pill.active; x: 12; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: pill.label; font.family: pane.th.font; font.pixelSize: 12; color: pane.th.onFill(pill, pill.ink) }
            FluentIcon { visible: !pill.active; x: 12 + offText.implicitWidth + 3; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-12"; size: 12; color: pane.th.onFill(pill, pill.ink) }
            Text { id: choiceText; visible: !!pill.choice && !pill.person; x: 12; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: pill.choice; font.family: pane.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: pane.th.onFill(pill, pill.ink) }
            Avatar { visible: !!pill.person; x: 2; anchors.verticalCenter: parent.verticalCenter; size: 20; name: pill.person ? pill.person.name : ""; photoId: pill.person ? pill.person.mri : "" }
            HoverHandler { id: pillHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: pill.clicked() }
            FocusOutline { radius: 12 }
            Accessible.onPressAction: pill.clicked()
            Accessible.role: Accessible.Button
            Accessible.name: pill.name
        }
        Item {
            id: pillClear
            visible: pill.active
            // (Cleared: on to the pill itself, which only opens its list.)
            onVisibleChanged: if (!visible && activeFocus) pillFace.forceActiveFocus(Qt.OtherFocusReason)
            x: pill.faceWidth; width: 18; height: parent.height
            FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "dismiss-12"; size: 12; color: pane.th.onFill(pill, pill.ink) }
            HoverHandler { id: clearHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: pill.cleared() }
            FocusOutline {}
            Accessible.onPressAction: pill.cleared()
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Clear")
        }
    }
    readonly property var dateNames: ({ today: qsTr("Today"), yesterday: qsTr("Yesterday"), week: qsTr("This week"), month: qsTr("This month") })
    /// The custom range as Teams' pill writes it ("Nov 1, 2026 - Nov 27, 2026",
    /// with that dash in every language).
    function rangeLabel() {
        return pane.th.fmtDate(customFrom, "MMM d, yyyy") + " - " + pane.th.fmtDate(customTo, "MMM d, yyyy")
    }
    readonly property string dateChoice: dateKey === "custom" ? rangeLabel() : dateKey ? dateNames[dateKey] : ""
    RovingRow {
        id: filters
        items: [datePill.face, datePill.clearer, organizerPill.face, organizerPill.clearer]
        x: 12; y: 61 + 4; spacing: 8
        Pill {
            id: datePill
            label: qsTr("Date"); choice: pane.dateChoice
            name: pane.dateKey ? qsTr("Date %1.").arg(pane.dateChoice) : qsTr("Date filter")
            onClicked: { datePop.x = filters.x + datePill.x; datePop.byKeys = face.activeFocus; datePop.open() }
            onCleared: pane.dateKey = ""
        }
        Pill {
            id: organizerPill
            label: qsTr("Organizer"); person: pane.organizer
            name: qsTr("%1 filter").arg(pane.organizer ? pane.organizer.name : qsTr("Organizer"))
            onClicked: { organizerPop.x = Math.min(filters.x + organizerPill.x, pane.width - organizerPop.width - 4); organizerPop.open() }
            onCleared: pane.organizer = null
        }
    }

    // Date ▾ (Teams' date filter dialog, 254 x 337 under the pill, its
    // left edge on the pill's): Today, Yesterday, This week, This month
    // (32 tall, 14 px 16 in; the one chosen #F5F5F5 with a checkmark), a
    // line, From / To (12 px) with their date fields (222 x 32, #F5F5F5,
    // nothing after today), then Clear and Apply. A custom range runs from
    // the start of From to the end of To (Teams' getDateRange).
    Popup {
        id: datePop
        /// Opened by a key it has the keyboard, by the mouse not. (Closed, the
        /// focus is back on the pill: Qt's Popup sees to that.)
        property bool byKeys: false
        focus: byKeys
        signal toPresets()
        onOpened: if (byKeys) toPresets()
        onClosed: byKeys = false
        y: filters.y + 24
        width: 254; height: 337; padding: 0
        property bool fromSet: false
        property date fromDate: new Date()
        property date toDate: new Date()
        readonly property bool changed: fromSet && (pane.dateKey !== "custom" || pane.dayStart(fromDate).getTime() !== pane.dayStart(pane.customFrom).getTime() || pane.dayStart(toDate).getTime() !== pane.dayStart(pane.customTo).getTime())
        onAboutToShow: {
            datePopInside.active = true
            fromSet = pane.dateKey === "custom"
            fromDate = pane.dateKey === "custom" ? pane.customFrom : new Date()
            toDate = pane.dateKey === "custom" ? pane.customTo : new Date()
        }
        background: FluentSurface { depth: 16; radius: 4; color: pane.th.surface }
        // What it shows, made when it first opens (TASK-0492).
        Loader {
            id: datePopInside
            active: false
            width: datePop.availableWidth; height: datePop.availableHeight
            sourceComponent: Component {
                Item {
                    width: datePop.availableWidth; height: datePop.availableHeight
                RovingColumn {
                    id: presets
                    items: [presetRep]
                    Connections {
                        target: datePop
                        function onToPresets() {
                            // (On the choice made, or the first.)
                            presets.current = presetRep.itemAt(Math.max(0, ["today", "yesterday", "week", "month"].indexOf(pane.dateKey)))
                            presets.forceActiveFocus(Qt.TabFocusReason)
                        }
                    }
                    x: 1; y: 7; width: parent.width - 2
                    Repeater {
                        id: presetRep
                        model: ["today", "yesterday", "week", "month"]
                        Rectangle {
                            id: preset
                            required property string modelData
                            readonly property bool chosen: pane.dateKey === modelData
                            width: parent.width; height: 32
                            color: presetHover.hovered || chosen ? pane.th.pick("#F5F5F5", "#2E2E2E", "#1AEBFF") : "transparent"
                            Text { x: 16; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: pane.dateNames[preset.modelData]; font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(preset, pane.th.textStrong) }
                            FluentIcon { visible: preset.chosen; x: parent.width - 22 - 20; anchors.verticalCenter: parent.verticalCenter; name: "checkmark-20"; size: 20; color: pane.th.onFill(preset, pane.th.textStrong) }
                            HoverHandler { id: presetHover; cursorShape: Qt.PointingHandCursor }
                            function press() { pane.dateKey = preset.chosen ? "" : preset.modelData; datePop.close() }
                            TapHandler { onTapped: preset.press() }
                            FocusOutline {}
                            Accessible.onPressAction: preset.press()
                            Accessible.role: Accessible.ListItem
                            Accessible.name: pane.dateNames[modelData]
                            Accessible.selected: chosen
                        }
                    }
                }
                Rectangle { x: 1; y: 145; width: parent.width - 2; height: 1; color: pane.th.divider }
                Text { x: 16; y: 163; text: qsTr("From"); font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textStrong }
                DatePickerField {
                    x: 16; y: 182; width: 222
                    activeFocusOnTab: true
                    filled: true; format: "dddd, MMMM d, yyyy"; iconSize: 16; iconRight: 6
                    empty: !datePop.fromSet; placeholder: qsTr("Select a date")
                    date: datePop.fromDate; maxDate: datePop.toDate
                    onPicked: d => { datePop.fromDate = d; datePop.fromSet = true }
                }
                Text { x: 16; y: 226; text: qsTr("To"); font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textStrong }
                DatePickerField {
                    x: 16; y: 245; width: 222
                    activeFocusOnTab: true
                    filled: true; format: "dddd, MMMM d, yyyy"; iconSize: 16; iconRight: 6
                    date: datePop.toDate; minDate: datePop.fromSet ? datePop.fromDate : new Date(1900, 0, 1); maxDate: new Date()
                    onPicked: d => datePop.toDate = d
                }
                Rectangle {
                    id: clearButton
                    x: 76; y: 289; width: 58; height: 32; radius: 4
                    readonly property bool usable: datePop.fromSet || !!pane.dateKey
                    color: usable && clearHover2.hovered ? pane.th.hover : "transparent"
                    Text { anchors.centerIn: parent; text: qsTr("Clear"); font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(clearButton, parent.usable ? pane.th.brand : pane.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                    HoverHandler { id: clearHover2; cursorShape: parent.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    function press() { datePop.fromSet = false; datePop.toDate = new Date(); pane.dateKey = ""; datePop.close() }
                    TapHandler { enabled: parent.usable; onTapped: clearButton.press() }
                    activeFocusOnTab: usable || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, clearButton.usable)) clearButton.press() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, clearButton.usable)) clearButton.press() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, clearButton.usable)) clearButton.press() }
                    FocusOutline {}
                    Accessible.onPressAction: if (clearButton.usable) clearButton.press()
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Clear the Selected Date Range")
                }
                Rectangle {
                    id: applyButton
                    x: 142; y: 289; width: 96; height: 32; radius: 4
                    readonly property bool usable: datePop.changed
                    color: usable ? (applyHover.hovered ? pane.th.brandHover : pane.th.brandFill) : pane.th.pick("#F0F0F0", "#2E2E2E", "#000000")
                    Text { anchors.centerIn: parent; text: qsTr("Apply"); font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.onFill(applyButton, parent.usable ? "#FFFFFF" : pane.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                    HoverHandler { id: applyHover; cursorShape: parent.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    function press() { pane.customFrom = datePop.fromDate; pane.customTo = datePop.toDate; pane.dateKey = "custom"; pane.customGen++; datePop.close() }
                    TapHandler { enabled: parent.usable; onTapped: applyButton.press() }
                    activeFocusOnTab: usable || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, applyButton.usable)) applyButton.press() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, applyButton.usable)) applyButton.press() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, applyButton.usable)) applyButton.press() }
                    FocusOutline {}
                    Accessible.onPressAction: if (applyButton.usable) applyButton.press()
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Apply the Selected Date Range")
                }
                }
            }
        }
    }

    // Organizer ▾ (Teams' people picker, 254 wide under the pill):
    // "Filter by person" (230 x 33, #F5F5F5) and, before anything is
    // typed, the team's members but you (the thread's roster in its own
    // order), then the people the team's profile search finds (15, you
    // with "(You)"); rows 50 tall (their 32 px picture 12 in, the name 14
    // and address 12 at 60, what was typed in bold).
    Popup {
        id: organizerPop
        // (No meeting's people: a team's people (a filter); what is typed in it stays when a
        // meeting's masking tightens. TASK-0642.)
        property bool keepOnMasking: true
        focus: true
        y: filters.y + 24
        width: 254; padding: 0
        // At most what the pane has below it; the rest scroll.
        readonly property real listHeight: Math.min(people.length * 50, Math.max(150, pane.height - y - 66.7 - 24))
        height: 66.7 + (people.length ? listHeight + 8 : 0)
        onOpened: { marked = ""; who.text = ""; who.forceActiveFocus() }
        readonly property var people: {
            const q = who.text.trim().toLowerCase()
            const me = String(Backends.core.userMri || "").toLowerCase()
            if (!q) return pane.roster.filter(p => String(p.mri || "").toLowerCase() !== me)
            try {
                const r = JSON.parse(Backends.chat.findPeopleJson || "{}")
                return r.keyword && r.keyword.toLowerCase() === q ? r.people || [] : []
            } catch (e) { return [] }
        }
        function pick(p) { pane.organizer = { mri: p.mri, name: p.name }; close() }
        /// The person Up and Down went to, by their MRI ("": none, and Enter
        /// takes the first who matches what was typed): the search's answers
        /// come in after the typing, and Enter takes the one marked
        /// (mark_key.mjs, TASK-1272).
        property string marked: ""
        readonly property bool typed: who.text.trim() !== ""
        readonly property int current: marked ? MarkKey.at(people, marked, p => p.mri) : typed ? 0 : -1
        function mark(i) {
            if (i < 0 || i >= people.length) return
            marked = people[i].mri
            personList.positionViewAtIndex(i, ListView.Contain)
            who.Accessible.announce(people[i].name || "")
        }
        function takeMarked() {
            const e = MarkKey.enter(people, marked, p => p.mri, typed)
            if (e) { if (e.take !== undefined) pick(people[e.take]); else mark(e.mark) }
        }
        background: FluentSurface { depth: 16; radius: 4; color: pane.th.surface }
        Rectangle {
            x: 12.7; y: 16.7; width: 230; height: 33.3; radius: 4
            color: pane.th.pick("#F5F5F5", "#141414", "#000000")
            Rectangle { anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: who.activeFocus ? 2 : pane.th.tableBorder; color: who.activeFocus ? pane.th.brand : pane.th.textSecondary }
            TextInput {
                id: who
                x: 14.6; width: parent.width - 26
                anchors.verticalCenter: parent.verticalCenter
                font.family: pane.th.font; font.pixelSize: 14; color: pane.th.text
                clip: true
                onTextChanged: { organizerPop.marked = ""; if (text.trim()) whoTimer.restart() }
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) organizerPop.takeMarked() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) organizerPop.takeMarked() }
                Keys.onDownPressed: organizerPop.mark(organizerPop.current + 1)
                Keys.onUpPressed: organizerPop.mark(Math.max(0, organizerPop.current - 1))
                Keys.onTabPressed: organizerPop.close()
                Keys.onBacktabPressed: organizerPop.close()
                Keys.onEscapePressed: organizerPop.close()
                Text { visible: !who.text; text: qsTr("Filter by person"); font: who.font; color: pane.th.textSecondary }
                Accessible.role: Accessible.EditableText
                Accessible.name: qsTr("Filter by person")
            }
            Timer { id: whoTimer; interval: 250; onTriggered: Backends.chat.findPeople(pane.channelId, who.text) }
        }
        ListView {
            id: personList
            x: 16.7; y: 54; width: 222; height: organizerPop.listHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            // keyboard-group: the field above keeps the keyboard; Up and Down mark a row there, Enter takes it
            model: organizerPop.people
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                    id: personRow
                    required property var modelData
                    required property int index
                    readonly property bool me: String(modelData.mri || "").toLowerCase() === String(Backends.core.userMri || "").toLowerCase()
                    width: 222; height: 50; radius: 4
                    color: personHover.hovered || organizerPop.current === index ? pane.th.pick("#F5F5F5", "#2E2E2E", "#1AEBFF") : "transparent"
                    Avatar { x: 12; anchors.verticalCenter: parent.verticalCenter; size: 32; name: personRow.modelData.name || ""; photoId: personRow.modelData.mri || "" }
                    Text {
                        x: 60; y: 7; width: parent.width - 68
                        textFormat: Text.StyledText; elide: Text.ElideRight
                        text: personRow.me ? ("%1 " + qsTr("(You)", "autosuggest:k9m83y7y2")).arg(pane.boldPrefix(personRow.modelData.name || "", who.text)) : pane.boldPrefix(personRow.modelData.name || "", who.text)
                        font.family: pane.th.font; font.pixelSize: 14; color: pane.th.onFill(personRow, pane.th.textStrong)
                    }
                    Text {
                        x: 60; y: 27.5; width: parent.width - 68
                        textFormat: Text.StyledText; elide: Text.ElideRight
                        text: pane.boldPrefix(personRow.modelData.mail || "", who.text)
                        font.family: pane.th.font; font.pixelSize: 12; color: pane.th.onFill(personRow, pane.th.textSecondary)
                    }
                    HoverHandler { id: personHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: organizerPop.pick(personRow.modelData) }
                    Accessible.role: Accessible.ListItem
                    Accessible.name: (modelData.name || "") + ", " + (modelData.mail || "")
                    Accessible.selected: organizerPop.current === index
                    Accessible.onPressAction: organizerPop.pick(personRow.modelData)
                }
        }
    }
    // The typed start of each word in bold.
    function boldPrefix(t, q) {
        q = String(q || "").trim()
        if (!q) return pane.th.esc(t)
        const re = new RegExp("(^|[\\s.@-])(" + q.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + ")", "gi")
        return pane.th.escMarked(t, re, "$1<b>$2</b>")
    }
    Rectangle { y: 61 + 45; width: parent.width; height: 1; color: pane.th.divider }

    ListView {
        id: list
        anchors { top: parent.top; topMargin: 61 + 45 + 1; left: parent.left; right: parent.right; bottom: footer.top }
        clip: true
        visible: pane.meetings.length > 0
        model: pane.rows
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        // One Tab stop (cell_rows.mjs), its rows the meetings alone: neither a
        // month's heading nor "now".
        QtObject {
            id: meetingKeys
            /// The keyboard's meeting, its place among them, and what it is on
            /// there.
            property string at: ""
            property int atIndex: 0
            property int col: 0
            readonly property var places: pane.rows.map((r, i) => r.heading || r.now ? -1 : i).filter(i => i >= 0)
            readonly property int count: places.length
            function keyOf(i) { const m = pane.rows[places[i]]; return m.id + "|" + m.start }
            function rowAt(i) {
                list.forceLayout()
                // (The current row stays made while it's scrolled away.)
                list.currentIndex = places[i]
                // (The first with its month above it.)
                if (i === 0) list.positionViewAtBeginning()
                else list.positionViewAtIndex(places[i], ListView.Contain)
                return list.itemAtIndex(places[i])
            }
            function emptied() { filters.forceActiveFocus(Qt.OtherFocusReason) }
        }
        function settle() { if (CellRows.unsettled(list, focusedItem)) CellRows.settled(meetingKeys, meetingKeys) }
        readonly property Item focusedItem: Window.activeFocusItem
        onFocusedItemChanged: if (CellRows.unsettled(list, focusedItem)) Qt.callLater(list.settle)
        activeFocusOnTab: count > 0 || activeFocus
        keyNavigationEnabled: false
        highlightMoveDuration: 0
        // keyboard-group: the arrows go through the rows' cells, Enter and Space press one
        Keys.onPressed: e => {
            if (CellRows.unsettled(list, focusedItem)) return
            e.accepted = CellRows.keyPressed(meetingKeys, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction())
        }
        delegate: Item {
            id: row
            /// What the keyboard stops on.
            readonly property var cells: heading || now ? [] : [card, editButton, chatButton, moreButton]
            required property var modelData
            readonly property bool heading: !!modelData.heading
            readonly property bool now: !!modelData.now
            width: list.width
            height: heading ? 8 + 17 + 4 : now ? 12 : 109
            Text {
                visible: row.heading
                x: 12; y: 8; height: 17
                textFormat: Text.PlainText
                text: row.modelData.heading || ""
                font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textSecondary
            }
            Item {
                visible: row.now
                anchors.fill: parent
                Rectangle { y: 0; width: 12; height: 12; radius: 6; color: "transparent"; border.width: 2; border.color: pane.th.brand }
                Rectangle { x: 12; y: 5; width: parent.width - 12; height: 2; color: pane.th.brand }
                Accessible.role: Accessible.Separator
                Accessible.name: qsTr("Now")
            }
            Item {
                id: card
                visible: !row.heading && !row.now
                anchors.fill: parent
                readonly property var m: row.modelData
                Rectangle { id: cardFill; anchors.fill: parent; color: cardHover.hovered ? pane.th.rowHover : "transparent" }
                HoverHandler { id: cardHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: pane.openMeeting(pane.withOrganizer(card.m)) }
                FocusOutline { z: 1 }
                Accessible.onPressAction: pane.openMeeting(pane.withOrganizer(card.m))
                Rectangle {
                    x: 17; y: 15; width: 40; height: 40; radius: 4
                    color: "transparent"; border.width: 1; border.color: pane.th.onFill(cardFill, pane.th.pick("#D1D1D1", "#666666", "#FFFFFF"))
                    Text { anchors.horizontalCenter: parent.horizontalCenter; y: 1; height: 22; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: card.m.start ? new Date(card.m.start).getDate() : ""; font.family: pane.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: pane.th.onFill(cardFill, pane.th.textStrong) }
                    Text { anchors.horizontalCenter: parent.horizontalCenter; y: 23; textFormat: Text.PlainText; text: card.m.start ? pane.th.fmtDate(new Date(card.m.start), "MMM").toUpperCase() : ""; font.family: pane.th.font; font.pixelSize: 10; color: pane.th.onFill(cardFill, pane.th.textSecondary) }
                }
                Text {
                    x: 73; y: 13; width: (editButton.visible ? editButton.x : chatButton.visible ? chatButton.x : moreButton.x) - 8 - 73; elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: card.m.cancelled ? qsTr("Canceled: %1").arg(card.m.subject || qsTr("Untitled event")) : (card.m.subject || qsTr("Untitled event"))
                    font.family: pane.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: pane.th.onFill(cardFill, pane.th.textStrong)
                    font.strikeout: !!card.m.cancelled
                }
                Column {
                    x: 73; y: 37; spacing: 6
                    Text { textFormat: Text.PlainText; text: pane.timeText(card.m); font.family: pane.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight; color: pane.th.onFill(cardFill, pane.th.textSecondary) }
                    Text { visible: !!card.m.location; width: card.width - 73 - 20; elide: Text.ElideRight; textFormat: Text.PlainText; text: card.m.location || ""; font.family: pane.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight; color: pane.th.onFill(cardFill, pane.th.textSecondary) }
                    Text { visible: !!text; textFormat: Text.PlainText; text: pane.invitedBy(card.m); font.family: pane.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight; color: pane.th.onFill(cardFill, pane.th.textSecondary) }
                }
                // Your own meeting: Edit (calv2-edit-button, 65 x 24,
                // outlined, Edit 16 at 11 and "Edit" 12/16 semibold at 33),
                // 8 before Chat with participants.
                Rectangle {
                    id: editButton
                    visible: pane.isMine(card.m) && !card.m.cancelled
                    x: chatButton.x - 8 - width; y: 13; width: 65; height: 24; radius: 4
                    color: editHover.hovered ? pane.th.hover : pane.th.surface
                    border.width: 1; border.color: pane.th.pick("#D1D1D1", "#666666", "#FFFFFF")
                    FluentIcon { x: 11; anchors.verticalCenter: parent.verticalCenter; name: "edit-20"; size: 16; color: pane.th.onFill(editButton, pane.th.textStrong) }
                    Text { x: 33; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Edit"); font.family: pane.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: pane.th.onFill(editButton, pane.th.textStrong) }
                    HoverHandler { id: editHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: pane.editMeeting(pane.withOrganizer(card.m)) }
                    FocusOutline {}
                    Accessible.onPressAction: pane.editMeeting(pane.withOrganizer(card.m))
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Edit %1").arg(card.m.subject || "")
                }
                Rectangle {
                    id: chatButton
                    visible: !!card.m.join_url
                    x: moreButton.x - 8 - width; y: 13; width: 24; height: 24; radius: 4
                    color: chatHover.hovered ? pane.th.hover : pane.th.surface
                    border.width: 1; border.color: pane.th.pick("#D1D1D1", "#666666", "#FFFFFF")
                    FluentIcon { anchors.centerIn: parent; name: "chat-20"; size: 16; color: pane.th.onFill(chatButton, pane.th.textStrong) }
                    HoverHandler { id: chatHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: pane.openChat(card.m) }
                    FocusOutline {}
                    Accessible.onPressAction: pane.openChat(card.m)
                    ToolTip.visible: chatHover.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("Chat with participants")
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Chat with participants")
                }
                // More options (32 x 25 at the right, 17 in): Teams' card
                // menu in contextual search keeps only Copy link (a meeting
                // with a join link that isn't cancelled; seen the same for
                // its organizer and an attendee).
                Rectangle {
                    id: moreButton
                    readonly property var items: !!card.m.join_url && !card.m.cancelled ? [{ key: "copy", label: qsTr("Copy link"), icon: "link-20" }] : []
                    visible: items.length > 0
                    x: card.width - 17 - width; y: 13; width: 32; height: 25; radius: 4
                    color: moreHover.hovered || moreMenu.opened ? pane.th.hover : "transparent"
                    FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 16; color: pane.th.onFill([moreButton, cardFill], pane.th.textStrong) }
                    HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: moreMenu.open() }
                    FocusOutline {}
                    // (The menu's own outline shows when a key opened it.)
                    Accessible.onPressAction: { moreMenu.open(); moreMenu.focusRing = true }
                    ToolTip.visible: moreHover.hovered && !moreMenu.opened; ToolTip.delay: 500; ToolTip.text: qsTr("More options")
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("More options")
                    MenuPopup {
                        id: moreMenu
                        // (Teams: 160 wide, its end on the button's, just under it.)
                        x: moreButton.width + 1 - width; y: moreButton.height + 5
                        minRowWidth: 150
                        items: moreButton.items
                        onPicked: i => { if (moreButton.items[i].key === "copy") pane.copyLink(card.m) }
                    }
                }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: pane.th.pick("#F0F0F0", "#2E2E2E", "#FFFFFF") }
                Accessible.role: Accessible.ListItem
                Accessible.name: (card.m.subject || "") + ", " + pane.timeText(card.m)
            }
        }
    }

    Column {
        visible: !pane.loading && pane.meetings.length === 0
        anchors.horizontalCenter: parent.horizontalCenter
        y: 118
        width: Math.min(parent.width - 40, 240)
        Image {
            asynchronous: true
            anchors.horizontalCenter: parent.horizontalCenter
            width: 220; height: 220; sourceSize: Qt.size(440, 440)
            source: visible ? "../assets/illustrations/calendar-clock-" + (pane.th.dark || pane.th.highContrast ? "d" : "l") + "-standard.svg" : ""
        }
        Item { width: 1; height: 10 }
        Text {
            width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            text: pane.failed ? qsTr("Something went wrong") : qsTr("Could not find meetings")
            lineHeight: 25.7; lineHeightMode: Text.FixedHeight
            font.family: pane.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: pane.th.textStrong
        }
        Item { width: 1; height: 10 }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 208; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
            text: qsTr("Could not find meetings in this channel")
            lineHeight: 16; lineHeightMode: Text.FixedHeight
            font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textSecondary
        }
    }
    BusyIndicator { visible: pane.loading && pane.meetings.length === 0; running: visible; anchors.centerIn: parent; width: 32; height: 32 }

    Item {
        id: footer
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 36
        Row {
            anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
            spacing: 8
            Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Send feedback"); font.family: pane.th.font; font.pixelSize: 12; color: pane.th.textSecondary }
            FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "thumb-like-16"; size: 16; color: pane.th.textSecondary; Accessible.role: Accessible.Button; Accessible.name: qsTr("This was helpful") }
            FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "thumb-dislike-16"; size: 16; color: pane.th.textSecondary; Accessible.role: Accessible.Button; Accessible.name: qsTr("Didn't help") }
        }
    }

    /// Test hook (--meetings-pane-test): open the Date or Organizer
    /// popup, a meeting's More options, or close them; what's shown.
    function forTest(what, arg) {
        if (what === "date") datePill.clicked()
        else if (what === "organizer") organizerPill.clicked()
        else if (what === "type") who.text = arg
        else if (what === "pick") { const p = organizerPop.people.find(x => x.name === arg); if (p) organizerPop.pick(p) }
        else if (what === "week") dateKey = "week"
        else if (what === "range") { customFrom = new Date(arg); customTo = new Date(); dateKey = "custom"; customGen++ }
        else if (what === "clear") { dateKey = ""; organizer = null }
        else if (what === "close") { datePop.close(); organizerPop.close() }
        return {
            width: width, dateChoice: dateChoice, organizer: organizer ? organizer.name : "",
            people: organizerPop.opened ? organizerPop.people.map(p => p.name) : [],
            marked: organizerPop.opened && organizerPop.people[organizerPop.current] ? organizerPop.people[organizerPop.current].name : "",
            meetings: meetings.map(m => [m.subject, m.start, isMine(m), !!m.join_url, invitedBy(m)])
        }
    }
}
