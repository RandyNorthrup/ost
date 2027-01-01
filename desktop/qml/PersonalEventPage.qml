// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import "focus_within.mjs" as FocusWithin
import "html_text.mjs" as HtmlText
import "key_press.mjs" as KeyPress
import "mark_key.mjs" as MarkKey
import "roving.mjs" as Roving
import "calendar_place.mjs" as CalPlace
import "close_popups.mjs" as ClosePopups
import QtQuick.Controls.Basic

// A personal account's meeting event page, as Teams for personal use draws
// it (measured on teams.live.com as OST Personal 1, 2026-11-29, TASK-0387):
// - the header (61 tall, a divider under it): Back (32 x 32 at 6, the
//   20 px arrow), the title 16/22 bold at 48; at the right Join (96 x 32,
//   brand, the video icon), Cancel meeting (outline, the red dismiss icon;
//   the organizer's), a 9 px divider and Share (a 32 px outline circle);
//   while the page is edited and changed, Save (brand, the save icon) comes
//   before Join, which turns outline;
// - the event's card (white, radius 8, a soft shadow) 32 in and 16 down,
//   as wide as the room left of the Participants pane less 12: 20 px
//   icons at 32, text at 84, 40 apart: the title 24/32 semibold (the
//   pencil), the attendees' names (people), the date and times (calendar),
//   the location ("Microsoft Teams Meeting" when there is none), the
//   details (lines) and the join block (video): "Join on your computer,
//   mobile app or room device" (semibold), "Click here to join the
//   meeting" (a link), the Meeting ID in threes and the passcode, then
//   "Download Teams | Join on the web" and "Learn More | Meeting options";
// - the Participants pane (360 wide, its card 16 in, radius 8):
//   "Participants" 16/22 semibold, a divider, then the organizer
//   ("Organizer") and each invitee (their answer, "No response") with a
//   32 px picture, 54 apart;
// - edited (Teams opens it from the card's Edit): the title, the
//   attendees, the dates and times with All day, the location, Meeting
//   options and the details become fields (32 tall, a #D1D1D1 line, radius
//   4), the join block stays under them;
// - Cancel meeting asks "Do you want to cancel this meeting?" / "This will
//   cancel the meeting for all participants." with Cancel meeting; Share
//   opens "Share meeting invite".
// An invitee's page (teams.live.com as OST Personal 2, an invitation from
// OST Personal 1, 2026-11-29, TASK-0394): the same card and pane, read
// only; the header has Join, then RSVP (its menu: Accept, Tentative,
// Decline; the button names the answer once given) or, for a cancelled
// meeting, Remove from calendar (outline, the dismiss icon; it goes at
// once: "Event was successfully removed"), the divider, Open meeting chat
// (a 32 px outline circle) and Share; the location is the event's own
// (none: an empty row) and the join block keeps Meeting options.
// Answering (a Teams meeting invitation from OST Test 3 as OST Personal 2,
// 2026-11-29, TASK-0397): RSVP keeps its reply icon (arrow reply down)
// whatever the answer and names it once saved ("Accepted"); the menu's
// icons are the plain checkmark, question mark and dismiss; Decline goes
// back to the calendar at once (Outlook.com takes the event off it).
// By keyboard (TASK-0857): Back, then the header's actions as one Tab stop,
// Left and Right along them (as Teams' chat header), then the card's links
// or, edited, its fields. The attendees' chips are one stop, before their
// field: Left and Right along them, Enter or Space removing one; in the field
// Up and Down go through the people found, Enter adds one and Esc closes
// them. The times' lists open by Enter, Space or Down, on the time they have.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The calendar's event (api::calendar::CalendarEvent) and its detail
    /// (event_detail: body_html, attendees with mri and response).
    property var event: ({})
    property var detail: ({})
    /// The page shown, by number: another with each event, and once it's
    /// closed (closePersonal in CalendarView.qml). What it asks for
    /// carries it, and only its own page takes the answer
    /// (calendar_place.mjs, TASK-1358); what was open over it closes.
    property int page: CalPlace.newToken()
    readonly property string called: event.subject || qsTr("(No title)")
    readonly property string eventId: event.id || ""
    onEventIdChanged: turnPage()
    function turnPage() { page = CalPlace.newToken(); optionsWanted = false; ClosePopups.closePopups(root) }
    readonly property var morePopups: [dayField, startBox, endBox]
    property var me: ({})
    /// People search results for the attendees field ([{name, mail, mri}]).
    property var people: []
    property bool editing: false
    signal back()
    signal join()
    signal cancelMeeting()
    /// An invitee's answer ("Accept", "Tentative", "Decline") and Remove
    /// from calendar (a cancelled meeting's), and Open meeting chat.
    signal respond(string response)
    signal removeFromCalendar()
    signal openChat()
    signal searchPeople(string query)
    /// The calendar's actions (personalMeetingOptions…), answered through
    /// actionDone.
    signal calendarCall(string op, var args)
    signal upgradeRequested()
    /// Save: the calendar's form for an update ({editingId, subject, …}).
    signal save(var form)

    readonly property bool organizer: !!event.is_organizer
    readonly property bool cancelled: !!event.is_cancelled
    /// An invitation still to answer, or answered (Teams' RSVP button).
    readonly property bool canRespond: !organizer && !cancelled && event.response_requested !== false
    function rsvpLabel(r) {
        return ({ accepted: qsTr("Accepted"), tentativelyAccepted: qsTr("Tentative"), declined: qsTr("Declined") })[r] || qsTr("RSVP")
    }
    function rsvpIcon(r) {
        return ({ accepted: "checkmark-20", tentativelyAccepted: "question-20", declined: "dismiss-20" })[r] || ""
    }
    readonly property string joinUrl: event.join_url || ""
    // https://teams.live.com/meet/<14 digits>?p=<passcode>
    readonly property string meetingCode: { const m = /\/meet\/(\d+)/.exec(joinUrl); return m ? m[1] : "" }
    readonly property string passcode: { const m = /[?&]p=([^&#]+)/.exec(joinUrl); return m ? decodeURIComponent(m[1]) : "" }
    function spacedCode(c) { return String(c || "").replace(/(\d{3})(?=\d)/g, "$1 ") }
    /// The details as the organizer wrote them: the body up to the line
    /// Teams puts above its join block. (The body comes through the
    /// engine's one sanitizer for HTML from outside: no document head,
    /// styles, scripts or pictures from elsewhere.)
    function ownDetails(html) {
        let h = String(html || "")
        const cut = h.search(/<div[^>]*>\s*<span[^>]*white-space:\s*nowrap[^>]*>_{10,}/i)
        if (cut >= 0) h = h.slice(0, cut)
        // (The separator in the text, never in a link or another tag.)
        else { const u = HtmlText.indexInText(h, "________"); if (u >= 0) h = h.slice(0, u) }
        // (Teams' empty lines before the separator.)
        return h.replace(/(<br\s*\/?>|\s|<div>\s*<\/div>)+$/i, "").replace(/(<div>)+$/i, "").trim()
    }
    function plain(html) { return String(html || "").replace(/<br\s*\/?>/gi, "\n").replace(/<\/p>/gi, "\n").replace(/<[^>]+>/g, "").replace(/&nbsp;/g, " ").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, "\"").replace(/&#39;/g, "'").replace(/&amp;/g, "&").trim() }
    readonly property var attendees: invitees()
    function invitees() {
        return (detail && detail.attendees && detail.attendees.length ? detail.attendees : (event.attendees || []))
            .filter(a => (a.kind || "") !== "organizer")
    }
    function nameOf(a) { return a.name || a.address || "" }
    function answer(r) {
        return ({ accepted: qsTr("Accepted"), tentativelyAccepted: qsTr("Tentative"), declined: qsTr("Declined") })[r] || qsTr("No response")
    }
    function whenLine() {
        const s = event.is_all_day ? floating(event.start_utc) : new Date(event.start_utc), e = new Date(event.end_utc)
        if (isNaN(s)) return ""
        const day = s.toLocaleDateString(Qt.locale(), "dddd, MMMM d, yyyy")
        if (event.is_all_day) return day
        return qsTr("%1, %2 - %3").arg(day).arg(root.th.time(s)).arg(root.th.time(e))
    }

    // ── editing ─────────────────────────────────────────────────────
    property string fTitle: ""
    property var fPeople: []      // [{name, address, mri}]
    property date fStart: new Date()
    property date fEnd: new Date()
    property bool fAllDay: false
    property string fLocation: ""
    property string fDetails: ""
    property bool dirty: false
    /// The invitees as the form holds them (an optional one stays optional).
    /// Not from `attendees`: in onDetailChanged that still has the old ones.
    function formPeople() { return invitees().map(a => ({ name: a.name || "", address: a.address || "", mri: a.mri || "", optional: (a.kind || "") === "optional" })) }
    /// An all-day event's days are floating dates: its own day, not the
    /// UTC midnight's local time.
    function floating(t) { const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(String(t || "")); return m ? new Date(+m[1], +m[2] - 1, +m[3]) : new Date(t) }
    // Which fields the user changed (the details and invitees that arrive
    // after Edit fill only the untouched ones).
    property bool peopleTouched: false
    property bool detailsTouched: false
    /// Whether the form holds the event's own people: the listing has none,
    /// the detail names them. Until then a save says so, and they all stay
    /// on the event beside those added here (TASK-1256).
    property bool peopleKnown: false
    /// The event had people when the form took them.
    property bool hadAny: false
    function startEdit() {
        fTitle = event.subject || ""
        fPeople = formPeople()
        fAllDay = !!event.is_all_day
        fStart = fAllDay ? floating(event.start_utc) : new Date(event.start_utc)
        fEnd = fAllDay ? floating(event.end_utc) : new Date(event.end_utc)
        fLocation = event.location === "Microsoft Teams Meeting" ? "" : (event.location || "")
        fDetails = plain(ownDetails(detail.body_html))
        dirty = false; peopleTouched = false; detailsTouched = false
        peopleKnown = !!detail.attendees; hadAny = fPeople.length > 0
        editing = true
    }
    function stopEdit() { editing = false; dirty = false }
    onEventChanged: stopEdit()
    /// The keyboard was on a field or on Save as they went: on to the
    /// header's actions. (Hidden items keep the focus.)
    onEditingChanged: Qt.callLater(leaveHidden)
    function leaveHidden() {
        const f = root.Window.activeFocusItem
        if (f && !f.visible && root.visible && FocusWithin.within(f, root)) actions.forceActiveFocus(Qt.OtherFocusReason)
    }
    // (Edit from the card opens the page before its details arrive.)
    onDetailChanged: if (editing) {
        if (!peopleKnown || !peopleTouched) {
            // (Those added before the event's own were in: after them. The
            // keyboard stays on the chip of the person it was on.)
            const own = formPeople(), same = (a, b) => (!!a.address && a.address.toLowerCase() === (b.address || "").toLowerCase()) || (!!a.mri && a.mri === b.mri)
            const at = chips.keysAt(), on = fPeople[at]
            fPeople = own.concat(peopleTouched ? fPeople.filter(p => !own.some(o => same(o, p))) : [])
            peopleKnown = !!detail.attendees; hadAny = own.length > 0
            if (at >= 0) {
                const i = fPeople.findIndex(p => same(p, on))
                chips.focusChip(i >= 0 ? i : at)
            }
        }
        if (!detailsTouched) fDetails = plain(ownDetails(detail.body_html))
    }
    function slots() {
        const out = []
        for (let m = 0; m < 24 * 60; m += 30) out.push(m)
        return out
    }
    function withMinutes(d, m) { const x = new Date(d); x.setHours(Math.floor(m / 60), m % 60, 0, 0); return x }
    /// The time of day `m` minutes after midnight, on a day that has them all
    /// (the day the clocks go forward has no 2:00 AM, and Date makes it 3:00).
    function clockTime(m) { return th.time(new Date(2000, 0, 1, 0, m)) }
    function minutesOf(d) { return d.getHours() * 60 + d.getMinutes() }
    function htmlOf(t) { return t.split("\n").map(l => "<p>" + root.th.esc(l) + "</p>").join("") }
    readonly property string originalDetails: plain(ownDetails(detail.body_html))
    function formForSave() {
        // (All day: whole days, as many as the event had.)
        const s = fAllDay ? withMinutes(fStart, 0) : fStart
        let e = fAllDay ? withMinutes(fEnd, 0) : fEnd
        // (The next calendar day, also across a daylight saving change.)
        if (fAllDay && e <= s) e = new Date(s.getFullYear(), s.getMonth(), s.getDate() + 1)
        if (e <= s) e = new Date(s.getTime() + 30 * 60000)
        // (The calendar's form: dates as dates, invitees by address or,
        // for a Teams contact, MRI.)
        const f = {
            editingId: event.id, subject: fTitle.trim() || (event.subject || ""), location: fLocation,
            start: s, end: e, allDay: fAllDay, online: true, showAs: event.show_as || "Busy",
            attendees: fPeople.map(p => ({ address: p.address || "", name: p.name || "", mri: p.mri || "", type: p.optional ? "Optional" : "Required" })),
            attendeesKnown: peopleKnown, attendeesCleared: peopleKnown && hadAny && fPeople.length === 0,
            detailsKnown: detail.body_html !== undefined
        }
        if (detail.body_html !== undefined && detailsTouched && fDetails !== originalDetails) {
            // The new text above Teams' join block, as Teams saves it.
            const html = String(detail.body_html || "")
            const cut = html.search(/<div[^>]*>\s*<span[^>]*white-space:\s*nowrap[^>]*>_{10,}/i)
            f.bodyHtml = htmlOf(fDetails) + (cut >= 0 ? "<div><br>\r\n<br>\r\n<br>\r\n" + html.slice(cut) : "")
            f.bodyChanged = true
        }
        return f
    }
    function saveNow() { root.save(formForSave()); stopEdit() }
    function editForTest() { startEdit() }
    function setTitleForTest(t) { fTitle = t; dirty = true }
    function stateForTest() {
        return { editing: editing, dirty: dirty, title: event.subject || "", when: whenLine(), location: locationText.text, details: plain(ownDetails(detail.body_html)),
                 code: spacedCode(meetingCode), passcode: passcode, participants: participantModel().map(p => p.name + " | " + p.sub),
                 cancel: cancelBtn.visible, saveShown: saveBtn.visible, rsvp: rsvpBtn.visible ? root.rsvpLabel(root.event.response) : "",
                 remove: removeBtn.visible, chat: chatBtn.visible }
    }
    function participantModel() {
        const org = { name: organizer ? (me.name || event.organizer || "") : (event.organizer || ""), sub: qsTr("Organizer"), mri: organizer ? (Backends.core.userMri || "") : "" }
        return [org].concat(attendees.map(a => ({ name: nameOf(a), sub: answer(a.response), mri: a.mri || "" })))
    }

    Rectangle { anchors.fill: parent; color: root.th.surface }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }
    // ── header ──────────────────────────────────────────────────────
    Item {
        id: header
        width: parent.width; height: 61
        Rectangle { y: parent.height - 1; width: parent.width; height: 1; color: root.th.divider }
        HeaderButton { id: backBtn; x: 6; y: 14; icon: "arrow-left-20"; label: qsTr("Return to list"); onClicked: root.back() }
        Text {
            x: 48; anchors.verticalCenter: parent.verticalCenter
            width: actions.x - x - 16
            textFormat: Text.PlainText
            text: root.event.subject || ""
            elide: Text.ElideRight
            font.family: root.th.font; font.pixelSize: 16; font.weight: Font.Bold
            color: root.th.text
        }
        RovingRow {
            id: actions
            items: [saveBtn, joinBtn, cancelBtn, rsvpBtn, removeBtn, chatBtn, shareBtn]
            anchors.right: parent.right; anchors.rightMargin: 7; y: 14
            spacing: 8
            TextButton { id: saveBtn; tabStop: false; visible: root.editing && root.dirty; primary: true; icon: "save-20"; label: qsTr("Save"); minWidth: 96; onClicked: root.saveNow() }
            TextButton { id: joinBtn; tabStop: false; visible: root.joinUrl.length > 0; primary: !(root.editing && root.dirty); icon: "video-20"; label: qsTr("Join"); minWidth: 96; onClicked: root.join() }
            TextButton { id: cancelBtn; tabStop: false; visible: root.organizer; icon: "dismiss-20"; iconColor: root.th.pick("#C4314B", "#E37D80", "#FFFFFF"); label: qsTr("Cancel meeting"); onClicked: cancelAsk.open() }
            TextButton {
                id: rsvpBtn
                tabStop: false
                visible: root.canRespond
                // (Teams free's page keeps its reply icon whatever the answer;
                // the card shows the answer's.)
                icon: "arrow-reply-down-20"; label: root.rsvpLabel(root.event.response); trailing: "chevron-down-20"
                onClicked: { const p = rsvpBtn.mapToItem(root, 0, rsvpBtn.height + 4), keys = activeFocus; rsvpMenu.x = p.x; rsvpMenu.y = p.y; rsvpMenu.open(); rsvpMenu.focusRing = keys }
            }
            TextButton { id: removeBtn; tabStop: false; visible: !root.organizer && root.cancelled; icon: "dismiss-20"; label: qsTr("Remove from calendar"); onClicked: root.removeFromCalendar() }
            Item { width: 9; height: 32; Rectangle { anchors.centerIn: parent; width: 1; height: 20; color: root.th.divider } }
            Rectangle {
                id: chatBtn
                visible: !root.organizer && root.joinUrl.length > 0
                width: 32; height: 32; radius: 16
                color: chatHover.hovered ? root.th.menuHover : root.th.surface
                border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
                FluentIcon { anchors.centerIn: parent; size: 20; name: "chat-20"; color: root.th.text }
                HoverHandler { id: chatHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.openChat() }
                FocusOutline { radius: 16 }
                Accessible.onPressAction: root.openChat()
                ToolTip.visible: chatHover.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("Open meeting chat")
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Open meeting chat")
            }
            Rectangle {
                id: shareBtn
                width: 32; height: 32; radius: 16
                color: shareHover.hovered ? root.th.menuHover : root.th.surface
                border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
                FluentIcon { anchors.centerIn: parent; size: 20; name: "share-20"; color: root.th.text }
                HoverHandler { id: shareHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shareDialog.open() }
                FocusOutline { radius: 16 }
                Accessible.onPressAction: shareDialog.open()
                ToolTip.visible: shareHover.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("Share")
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Share")
            }
        }
    }

    // ── the event's card ────────────────────────────────────────────
    readonly property real paneW: width >= 900 ? 360 : 0
    Flickable {
        id: scroller
        x: 0; y: header.height; width: parent.width - root.paneW; height: parent.height - y
        FocusFollow { view: scroller }
        contentHeight: Math.max(card.y + card.height + 24, found.visible ? found.y + found.height + 8 : 0)
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}
        Rectangle {
            id: card
            x: 32; y: 16; width: scroller.width - 32 - 12
            height: body.y + body.height + 24
            radius: 8
            color: root.th.surface
            FluentSurface { z: -1; anchors.fill: parent; depth: 4; radius: 8; color: root.th.surface }
            Column {
                id: body
                x: 0; y: 24; width: parent.width
                spacing: 0
                // The title.
                Row_ {
                    icon: "edit-20"; rowHeight: root.editing ? 48 : 52
                    Text { visible: !root.editing; width: parent.width; textFormat: Text.PlainText; text: root.event.subject || ""; wrapMode: Text.Wrap; font.family: root.th.font; font.pixelSize: 24; font.weight: Font.DemiBold; lineHeight: 32; lineHeightMode: Text.FixedHeight; color: root.th.text }
                    Field { visible: root.editing; width: parent.width; text: root.fTitle; placeholder: qsTr("Add a title"); onEdited: t => { root.fTitle = t; root.dirty = true } }
                }
                // The attendees.
                Row_ {
                    id: attRow
                    visible: root.editing || root.attendees.some(a => !!root.nameOf(a))
                    icon: "people-20"; rowHeight: root.editing ? attCol.height + 16 : 40
                    Text { visible: !root.editing; width: parent.width; textFormat: Text.PlainText; text: root.attendees.map(a => root.nameOf(a)).filter(n => !!n).join(", "); elide: Text.ElideRight; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    Column {
                        id: attCol
                        visible: root.editing
                        width: parent.width; spacing: 8
                        Rectangle {
                            id: attBox
                            width: parent.width; height: Math.max(40, chips.height + 16); radius: 4
                            color: root.th.surface; border.color: peopleInput.activeFocus ? root.th.brand : root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
                            Flow {
                                id: chips
                                x: 8; y: 8; width: parent.width - 16; spacing: 4
                                // The chips' keyboard group (a Flow, as RovingRow
                                // is for a Row); the field in it is a stop of
                                // its own.
                                property list<Item> items: [chipRep]
                                property Item current: null
                                property int lastIndex: -1
                                activeFocusOnTab: root.fPeople.length > 0 || activeFocus
                                onActiveFocusChanged: if (activeFocus) Roving.entered(chips)
                                // keyboard-group: Left and Right go along the chips, Enter and Space remove one
                                Keys.onPressed: e => { e.accepted = Roving.keyPressed(chips, e, Window.activeFocusItem, false, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
                                /// The chip the keyboard is on, or -1.
                                function keysAt() {
                                    for (let i = 0; i < chipRep.count; i++) if (FocusWithin.within(Window.activeFocusItem, chipRep.itemAt(i))) return i
                                    return -1
                                }
                                /// On chip `i`, or the last one; none left, on the field.
                                function focusChip(i) { (chipRep.count > 0 ? chipRep.itemAt(Math.min(i, chipRep.count - 1)) : peopleInput).forceActiveFocus(Qt.TabFocusReason) }
                                /// Taken out: the chips are made anew, and the
                                /// keyboard goes on to the next one.
                                function remove(i) {
                                    const at = keysAt()
                                    root.fPeople = root.fPeople.filter((_, n) => n !== i); root.peopleTouched = true; root.dirty = true
                                    if (at >= 0) focusChip(at)
                                }
                                Repeater {
                                    id: chipRep
                                    model: root.fPeople
                                    Rectangle {
                                        id: personChip
                                        required property var modelData
                                        required property int index
                                        height: 24; radius: 12; width: chipRow.implicitWidth + 12
                                        color: root.th.pick("#F0F0F0", "#3D3D3D", "#000000")
                                        onActiveFocusChanged: if (activeFocus) chipRemove.forceActiveFocus(Qt.TabFocusReason)
                                        FocusOutline { radius: 12; visible: chipRemove.activeFocus }
                                        Row {
                                            id: chipRow; x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 4
                                            Avatar { visible: !!(personChip.modelData.name || personChip.modelData.address); size: 16; name: personChip.modelData.name || personChip.modelData.address || ""; photoId: personChip.modelData.mri || "" }
                                            Rectangle { visible: !(personChip.modelData.name || personChip.modelData.address); width: 16; height: 16; radius: 8; color: root.th.pick("#E0E0E0", "#3D3D3D", "#000000")
                                                FluentIcon { anchors.centerIn: parent; size: 12; name: "person-20"; color: root.th.textSecondary } }
                                            Text { anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: personChip.modelData.name || personChip.modelData.address; font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
                                            FluentIcon { id: chipRemove; anchors.verticalCenter: parent.verticalCenter; size: 12; name: "dismiss-12"; color: root.th.textSecondary
                                                TapHandler { onTapped: chips.remove(personChip.index) }
                                                Accessible.onPressAction: chips.remove(personChip.index)
                                                Accessible.role: Accessible.Button; Accessible.name: qsTr("Remove %1").arg(personChip.modelData.name || personChip.modelData.address) }
                                        }
                                    }
                                }
                                TextInput {
                                    id: peopleInput
                                    width: 200; height: 24
                                    verticalAlignment: TextInput.AlignVCenter
                                    font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                                    clip: true
                                    activeFocusOnTab: true
                                    onTextEdited: { found.who = ""; found.closed = false; if (text.trim().length >= 2) root.searchPeople(text.trim()) }
                                    // (The people found: Up and Down go through
                                    // them, the field keeping the focus; Esc
                                    // closes them.)
                                    Keys.onPressed: e => {
                                        if (!found.visible || (e.key !== Qt.Key_Down && e.key !== Qt.Key_Up && e.key !== Qt.Key_Escape)) return
                                        e.accepted = true
                                        if (e.key === Qt.Key_Escape) { found.closed = true; found.who = ""; return }
                                        found.goTo(Roving.gridStep(e.key, found.at, root.suggestions.length, 1))
                                    }
                                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.addTyped() }
                                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.addTyped() }
                                    Accessible.role: Accessible.EditableText
                                    Accessible.name: qsTr("Enter name or e-mail")
                                    Text { visible: !peopleInput.text && root.fPeople.length === 0; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Enter name or e-mail"); font: peopleInput.font; color: root.th.textSecondary }
                                }
                            }
                        }
                        Text { text: qsTr("For non-Teams contacts, they will receive an email invite to the meeting with a join link."); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
                    }
                }
                // The dates and times.
                Row_ {
                    icon: root.editing ? "clock-20" : "calendar-20"; rowHeight: root.editing ? 48 : 40
                    Text { visible: !root.editing; width: parent.width; textFormat: Text.PlainText; text: root.whenLine(); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    Row {
                        visible: root.editing
                        spacing: 8
                        DatePickerField { id: dayField; width: 180; height: 32; date: root.fStart; format: "ddd MMM d yyyy"
                            onPicked: d => { const len = root.fEnd - root.fStart; root.fStart = root.withMinutes(d, root.minutesOf(root.fStart)); root.fEnd = new Date(root.fStart.getTime() + len); root.dirty = true } }
                        TimeBox { id: startBox; label: qsTr("Start time"); visible: !root.fAllDay; value: root.minutesOf(root.fStart)
                            onPicked: m => { const len = root.fEnd - root.fStart; root.fStart = root.withMinutes(root.fStart, m); root.fEnd = new Date(root.fStart.getTime() + len); root.dirty = true } }
                        FluentIcon { visible: !root.fAllDay; anchors.verticalCenter: parent.verticalCenter; size: 20; name: "arrow-right-20"; color: root.th.text }
                        TimeBox { id: endBox; label: qsTr("End time"); visible: !root.fAllDay; value: root.minutesOf(root.fEnd)
                            // (The end keeps its own day.)
                            onPicked: m => { root.fEnd = root.withMinutes(root.fEnd, m); if (root.fEnd <= root.fStart) root.fEnd = new Date(root.fEnd.getTime() + 86400000); root.dirty = true } }
                        Row {
                            id: allDay
                            anchors.verticalCenter: parent.verticalCenter; spacing: 8
                            Rectangle { width: 16; height: 16; radius: 2; anchors.verticalCenter: parent.verticalCenter
                                color: root.fAllDay ? root.th.brandFill : "transparent"; border.color: root.fAllDay ? root.th.brandFill : root.th.textSecondary; border.width: 1
                                FluentIcon { visible: root.fAllDay; anchors.centerIn: parent; size: 12; name: "checkmark-12"; color: root.th.textOnBrand } }
                            Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("All day"); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                            function flip() { root.fAllDay = !root.fAllDay; root.dirty = true }
                            TapHandler { onTapped: allDay.flip() }
                            activeFocusOnTab: true
                            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) allDay.flip() }
                            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) allDay.flip() }
                            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) allDay.flip() }
                            // (In an item without a size, which the row gives no place.)
                            Item { width: 0; height: 0; FocusOutline { anchors.fill: undefined; x: -4; y: -4; width: allDay.width + 8; height: allDay.height + 8; visible: allDay.activeFocus } }
                            Accessible.onPressAction: allDay.flip()
                            Accessible.onToggleAction: allDay.flip()
                            Accessible.role: Accessible.CheckBox; Accessible.name: qsTr("All day"); Accessible.checked: root.fAllDay
                        }
                    }
                }
                // The location.
                Row_ {
                    icon: "location-20"; rowHeight: root.editing ? 48 : 40
                    Text { id: locationText; visible: !root.editing; width: parent.width; elide: Text.ElideRight
                        textFormat: Text.PlainText
                        text: root.event.location || (root.organizer ? qsTr("Microsoft Teams Meeting") : ""); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    Field { visible: root.editing; width: parent.width; text: root.fLocation; placeholder: qsTr("Add a location"); onEdited: t => { root.fLocation = t; root.dirty = true } }
                }
                // Meeting options (editing).
                Row_ {
                    visible: root.editing && root.organizer
                    icon: "options-20"; rowHeight: 48
                    Row {
                        spacing: 8
                        TextButton { label: qsTr("Meeting options"); onClicked: root.openOptions() }
                        Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Manage meeting access and participation."); font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
                    }
                }
                // The details.
                Row_ {
                    icon: "text-align-left-20"; rowHeight: root.editing ? 176 : Math.max(40, detailsText.height + 20)
                    Text { id: detailsText; visible: !root.editing; width: parent.width; text: root.ownDetails(root.detail.body_html); textFormat: Text.RichText; wrapMode: Text.Wrap
                        font.family: root.th.font; font.pixelSize: 14; color: root.th.text; onLinkActivated: l => Backends.core.openExternal(l) }
                    Rectangle {
                        visible: root.editing
                        width: parent.width; height: 160; radius: 4
                        color: root.th.surface; border.color: detailsEdit.activeFocus ? root.th.brand : root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
                        Flickable {
                            anchors.fill: parent; anchors.margins: 10
                            contentHeight: detailsEdit.implicitHeight; clip: true
                            TextEdit {
                                id: detailsEdit
                                width: parent.width
                                // (Editable once the event's details have come.)
                                readOnly: root.detail.body_html === undefined
                                activeFocusOnTab: true
                                // (Tab leaves it, as Teams' editors: no tab typed.)
                                Keys.onTabPressed: e => detailsEdit.leave(e, true)
                                Keys.onBacktabPressed: e => detailsEdit.leave(e, false)
                                function leave(e, forward) {
                                    if (e.modifiers & Qt.ControlModifier) { e.accepted = false; return }
                                    const to = detailsEdit.nextItemInFocusChain(forward)
                                    if (to && to !== detailsEdit) to.forceActiveFocus(forward ? Qt.TabFocusReason : Qt.BacktabFocusReason)
                                }
                                Accessible.role: Accessible.EditableText
                                Accessible.name: qsTr("Details")
                                text: root.fDetails
                                wrapMode: TextEdit.Wrap
                                font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                                onTextChanged: if (root.editing && text !== root.fDetails) { root.fDetails = text; root.detailsTouched = true; root.dirty = true }
                            }
                        }
                    }
                }
                // The join block.
                Row_ {
                    visible: root.joinUrl.length > 0
                    icon: "video-20"; rowHeight: joinCol.height + 8
                    Column {
                        id: joinCol
                        width: parent.width; spacing: 4
                        Text { text: qsTr("Join on your computer, mobile app or room device"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
                        Link { text: qsTr("Click here to join the meeting"); onClicked: root.join() }
                        Item { width: 1; height: 12 }
                        Text { visible: root.meetingCode.length > 0; textFormat: Text.PlainText; text: qsTr("Meeting ID: %1").arg(root.spacedCode(root.meetingCode)); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                        Text { visible: root.passcode.length > 0; textFormat: Text.PlainText; text: qsTr("Passcode: %1").arg(root.passcode); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                        Item { width: 1; height: 12 }
                        Row {
                            spacing: 8
                            Link { text: qsTr("Download Teams"); onClicked: Backends.core.openExternal("https://www.microsoft.com/microsoft-teams/download-app") }
                            Rectangle { width: 1; height: 16; anchors.verticalCenter: parent.verticalCenter; color: root.th.divider }
                            Link { text: qsTr("Join on the web"); onClicked: Backends.core.openExternal("https://www.microsoft.com/microsoft-teams/join-a-meeting") }
                        }
                        Item { width: 1; height: 12 }
                        Row {
                            spacing: 8
                            Link { text: qsTr("Learn More"); onClicked: Backends.core.openExternal("https://support.microsoft.com/teams/free/meetings/join-a-meeting-in-microsoft-teams-free") }
                            Rectangle { visible: root.meetingCode.length > 0; width: 1; height: 16; anchors.verticalCenter: parent.verticalCenter; color: root.th.divider }
                            Link { visible: root.meetingCode.length > 0; text: qsTr("Meeting options")
                                onClicked: Backends.core.openExternal("https://teams.live.com/meetingOptions/meetings/" + root.meetingCode + "/view") }
                        }
                    }
                }
            }
        }
        // Suggestions under the attendees field, over the rows below it. (Out
        // here and not in the field: Qt 6.11 may skip an item, and all in it,
        // for a click outside its bounds: in there only the top of the first
        // one got any.) They keep clicks and hover from what they lie over.
        Rectangle {
            id: found
            /// The person Up and Down went to ("": none), and
            /// where they are: a new answer may put them
            /// elsewhere, or leave them out (-1).
            property string who: ""
            readonly property int at: MarkKey.at(root.suggestions, who, key)
            /// Esc closed them until the text changes.
            property bool closed: false
            function key(p) { return String(p.mri || p.mail).toLowerCase() }
            function goTo(i) {
                const s = root.suggestions[i]
                who = key(s)
                peopleInput.Accessible.announce(s.name || s.mail)
            }
            // keyboard-group: the field's Up, Down, Enter and Esc go through the rows
            visible: !closed && peopleInput.activeFocus && peopleInput.text.trim().length >= 2 && root.suggestions.length > 0
            x: card.x + body.x + attRow.x + attRow.contentX; y: card.y + body.y + attRow.y + attBox.height + 2
            width: attBox.width; height: sugCol.height + 8; radius: 4
            color: root.th.surface
            FluentSurface { z: -1; anchors.fill: parent; depth: 16; radius: 4; color: root.th.surface }
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
                hoverEnabled: true
            }
            Column {
                id: sugCol; y: 4; width: parent.width
                Repeater {
                    model: root.suggestions
                    Rectangle {
                        id: suggestionRow
                        required property var modelData
                        required property int index
                        readonly property bool current: index === found.at
                        width: sugCol.width; height: 52
                        color: sugHover.hovered || current ? root.th.menuHover : "transparent"
                        Avatar { x: 16; anchors.verticalCenter: parent.verticalCenter; size: 32; name: suggestionRow.modelData.name || suggestionRow.modelData.mail; photoId: suggestionRow.modelData.mri || "" }
                        Text { x: 64; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: suggestionRow.modelData.name || suggestionRow.modelData.mail; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
                        HoverHandler { id: sugHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.addPerson({ name: suggestionRow.modelData.name || "", address: suggestionRow.modelData.mail || "", mri: suggestionRow.modelData.mri || "" }) }
                        FocusOutline { visible: suggestionRow.current }
                        Accessible.role: Accessible.ListItem
                        Accessible.name: suggestionRow.modelData.name || suggestionRow.modelData.mail || ""
                        Accessible.selected: current
                    }
                }
            }
        }
    }

    // ── Participants ────────────────────────────────────────────────
    Item {
        visible: root.paneW > 0
        x: parent.width - root.paneW; y: header.height; width: root.paneW; height: parent.height - y
        Rectangle {
            id: pane
            x: 12; y: 16; width: parent.width - 32; height: paneCol.height + 20 + 16
            radius: 8; color: root.th.surface
            FluentSurface { z: -1; anchors.fill: parent; depth: 4; radius: 8; color: root.th.surface }
            Column {
                id: paneCol
                x: 16; y: 20; width: parent.width - 32
                Text { text: qsTr("Participants"); height: 22; font.family: root.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.th.text }
                Item { width: 1; height: 20 }
                Rectangle { width: parent.width; height: 1; color: root.th.divider }
                Item { width: 1; height: 20 }
                Repeater {
                    model: root.participantModel()
                    Item {
                        id: participantRow
                        required property var modelData
                        width: paneCol.width; height: 54
                        Avatar { visible: !!participantRow.modelData.name; y: 0; size: 32; name: participantRow.modelData.name || ""; photoId: participantRow.modelData.mri || "" }
                        // (No name: Teams' grey person picture.)
                        Rectangle { visible: !participantRow.modelData.name; width: 32; height: 32; radius: 16; color: root.th.pick("#E6E6E6", "#3D3D3D", "#000000")
                            FluentIcon { anchors.centerIn: parent; size: 20; name: "person-20"; color: root.th.textSecondary } }
                        Text { x: 40; y: 0; width: parent.width - 40; textFormat: Text.PlainText; text: participantRow.modelData.name; elide: Text.ElideRight; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                        Text { x: 40; y: participantRow.modelData.name ? 18 : 4; textFormat: Text.PlainText; text: participantRow.modelData.sub; font.family: root.th.font; font.pixelSize: 12; color: root.th.textSecondary }
                    }
                }
            }
        }
    }

    // ── dialogs ─────────────────────────────────────────────────────
    ConfirmDialog {
        id: cancelAsk
        dialogWidth: 600; closeButton: true
        title: qsTr("Do you want to cancel this meeting?")
        body: qsTr("This will cancel the meeting for all participants.")
        confirmText: qsTr("Cancel meeting")
        property int asker: 0
        onAboutToShow: asker = root.page
        onConfirmed: if (root.isFor(cancelAsk)) root.cancelMeeting()
    }
    function cancelAskForTest() { return cancelAsk }
    /// A dialog's answer is for the page it was opened over and no other.
    function isFor(ask) {
        if (ask.asker === page) return true
        Backends.core.showToast(qsTr("Another meeting is open now, so nothing was changed."), "error")
        return false
    }
    // Meeting options (Teams for personal use's dialog), for the event's
    // meeting by its join link.
    property bool optionsWanted: false
    function openOptions() { optionsWanted = true; root.calendarCall("personalMeetingOptions", { meeting: { links: { join: root.joinUrl } } }) }
    function actionDone(op, r, error) {
        if (op !== "personalMeetingOptions" && op !== "setPersonalMeetingOptions") return
        // (Another event's meeting, a page opened before this one: its
        // answer or failure changes nothing here, TASK-1091.)
        if (((r.meeting && r.meeting.links && r.meeting.links.join) || "") !== (root.joinUrl || "")) return
        if (error) { optionsWanted = false; return }
        const byName = {}
        for (const o of r.options || []) byName[o.name] = o
        optionsDialog.options = byName
        optionsDialog.people = { translations: r.translations || {} }
        if (optionsWanted) { optionsWanted = false; optionsDialog.open() }
    }
    MeetingOptionsDialog {
        id: optionsDialog
        property int asker: 0
        onAboutToShow: asker = root.page
        onApply: changes => { if (root.isFor(optionsDialog)) root.calendarCall("setPersonalMeetingOptions", { meeting: { links: { join: root.joinUrl } }, changes: changes }) }
        onUpgrade: root.upgradeRequested()
    }
    function shareDialogForTest() { return shareDialog }
    ShareMeetingInviteDialog {
        id: shareDialog
        subject: root.event.subject || ""
        start: root.event.start_utc || ""
        end: root.event.end_utc || ""
        allDay: !!root.event.is_all_day
        joinUrl: root.joinUrl
        organizer: root.organizer ? (root.me.name || "") : (root.event.organizer || "")
    }

    readonly property var suggestions: {
        const taken = fPeople.map(p => (p.address || p.mri || "").toLowerCase())
        return (people || []).filter(p => (p.mail || p.mri) && taken.indexOf(String(p.mail || p.mri).toLowerCase()) < 0).slice(0, 6)
    }
    function addPerson(p) { found.who = ""; fPeople = fPeople.concat([p]); peopleInput.text = ""; peopleTouched = true; dirty = true }
    function addTyped() {
        const t = peopleInput.text.trim()
        // (Enter in an empty field adds no one: the suggestions are hidden.)
        if (t.length < 2) return
        // (The one announced isn't among a new answer's: the first of these is
        // announced, before Enter can add them.)
        const e = found.closed ? null : MarkKey.enter(suggestions, found.who, found.key)
        if (e && e.mark !== undefined) { found.goTo(e.mark); return }
        if (e) { const s = suggestions[e.take]; addPerson({ name: s.name || "", address: s.mail || "", mri: s.mri || "" }); return }
        if (/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(t)) addPerson({ name: t, address: t, mri: "" })
    }

    // ── pieces ──────────────────────────────────────────────────────
    component Row_: Item {
        id: rw
        property string icon
        property real rowHeight: 40
        default property alias content: slot.data
        readonly property alias contentX: slot.x
        width: body.width; height: visible ? rowHeight : 0
        FluentIcon { x: 32; y: rw.icon === "edit-20" && !root.editing ? 6 : root.editing ? 6 : 0; size: 20; name: rw.icon; color: root.th.text }
        Item { id: slot; x: 84; width: rw.width - 84 - (root.editing ? 32 : 88); height: rw.height }
    }
    component Field: Rectangle {
        id: fd
        property string text
        property string placeholder
        signal edited(string text)
        height: 32; radius: 4
        color: root.th.surface
        border.color: fdInput.activeFocus ? root.th.brand : root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
        TextInput {
            id: fdInput
            x: 12; width: parent.width - 24; anchors.verticalCenter: parent.verticalCenter
            text: fd.text
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
            clip: true
            activeFocusOnTab: true
            Accessible.role: Accessible.EditableText
            Accessible.name: fd.placeholder
            onTextEdited: fd.edited(text)
            Text { visible: !fdInput.text; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: fd.placeholder; font: fdInput.font; color: root.th.textSecondary }
        }
    }
    component TimeBox: Rectangle {
        id: tb
        property int value: 0
        property string label
        signal picked(int minutes)
        width: 120; height: 32; radius: 4
        color: tbHover.hovered ? root.th.menuHover : root.th.surface
        border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
        Text { x: 12; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.clockTime(tb.value); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
        FluentIcon { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; size: 20; name: "chevron-down-20"; color: root.th.textSecondary }
        HoverHandler { id: tbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: tbMenu.open() }
        function openByKeys() { tbMenu.close(); tbMenu.byKeys = true; tbMenu.open() }
        activeFocusOnTab: true
        Keys.onPressed: e => {
            if (e.key !== Qt.Key_Return && e.key !== Qt.Key_Enter && e.key !== Qt.Key_Space && e.key !== Qt.Key_Down) return
            e.accepted = true
            if (KeyPress.acts(e)) tb.openByKeys()
        }
        FocusOutline {}
        Accessible.role: Accessible.ComboBox
        Accessible.name: tb.label
        Accessible.description: root.clockTime(tb.value)
        Accessible.onPressAction: tb.openByKeys()
        Popup {
            id: tbMenu
            // Opened by keyboard it takes the focus, on the time it has, and
            // closing gives it back (Qt's Popup does).
            property bool byKeys: false
            focus: byKeys
            onOpened: if (byKeys) {
                times.currentIndex = Math.floor(tb.value / 30)
                times.positionViewAtIndex(times.currentIndex, ListView.Center)
                times.forceActiveFocus(Qt.TabFocusReason)
            }
            onClosed: byKeys = false
            function pick(minutes) { close(); tb.picked(minutes) }
            y: tb.height + 2; width: tb.width; height: 240; padding: 0
            background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
            contentItem: ListView {
                id: times
                clip: true
                highlightMoveDuration: 0
                // keyboard-group: Up and Down are the view's own, a time a press; Enter and Space pick
                Keys.onPressed: e => {
                    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { if (KeyPress.acts(e)) tbMenu.pick(times.currentIndex * 30) }
                    else if (e.key === Qt.Key_Home) times.currentIndex = 0
                    else if (e.key === Qt.Key_End) times.currentIndex = times.count - 1
                    else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) tbMenu.close()
                    else return
                    e.accepted = true
                }
                model: root.slots()
                currentIndex: Math.floor(tb.value / 30)
                Component.onCompleted: positionViewAtIndex(currentIndex, ListView.Center)
                delegate: Rectangle {
                    id: timeRow
                    required property int modelData
                    width: ListView.view.width; height: 32
                    color: slotHover.hovered ? root.th.menuHover : "transparent"
                    Text { x: 12; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.clockTime(timeRow.modelData); font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    HoverHandler { id: slotHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: tbMenu.pick(timeRow.modelData) }
                    FocusOutline {}
                    Accessible.role: Accessible.ListItem
                    Accessible.name: root.clockTime(timeRow.modelData)
                    Accessible.onPressAction: tbMenu.pick(timeRow.modelData)
                }
            }
        }
    }
    component Link: Text {
        id: ln
        signal clicked()
        font.family: root.th.font; font.pixelSize: 14; font.underline: true
        color: root.th.pick("#4F52B2", "#7F85F5", "#FFFF00")
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: ln.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) ln.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) ln.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) ln.clicked() }
        FocusOutline { anchors.margins: -2 }
        Accessible.onPressAction: ln.clicked()
        Accessible.role: Accessible.Link
        Accessible.name: text
    }
    component HeaderButton: Rectangle {
        id: hb
        property string icon
        property string label
        signal clicked()
        width: 32; height: 32; radius: 4
        color: hbHover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; size: 20; name: hb.icon; color: root.th.text }
        HoverHandler { id: hbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: hb.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) hb.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) hb.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) hb.clicked() }
        FocusOutline {}
        Accessible.onPressAction: hb.clicked()
        ToolTip.visible: hbHover.hovered; ToolTip.delay: 500; ToolTip.text: hb.label
        Accessible.role: Accessible.Button
        Accessible.name: hb.label
    }
    // RSVP's menu (Teams free's: Accept, Tentative, Decline, each with
    // its plain icon: checkmark, question mark, dismiss).
    MenuPopup {
        id: rsvpMenu
        items: [{ label: qsTr("Accept"), icon: "checkmark-20" }, { label: qsTr("Tentative"), icon: "question-20" }, { label: qsTr("Decline"), icon: "dismiss-20" }]
        onPicked: i => root.respond(["Accept", "Tentative", "Decline"][i])
    }
    function rsvpMenuForTest() { return rsvpMenu }
    component TextButton: Rectangle {
        id: tbt
        property string icon
        property string label
        /// An icon after the label (a menu's chevron).
        property string trailing
        property bool primary: false
        property color iconColor: primary ? root.th.textOnBrand : root.th.text
        property real minWidth: 0
        /// Not in the header's actions: the arrows reach it there.
        property bool tabStop: true
        signal clicked()
        width: Math.max(minWidth, tbtRow.implicitWidth + 24); height: 32; radius: 4
        color: primary ? (tbtHover.hovered ? root.th.brandHover : root.th.brandFill) : (tbtHover.hovered ? root.th.menuHover : root.th.surface)
        border.color: primary ? "transparent" : root.th.pick("#D1D1D1", "#666666", "#FFFFFF"); border.width: 1
        Row {
            id: tbtRow
            anchors.centerIn: parent; spacing: 6
            FluentIcon { visible: !!tbt.icon; anchors.verticalCenter: parent.verticalCenter; size: 20; name: tbt.icon; color: tbt.iconColor }
            Text { anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: tbt.label; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                color: root.th.onFill(tbt, tbt.primary ? root.th.textOnBrand : root.th.text) }
            FluentIcon { visible: !!tbt.trailing; anchors.verticalCenter: parent.verticalCenter; size: 16; name: tbt.trailing; color: tbt.iconColor }
        }
        HoverHandler { id: tbtHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: tbt.clicked() }
        activeFocusOnTab: tabStop  // focus-stop: fixed per button
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) tbt.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) tbt.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) tbt.clicked() }
        FocusOutline {}
        Accessible.onPressAction: tbt.clicked()
        Accessible.role: Accessible.Button
        Accessible.name: tbt.label
    }
}
