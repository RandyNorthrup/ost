// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import "key_press.mjs" as KeyPress

// Room mode: what a Teams Rooms device shows between meetings, in place of
// the app. Teams Rooms' front-of-room home (meeting-room-front-of-room-home
// in Teams' bundles):
// - the room info panel (meeting-room-info): the date above the clock, then
//   the room's name with the cast icon;
// - the room's QR code (qr-code: Teams' qr_code link with the room's
//   current proximity salt, renewed every minute) with "Add this room to a
//   meeting with your personal device";
// - its calendar (front-of-room-calendar): today's meetings as cards
//   (calendar-meeting-card-details: the title, "{start} - {end}", the
//   organizer, Join for a Teams meeting; "Now" while it runs; "All day";
//   "Private Meeting"); "Available" when nothing is booked;
// - while an invitation rings (Teams Rooms' manual accept, when it didn't
//   auto-accept), a card to answer it.
// A meeting the room is in shows in the call window.
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    property string roomName
    // Rows of "0"/"1" QR modules.
    property string qr
    // The calendar's events (calendarBackend.calendarJson).
    property var events: []
    // The ringing invitation: who invites the room, and whether it's a
    // meeting.
    property bool ringing: false
    property string caller
    property bool meeting: false
    signal accept()
    signal decline()
    signal join(string url, string title)
    // Ask for today's calendar (and again every 5 minutes).
    signal refreshCalendar(string startUtc, string endUtc)
    color: root.th.pane

    property date now: new Date()
    Timer { interval: 1000; running: root.visible; repeat: true; triggeredOnStart: true; onTriggered: root.now = new Date() }
    function loadToday() {
        const d = new Date(); d.setHours(0, 0, 0, 0)
        const e = new Date(d.getTime() + 86400000)
        root.refreshCalendar(d.toISOString().slice(0, 19) + "Z", e.toISOString().slice(0, 19) + "Z")
    }
    Timer { interval: 300000; running: root.visible; repeat: true; triggeredOnStart: true; onTriggered: root.loadToday() }

    readonly property var today: {
        const start = new Date(root.now); start.setHours(0, 0, 0, 0)
        const end = start.getTime() + 86400000
        return (root.events || []).filter(ev => !ev.is_cancelled && Date.parse(ev.end_utc) > root.now.getTime() - 60000
                && Date.parse(ev.start_utc) < end)
            .sort((a, b) => Date.parse(a.start_utc) - Date.parse(b.start_utc))
    }
    // The calendar's cards: `today` (a new list every second, with the
    // clock), taken when a meeting of it changed. All the cards are made
    // anew then, and the keyboard is put back.
    property var cards: []
    onTodayChanged: takeCards()
    Component.onCompleted: takeCards()
    function takeCards() {
        if (JSON.stringify(root.today) === JSON.stringify(root.cards)) return
        const had = root.cards[meetings.currentIndex]
        const keys = meetings.activeFocus
        root.cards = root.today
        // The keyboard stays on the same meeting's Join. When that meeting
        // goes it goes to the cast icon, not on to another meeting's Join,
        // which the next Enter would join.
        const same = had ? meetings.joins.find(i => root.cards[i].join_url === had.join_url && root.cards[i].start_utc === had.start_utc) : undefined
        const next = meetings.joins.find(i => i >= meetings.lastIndex)
        meetings.go(same !== undefined ? same : next !== undefined ? next : meetings.joins.length ? meetings.joins[meetings.joins.length - 1] : -1)
        if (keys && same === undefined) castIcon.forceActiveFocus(Qt.OtherFocusReason)
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px), round what has the
    // focus: only the keyboard gives it to a button here.
    component Ring: Rectangle {
        property real corner: 4
        property real out: 0
        /// What it is drawn on (Theme.focusRing): its item, or the page
        /// round it.
        property var over: out > 0 ? null : parent
        visible: parent.activeFocus
        anchors.fill: parent; anchors.margins: -out
        radius: corner + out; color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }
    function time(iso) { return new Date(Date.parse(iso)).toLocaleTimeString(Qt.locale(), "h:mm AP") }

    Column {
        id: info
        objectName: "meeting-room-info"
        x: 64; y: 64
        width: parent.width / 2 - 96
        spacing: 4
        Text {
            textFormat: Text.PlainText
            text: root.now.toLocaleDateString(Qt.locale(), "dddd, MMMM d")
            font.family: root.th.font; font.pixelSize: 20
            color: root.th.textSecondary
        }
        Text {
            objectName: "meeting-room-info-clock"
            textFormat: Text.PlainText
            text: root.now.toLocaleTimeString(Qt.locale(), "h:mm AP")
            font.family: root.th.font; font.pixelSize: 64; font.weight: Font.DemiBold
            color: root.th.text
        }
        Row {
            objectName: "meeting-room-info-name"
            spacing: 8
            // Teams Rooms' cast tooltip (809529, front of room): "Cast to
            // this room with:" (24) over "Teams Cast" (24 bold, the cast
            // glyph 5 before it), shown while the room's Bluetooth beacon
            // advertises it (room mode always does); Miracast would sit
            // before it, 35 apart, where the device offers it.
            FluentIcon {
                id: castIcon
                anchors.verticalCenter: parent.verticalCenter; name: "cast-20"; size: 20; color: root.th.text
                HoverHandler { id: castHover }
                TapHandler { onTapped: castTip.shown = !castTip.shown }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) castTip.shown = !castTip.shown }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) castTip.shown = !castTip.shown }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) castTip.shown = !castTip.shown }
                Keys.onEscapePressed: e => { e.accepted = castTip.shown; castTip.shown = false }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Cast to this room with:") + " " + qsTr("Teams Cast")
                Accessible.onPressAction: castTip.shown = !castTip.shown
                Ring { out: 2 }
            }
            Text {
                textFormat: Text.PlainText
                text: root.roomName
                font.family: root.th.font; font.pixelSize: 20
                color: root.th.text
            }
        }
    }

    // The QR code (160 px, Teams' size below 1280 px wide; 144 at 1280).
    Column {
        anchors.left: info.left
        anchors.bottom: parent.bottom; anchors.bottomMargin: 64
        spacing: 12
        Rectangle {
            id: qrBox
            objectName: "qr-code"
            visible: root.qr.length > 0
            width: 160; height: 160
            color: "#FFFFFF"
            Canvas {
                id: qrCanvas
                anchors.fill: parent
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.fillStyle = "#FFFFFF"; ctx.fillRect(0, 0, width, height)
                    const rows = root.qr.split("\n")
                    const n = rows.length
                    if (!n) return
                    const m = width / n
                    ctx.fillStyle = "#000000"
                    for (let y = 0; y < n; y++)
                        for (let x = 0; x < rows[y].length; x++)
                            if (rows[y][x] === "1") ctx.fillRect(Math.floor(x * m), Math.floor(y * m), Math.ceil(m), Math.ceil(m))
                }
                Connections { target: root; function onQrChanged() { qrCanvas.requestPaint() } }
            }
            // The app icon in the middle, as Teams puts its own (error correction H
            // keeps the code readable).
            Rectangle {
                anchors.centerIn: parent
                width: 36; height: 36; radius: 6
                color: "#FFFFFF"
                Image { asynchronous: true; anchors.centerIn: parent; width: 28; height: 28; source: "../assets/logo.png"; sourceSize: Qt.size(56, 56) }
            }
        }
        Text {
            width: 320
            wrapMode: Text.Wrap
            text: qsTr("Add this room to a meeting with your personal device")
            font.family: root.th.font; font.pixelSize: 16
            color: root.th.textSecondary
        }
    }

    // The calendar.
    Item {
        objectName: "front-of-room-calendar"
        x: parent.width / 2; y: 64
        width: parent.width / 2 - 64; height: parent.height - 128
        Text {
            visible: root.today.length === 0
            text: qsTr("Available")
            font.family: root.th.font; font.pixelSize: 24; font.weight: Font.DemiBold
            color: root.th.text
        }
        // By keyboard one Tab stop, on a meeting's Join: Up / Down through
        // the meetings that have one, Home / End, Enter or Space joins
        // (TASK-0857; how a Teams room's console does it isn't measured).
        ListView {
            id: meetings
            objectName: "roomMeetings"
            anchors.fill: parent
            spacing: 12
            clip: true
            model: root.cards
            /// The cards with a Join, by index.
            readonly property var joins: root.cards.map((c, i) => c.join_url ? i : -1).filter(i => i >= 0)
            /// (currentIndex's place, for when the cards are made anew.)
            property int lastIndex: 0
            activeFocusOnTab: joins.length > 0 || activeFocus
            keyNavigationEnabled: false
            highlightFollowsCurrentItem: false
            function go(i) { currentIndex = i; if (i >= 0) lastIndex = i; if (i >= 0 && activeFocus) positionViewAtIndex(i, ListView.Contain) }
            onActiveFocusChanged: if (activeFocus && currentIndex >= 0) positionViewAtIndex(currentIndex, ListView.Contain)
            Keys.onPressed: e => {
                if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
                const at = joins.indexOf(currentIndex)
                const to = e.key === Qt.Key_Down ? at + 1 : e.key === Qt.Key_Up ? at - 1 : e.key === Qt.Key_Home ? 0 : e.key === Qt.Key_End ? joins.length - 1 : -2
                if (to !== -2) { e.accepted = true; if (to >= 0 && to < joins.length) go(joins[to]); return }
                if (e.key !== Qt.Key_Return && e.key !== Qt.Key_Enter && e.key !== Qt.Key_Space || at < 0) return
                e.accepted = true
                const c = root.cards[currentIndex]
                if (KeyPress.acts(e)) root.join(c.join_url, c.subject || "")
            }
            delegate: Rectangle {
                id: cardItem
                required property var modelData
                readonly property bool live: Date.parse(modelData.start_utc) <= root.now.getTime()
                readonly property bool isPrivate: (modelData.sensitivity || "").toLowerCase() === "private"
                width: ListView.view.width
                height: cardCol.height + 32
                radius: 8
                color: root.th.surface
                border.color: live ? root.th.brand : root.th.stroke; border.width: live ? 2 : 1
                Column {
                    id: cardCol
                    x: 16; y: 16; width: parent.width - 32 - (joinBtn.visible ? joinBtn.width + 16 : 0)
                    spacing: 4
                    Text {
                        id: cardTitle
                        objectName: "calendar-meeting-card-details-title"
                        width: parent.width
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        text: cardItem.isPrivate ? qsTr("Private Meeting")
                            : (cardItem.modelData.subject || qsTr("Meeting with %1").arg(cardItem.modelData.organizer || ""))
                        font.family: root.th.font; font.pixelSize: 18; font.weight: Font.DemiBold
                        color: root.th.text
                    }
                    Text {
                        objectName: "calendar-meeting-card-details-time"
                        textFormat: Text.PlainText
                        text: (cardItem.live ? qsTr("Now") + " · " : "") + (cardItem.modelData.is_all_day ? qsTr("All day")
                            : root.time(cardItem.modelData.start_utc) + " - " + root.time(cardItem.modelData.end_utc))
                        font.family: root.th.font; font.pixelSize: 14
                        color: root.th.textSecondary
                    }
                    Text {
                        objectName: "calendar-meeting-card-details-organizer"
                        visible: !cardItem.isPrivate && !!cardItem.modelData.organizer
                        textFormat: Text.PlainText
                        text: cardItem.modelData.organizer || ""
                        font.family: root.th.font; font.pixelSize: 14
                        color: root.th.textSecondary
                    }
                }
                Rectangle {
                    id: joinBtn
                    objectName: "join-button"
                    visible: !!cardItem.modelData.join_url
                    anchors.right: parent.right; anchors.rightMargin: 16
                    anchors.verticalCenter: parent.verticalCenter
                    width: 96; height: 36; radius: 4
                    focus: cardItem.ListView.isCurrentItem
                    color: joinHover.hovered ? root.th.brandHover : root.th.brandFill
                    Text {
                        anchors.centerIn: parent
                        text: qsTr("Join")
                        font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                        color: root.th.textOnBrand
                    }
                    HoverHandler { id: joinHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.join(cardItem.modelData.join_url, cardItem.modelData.subject || "") }
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Join")
                    // (Which meeting: each card has a Join.)
                    Accessible.description: cardTitle.text
                    Accessible.onPressAction: root.join(cardItem.modelData.join_url, cardItem.modelData.subject || "")
                    Ring {}
                }
            }
        }
    }

    // The invitation ringing on the console.
    Rectangle {
        id: card
        visible: root.ringing
        objectName: "meeting-room-ring-indicator"
        /// What had the focus as it began to ring: it gets it back if the
        /// invitation goes while the keyboard is on one of its buttons.
        property Item before: null
        onVisibleChanged: {
            if (visible) { before = Window.activeFocusItem; return }
            if (!declineButton.activeFocus && !acceptButton.activeFocus) return
            (before && before.visible ? before : castIcon).forceActiveFocus(Qt.OtherFocusReason)
        }
        anchors.centerIn: parent
        width: 360; height: col.height + 48
        radius: 8
        color: root.th.surface
        border.color: root.th.stroke; border.width: 1
        Column {
            id: col
            x: 24; y: 24; width: parent.width - 48
            spacing: 16
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: root.caller
                font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
                color: root.th.text
            }
            Text {
                objectName: "meeting-room-ring-indicator-text"
                width: parent.width
                wrapMode: Text.Wrap
                text: root.meeting ? qsTr("Inviting this room to a meeting") : qsTr("Incoming call")
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.textSecondary
            }
            Row {
                spacing: 8
                component RingButton: Rectangle {
                    id: rb
                    property string label
                    property bool primary: false
                    signal clicked()
                    width: 152; height: 32; radius: 4
                    color: primary ? (rbHover.hovered ? root.th.brandHover : root.th.brandFill)
                                   : (rbHover.hovered ? root.th.menuHover : root.th.surface)
                    border.color: primary ? "transparent" : root.th.stroke; border.width: 1
                    Text {
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        text: rb.label
                        font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                        color: root.th.onFill(rb, rb.primary ? root.th.textOnBrand : root.th.text)
                    }
                    HoverHandler { id: rbHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: rb.clicked() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) rb.clicked() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) rb.clicked() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e)) rb.clicked() }
                    Accessible.role: Accessible.Button
                    Accessible.name: rb.label
                    Accessible.onPressAction: rb.clicked()
                    Ring {}
                }
                RingButton { id: declineButton; label: qsTr("Decline"); onClicked: root.decline() }
                RingButton { id: acceptButton; label: qsTr("Accept"); primary: true; onClicked: root.accept() }
            }
        }
    }

    Rectangle {
        id: castTip
        property bool shown: false
        objectName: "meeting-room-cast-tooltip"
        visible: castHover.hovered || shown
        readonly property point at: castIcon.mapToItem(root, 0, castIcon.height)
        x: Math.min(root.width - width - 8, at.x - 12); y: at.y + 8
        z: 10
        width: tipCol.width + 24; height: tipCol.height + 24; radius: 8
        color: root.th.surface
        border.width: 1; border.color: root.th.stroke
        Column {
            id: tipCol
            x: 12; y: 12; spacing: 8
            Text { text: qsTr("Cast to this room with:"); font.family: root.th.font; font.pixelSize: 24; color: root.th.text }
            Row {
                spacing: 5
                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "cast-20"; size: 20; color: root.th.text }
                Text { text: qsTr("Teams Cast"); font.family: root.th.font; font.pixelSize: 24; font.weight: Font.Bold; color: root.th.text }
            }
        }
        Timer { running: castTip.shown; interval: 5000; onTriggered: castTip.shown = false }
    }
}
